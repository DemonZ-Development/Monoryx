use base64::Engine as _;
use std::path::Path;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedServer {
    pub name: String,
    pub ip: String,
    pub normalized_ip: String,
    pub icon_base64: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerPingResult {
    pub online: bool,
    pub latency_ms: u64,
    pub players_online: Option<u32>,
    pub players_max: Option<u32>,
    pub version: Option<String>,
    pub motd: String,
    pub error: Option<String>,
}

#[must_use]
pub fn normalize_server_address(address: &str) -> String {
    let trimmed = address.trim().to_ascii_lowercase();
    trimmed
        .strip_suffix(":25565")
        .unwrap_or(&trimmed)
        .to_string()
}

#[must_use]
pub fn split_host_port(address: &str) -> (String, u16) {
    let trimmed = address.trim();
    if let Some(rest) = trimmed.strip_prefix('[') {
        if let Some((host, tail)) = rest.split_once(']') {
            let port = tail
                .strip_prefix(':')
                .and_then(|p| p.parse::<u16>().ok())
                .unwrap_or(25565);
            return (host.to_string(), port);
        }
    }
    if let Some((host, port_str)) = trimmed.rsplit_once(':') {
        if !host.contains(':') {
            if let Ok(port) = port_str.parse::<u16>() {
                return (host.to_string(), port);
            }
        }
    }
    (trimmed.to_string(), 25565)
}

#[must_use]
pub fn load_saved_servers(game_dir: &Path) -> Vec<SavedServer> {
    let Some(root) = crate::minecraft::nbt::read_file(&game_dir.join("servers.dat"), false) else {
        return Vec::new();
    };
    let Some(crate::minecraft::nbt::Value::List(entries)) = root.get("servers") else {
        return Vec::new();
    };
    let mut servers = Vec::new();
    for entry in entries {
        let Some(ip) = entry
            .get("ip")
            .and_then(crate::minecraft::nbt::Value::text)
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        let name = entry
            .get("name")
            .and_then(crate::minecraft::nbt::Value::text)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(ip)
            .to_string();
        let icon_base64 = entry
            .get("icon")
            .and_then(crate::minecraft::nbt::Value::text)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        servers.push(SavedServer {
            name,
            normalized_ip: normalize_server_address(ip),
            ip: ip.to_string(),
            icon_base64,
        });
    }
    servers
}

pub fn decode_server_icon(icon_base64: &str) -> Option<egui::ColorImage> {
    let clean = icon_base64.trim();
    if clean.len() > 200_000 {
        return None;
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(clean)
        .ok()?;
    let rgba = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let (w, h) = rgba.dimensions();
    if w == 0 || h == 0 || w > 256 || h > 256 {
        return None;
    }
    Some(egui::ColorImage::from_rgba_unmultiplied(
        [w as usize, h as usize],
        rgba.as_raw(),
    ))
}

fn write_varint(buf: &mut Vec<u8>, mut value: i32) {
    let mut u = value as u32;
    loop {
        let mut temp = (u & 0x7F) as u8;
        u >>= 7;
        if u != 0 {
            temp |= 0x80;
        }
        buf.push(temp);
        if u == 0 {
            break;
        }
    }
    value = value.wrapping_add(0);
    let _ = value;
}

async fn read_varint<R: tokio::io::AsyncRead + Unpin>(reader: &mut R) -> std::io::Result<i32> {
    let mut num_read = 0u32;
    let mut result = 0i32;
    loop {
        let mut byte = [0u8; 1];
        reader.read_exact(&mut byte).await?;
        let val = i32::from(byte[0] & 0x7F);
        result |= val << (7 * num_read);
        num_read += 1;
        if num_read > 5 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "VarInt too long",
            ));
        }
        if (byte[0] & 0x80) == 0 {
            return Ok(result);
        }
    }
}

fn strip_mc_codes(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut skip_next = false;
    for ch in raw.chars() {
        if skip_next {
            skip_next = false;
            continue;
        }
        if ch == '§' {
            skip_next = true;
            continue;
        }
        if ch == '\n' || ch == '\r' {
            out.push(' ');
        } else if !ch.is_control() {
            out.push(ch);
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn extract_motd(value: &serde_json::Value) -> String {
    let mut acc = String::new();
    collect_chat_text(value, &mut acc);
    strip_mc_codes(&acc)
}

fn collect_chat_text(value: &serde_json::Value, out: &mut String) {
    match value {
        serde_json::Value::String(s) => out.push_str(s),
        serde_json::Value::Object(map) => {
            if let Some(t) = map.get("text").and_then(|v| v.as_str()) {
                out.push_str(t);
            }
            if let Some(extra) = map.get("extra").and_then(|v| v.as_array()) {
                for item in extra {
                    collect_chat_text(item, out);
                }
            }
        }
        serde_json::Value::Array(arr) => {
            for item in arr {
                collect_chat_text(item, out);
            }
        }
        _ => {}
    }
}

pub async fn ping_server(address: &str) -> ServerPingResult {
    let (host, port) = split_host_port(address);
    if host.is_empty() {
        return ServerPingResult {
            online: false,
            latency_ms: 0,
            players_online: None,
            players_max: None,
            version: None,
            motd: String::new(),
            error: Some("Invalid address".to_string()),
        };
    }

    let timeout_dur = Duration::from_secs(3);
    let started = Instant::now();
    let result = tokio::time::timeout(timeout_dur, ping_slp_inner(&host, port)).await;
    match result {
        Ok(Ok(mut ping)) => {
            if ping.latency_ms == 0 {
                ping.latency_ms = started.elapsed().as_millis().max(1) as u64;
            }
            ping
        }
        Ok(Err(err)) => ServerPingResult {
            online: false,
            latency_ms: 0,
            players_online: None,
            players_max: None,
            version: None,
            motd: String::new(),
            error: Some(err),
        },
        Err(_) => ServerPingResult {
            online: false,
            latency_ms: 0,
            players_online: None,
            players_max: None,
            version: None,
            motd: String::new(),
            error: Some("Timed out".to_string()),
        },
    }
}

async fn ping_slp_inner(host: &str, port: u16) -> Result<ServerPingResult, String> {
    let started = Instant::now();
    let mut stream = TcpStream::connect((host, port))
        .await
        .map_err(|e| e.to_string())?;
    let latency_ms = started.elapsed().as_millis().max(1) as u64;

    let mut handshake = Vec::with_capacity(64);
    write_varint(&mut handshake, 0x00);
    write_varint(&mut handshake, 767);
    let host_bytes = host.as_bytes();
    write_varint(&mut handshake, host_bytes.len() as i32);
    handshake.extend_from_slice(host_bytes);
    handshake.extend_from_slice(&port.to_be_bytes());
    write_varint(&mut handshake, 1);

    let mut packet = Vec::with_capacity(handshake.len() + 8);
    write_varint(&mut packet, handshake.len() as i32);
    packet.extend_from_slice(&handshake);
    packet.push(0x01);
    packet.push(0x00);

    stream.write_all(&packet).await.map_err(|e| e.to_string())?;

    let _packet_len = read_varint(&mut stream).await.map_err(|e| e.to_string())?;
    let packet_id = read_varint(&mut stream).await.map_err(|e| e.to_string())?;
    if packet_id != 0x00 {
        return Err(format!("Unexpected response packet {packet_id}"));
    }
    let json_len = read_varint(&mut stream).await.map_err(|e| e.to_string())?;
    if !(2..=262_144).contains(&json_len) {
        return Err("Invalid server status payload size".to_string());
    }
    let mut raw_json = vec![0u8; json_len as usize];
    stream
        .read_exact(&mut raw_json)
        .await
        .map_err(|e| e.to_string())?;

    let parsed: serde_json::Value = serde_json::from_slice(&raw_json).map_err(|e| e.to_string())?;
    let players_online = parsed
        .pointer("/players/online")
        .and_then(|v| v.as_u64())
        .map(|v| v as u32);
    let players_max = parsed
        .pointer("/players/max")
        .and_then(|v| v.as_u64())
        .map(|v| v as u32);
    let version = parsed
        .pointer("/version/name")
        .and_then(|v| v.as_str())
        .map(strip_mc_codes)
        .filter(|s| !s.is_empty());
    let motd = parsed
        .get("description")
        .map(extract_motd)
        .unwrap_or_default();

    Ok(ServerPingResult {
        online: true,
        latency_ms,
        players_online,
        players_max,
        version,
        motd,
        error: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_servers_dat_entries_and_normalizes_addresses() {
        let dir = tempfile::tempdir().unwrap();
        let data = b"\x0a\x00\x00\x09\x00\x07servers\x0a\x00\x00\x00\x01\x08\x00\x04name\x00\x07Friends\x08\x00\x02ip\x00\x12MC.Test.Host:25565\x00\x00";
        std::fs::write(dir.path().join("servers.dat"), data).unwrap();
        let servers = load_saved_servers(dir.path());
        assert_eq!(servers.len(), 1);
        assert_eq!(servers[0].name, "Friends");
        assert_eq!(servers[0].normalized_ip, "mc.test.host");
        assert_eq!(
            split_host_port("play.example.org:25566"),
            ("play.example.org".into(), 25566)
        );
        assert_eq!(
            split_host_port("play.example.org"),
            ("play.example.org".into(), 25565)
        );
    }

    #[test]
    fn extracts_motd_and_strips_color_codes() {
        let obj = serde_json::json!({
            "text": "§aWelcome ",
            "extra": [{ "text": "§bPlayers!" }]
        });
        assert_eq!(extract_motd(&obj), "Welcome Players!");
    }

    #[tokio::test]
    async fn slp_ping_reads_status_from_mock_server() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server_task = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut sink = [0u8; 128];
            let _ = socket.read(&mut sink).await;
            let body = r#"{"version":{"name":"1.21.1"},"players":{"max":100,"online":7},"description":{"text":"§6Monoryx Realm"}}"#;
            let mut payload = Vec::new();
            write_varint(&mut payload, 0x00);
            write_varint(&mut payload, body.len() as i32);
            payload.extend_from_slice(body.as_bytes());
            let mut framed = Vec::new();
            write_varint(&mut framed, payload.len() as i32);
            framed.extend_from_slice(&payload);
            socket.write_all(&framed).await.unwrap();
        });

        let result = ping_server(&format!("127.0.0.1:{}", addr.port())).await;
        assert!(result.online);
        assert_eq!(result.players_online, Some(7));
        assert_eq!(result.players_max, Some(100));
        assert_eq!(result.version.as_deref(), Some("1.21.1"));
        assert_eq!(result.motd, "Monoryx Realm");
        server_task.await.unwrap();
    }
}
