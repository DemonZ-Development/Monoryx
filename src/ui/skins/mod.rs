use base64::Engine;
use egui::ColorImage;
use serde::Deserialize;

pub mod viewer;

const TEXTURE_HOST: &str = "textures.minecraft.net";
const MAX_TEXTURE_BYTES: usize = 256 * 1024;
const MAX_TEXTURE_SIZE: u32 = 256;

#[derive(Clone, Deserialize)]
pub struct Cape {
    pub id: String,
    #[serde(default)]
    pub alias: String,
    #[serde(default)]
    pub state: String,
}

pub struct LoadedSkin {
    pub skin: ColorImage,
    pub cape: Option<ColorImage>,
    pub skin_url: String,
    pub cape_url: Option<String>,
    pub slim: bool,
}

#[derive(Deserialize)]
struct Player {
    id: String,
}

#[derive(Deserialize)]
struct Session {
    properties: Vec<Property>,
}

#[derive(Deserialize)]
struct Property {
    name: String,
    value: String,
}

#[derive(Deserialize)]
struct Textures {
    textures: TextureSet,
}

#[derive(Deserialize)]
struct TextureSet {
    #[serde(rename = "SKIN")]
    skin: Option<Texture>,
    #[serde(rename = "CAPE")]
    cape: Option<Texture>,
}

#[derive(Deserialize)]
struct Texture {
    url: String,
    metadata: Option<TextureMetadata>,
}

#[derive(Deserialize)]
struct TextureMetadata {
    model: Option<String>,
}

#[derive(Deserialize)]
struct Profile {
    #[serde(default)]
    capes: Vec<Cape>,
}

async fn send(request: reqwest::RequestBuilder) -> Result<reqwest::Response, String> {
    let response = request.send().await.map_err(|e| e.to_string())?;
    let status = response.status();

    if status.is_success() {
        return Ok(response);
    }

    Err(match status.as_u16() {
        401 | 403 => "Authentication failed. Sign in again.".to_string(),
        404 => "Player or profile not found.".to_string(),
        429 => "Rate limited by Mojang. Try again in a minute.".to_string(),
        code => format!("Request failed (HTTP {code})."),
    })
}

pub(crate) async fn load_skin(
    http: &reqwest::Client,
    username: &str,
) -> Result<LoadedSkin, String> {
    let valid_length = (3..=16).contains(&username.len());
    let valid_chars = username
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'_');

    if !valid_length || !valid_chars {
        return Err("Invalid Minecraft username.".into());
    }

    let lookup_url = format!("https://api.mojang.com/users/profiles/minecraft/{username}");
    let response = send(http.get(lookup_url)).await?;

    if response.status() == reqwest::StatusCode::NO_CONTENT {
        return Err("Player not found.".into());
    }

    let player = response.json::<Player>().await.map_err(|e| e.to_string())?;

    let session_url = format!(
        "https://sessionserver.mojang.com/session/minecraft/profile/{}",
        player.id
    );

    let session = send(http.get(session_url))
        .await?
        .json::<Session>()
        .await
        .map_err(|e| e.to_string())?;

    let property = session
        .properties
        .iter()
        .find(|property| property.name == "textures")
        .ok_or("Missing textures property")?;

    let decoded = base64::engine::general_purpose::STANDARD
        .decode(&property.value)
        .map_err(|e| e.to_string())?;

    let textures: Textures = serde_json::from_slice(&decoded).map_err(|e| e.to_string())?;

    let skin = textures.textures.skin.ok_or("Player has no skin texture")?;

    let slim = skin
        .metadata
        .as_ref()
        .and_then(|metadata| metadata.model.as_deref())
        == Some("slim");

    let secure = |url: &str| url.replacen("http://", "https://", 1);

    let skin_url = secure(&skin.url);
    let skin_image = download_image(http, &skin_url, true).await?;

    let cape_url = textures.textures.cape.map(|cape| secure(&cape.url));

    let cape_image = match &cape_url {
        Some(url) => download_image(http, url, false).await.ok(),
        None => None,
    };

    Ok(LoadedSkin {
        skin: skin_image,
        cape: cape_image,
        skin_url,
        cape_url,
        slim,
    })
}

pub(crate) async fn download_image(
    http: &reqwest::Client,
    url: &str,
    skin: bool,
) -> Result<ColorImage, String> {
    let mut parsed = reqwest::Url::parse(url).map_err(|e| e.to_string())?;

    if parsed.host_str() != Some(TEXTURE_HOST) || !matches!(parsed.scheme(), "http" | "https") {
        return Err("Untrusted texture URL.".into());
    }

    let _ = parsed.set_scheme("https");

    let bytes = send(http.get(parsed))
        .await?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;

    if bytes.len() > MAX_TEXTURE_BYTES {
        return Err("Texture exceeds size limit.".into());
    }

    let mut image = image::load_from_memory(&bytes)
        .map_err(|e| e.to_string())?
        .to_rgba8();

    let (width, height) = image.dimensions();

    if width > MAX_TEXTURE_SIZE || height > MAX_TEXTURE_SIZE {
        return Err("Texture dimensions exceed limit.".into());
    }

    if skin {
        if (width, height) == (64, 32) {
            image = upgrade_legacy_skin(&image);
        } else if matches!((width, height), (64, 64) | (128, 128)) {
            fill_missing_left_limbs(&mut image);
        }
    }

    Ok(ColorImage::from_rgba_unmultiplied(
        [image.width() as usize, image.height() as usize],
        image.as_raw(),
    ))
}

pub(crate) fn upgrade_legacy_skin(image: &image::RgbaImage) -> image::RgbaImage {
    const MIRRORS: [[u32; 6]; 12] = [
        [4, 16, 4, 4, 20, 48],
        [8, 16, 4, 4, 24, 48],
        [0, 20, 4, 12, 24, 52],
        [4, 20, 4, 12, 20, 52],
        [8, 20, 4, 12, 16, 52],
        [12, 20, 4, 12, 28, 52],
        [44, 16, 4, 4, 36, 48],
        [48, 16, 4, 4, 40, 48],
        [40, 20, 4, 12, 40, 52],
        [44, 20, 4, 12, 36, 52],
        [48, 20, 4, 12, 32, 52],
        [52, 20, 4, 12, 44, 52],
    ];

    let mut upgraded = image::RgbaImage::new(64, 64);
    image::imageops::replace(&mut upgraded, image, 0, 0);

    for (x, y, pixel) in upgraded.enumerate_pixels_mut() {
        if y < 32 && (y >= 16 || x < 32) {
            pixel.0[3] = 255;
        }
    }

    for [sx, sy, w, h, dx, dy] in MIRRORS {
        let patch = image::imageops::crop_imm(&upgraded, sx, sy, w, h).to_image();
        let mirrored = image::imageops::flip_horizontal(&patch);

        image::imageops::replace(&mut upgraded, &mirrored, i64::from(dx), i64::from(dy));
    }

    upgraded
}

pub(crate) async fn upload_skin(
    http: &reqwest::Client,
    token: &str,
    mut png: Vec<u8>,
    slim: bool,
) -> Result<(), String> {
    if png.len() > MAX_TEXTURE_BYTES {
        return Err("Skin file is too large.".into());
    }

    if image::guess_format(&png).ok() != Some(image::ImageFormat::Png) {
        return Err("Skin must be a PNG file.".into());
    }

    let decoded = image::load_from_memory(&png).map_err(|e| e.to_string())?;

    if decoded.width() != 64 || !matches!(decoded.height(), 32 | 64) {
        return Err("Skin must be a 64x64 or 64x32 PNG.".into());
    }

    if decoded.height() == 32 {
        let rgba = decoded.to_rgba8();
        let upgraded = upgrade_legacy_skin(&rgba);
        let mut buffer = std::io::Cursor::new(Vec::with_capacity(4096));
        upgraded
            .write_to(&mut buffer, image::ImageFormat::Png)
            .map_err(|e| e.to_string())?;
        png = buffer.into_inner();
    }

    let part = reqwest::multipart::Part::bytes(png)
        .file_name("skin.png")
        .mime_str("image/png")
        .map_err(|e| e.to_string())?;

    let form = reqwest::multipart::Form::new()
        .text("variant", if slim { "slim" } else { "classic" })
        .part("file", part);

    let request = http
        .post("https://api.minecraftservices.com/minecraft/profile/skins")
        .bearer_auth(token)
        .multipart(form);

    send(request).await?;

    Ok(())
}

pub(crate) fn detect_slim_skin(image: &image::RgbaImage) -> bool {
    let (width, height) = image.dimensions();
    if width < 64 || width != height || !width.is_multiple_of(64) {
        return false;
    }
    let unit = width / 64;
    let region_has_opaque = |x0: u32, y0: u32, w: u32, h: u32| -> bool {
        for y in (y0 * unit)..((y0 + h) * unit) {
            for x in (x0 * unit)..((x0 + w) * unit) {
                if image.get_pixel(x, y).0[3] > 0 {
                    return true;
                }
            }
        }
        false
    };

    let right_body = region_has_opaque(40, 20, 14, 12);
    let right_classic_extra = region_has_opaque(54, 20, 2, 12);
    if right_body && !right_classic_extra {
        return true;
    }

    let left_body = region_has_opaque(32, 52, 14, 12);
    let left_classic_extra = region_has_opaque(46, 52, 2, 12);
    left_body && !left_classic_extra
}

fn fill_missing_left_limbs(image: &mut image::RgbaImage) {
    let (width, height) = image.dimensions();
    if width < 64 || width != height || !width.is_multiple_of(64) {
        return;
    }
    let unit = width / 64;
    let region_has_opaque = |img: &image::RgbaImage, x0: u32, y0: u32, w: u32, h: u32| -> bool {
        for y in (y0 * unit)..((y0 + h) * unit) {
            for x in (x0 * unit)..((x0 + w) * unit) {
                if img.get_pixel(x, y).0[3] > 0 {
                    return true;
                }
            }
        }
        false
    };

    const LEG_MIRRORS: [[u32; 6]; 6] = [
        [4, 16, 4, 4, 20, 48],
        [8, 16, 4, 4, 24, 48],
        [0, 20, 4, 12, 24, 52],
        [4, 20, 4, 12, 20, 52],
        [8, 20, 4, 12, 16, 52],
        [12, 20, 4, 12, 28, 52],
    ];
    const ARM_MIRRORS: [[u32; 6]; 6] = [
        [44, 16, 4, 4, 36, 48],
        [48, 16, 4, 4, 40, 48],
        [40, 20, 4, 12, 40, 52],
        [44, 20, 4, 12, 36, 52],
        [48, 20, 4, 12, 32, 52],
        [52, 20, 4, 12, 44, 52],
    ];

    if region_has_opaque(image, 0, 16, 16, 16) && !region_has_opaque(image, 16, 48, 16, 16) {
        for [sx, sy, w, h, dx, dy] in LEG_MIRRORS {
            let patch = image::imageops::crop_imm(image, sx * unit, sy * unit, w * unit, h * unit)
                .to_image();
            let mirrored = image::imageops::flip_horizontal(&patch);
            image::imageops::replace(image, &mirrored, i64::from(dx * unit), i64::from(dy * unit));
        }
    }

    if region_has_opaque(image, 40, 16, 16, 16) && !region_has_opaque(image, 32, 48, 16, 16) {
        for [sx, sy, w, h, dx, dy] in ARM_MIRRORS {
            let patch = image::imageops::crop_imm(image, sx * unit, sy * unit, w * unit, h * unit)
                .to_image();
            let mirrored = image::imageops::flip_horizontal(&patch);
            image::imageops::replace(image, &mirrored, i64::from(dx * unit), i64::from(dy * unit));
        }
    }
}

pub(crate) fn normalize_skin_image(
    mut image: image::RgbaImage,
) -> Result<(image::RgbaImage, bool), String> {
    let (width, height) = image.dimensions();
    if (width, height) == (64, 32) {
        return Ok((upgrade_legacy_skin(&image), false));
    }
    if !matches!((width, height), (64, 64) | (128, 128)) {
        return Err("Skin must be a 64x64, 64x32, or 128x128 PNG.".into());
    }
    fill_missing_left_limbs(&mut image);
    let slim = detect_slim_skin(&image);
    Ok((image, slim))
}

pub(crate) fn load_local_skin_file(path: &std::path::Path) -> Result<(ColorImage, bool), String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    if bytes.len() > MAX_TEXTURE_BYTES {
        return Err("Skin file exceeds size limit.".into());
    }
    let decoded = image::load_from_memory(&bytes)
        .map_err(|e| e.to_string())?
        .to_rgba8();
    let (image, slim) = normalize_skin_image(decoded)?;
    Ok((
        ColorImage::from_rgba_unmultiplied(
            [image.width() as usize, image.height() as usize],
            image.as_raw(),
        ),
        slim,
    ))
}

pub(crate) fn save_offline_skin(
    skins_dir: &std::path::Path,
    username: &str,
    source_path: &std::path::Path,
) -> Result<(ColorImage, bool), String> {
    let bytes = std::fs::read(source_path).map_err(|e| e.to_string())?;
    if bytes.len() > MAX_TEXTURE_BYTES {
        return Err("Skin file is too large.".into());
    }
    let decoded = image::load_from_memory(&bytes)
        .map_err(|e| e.to_string())?
        .to_rgba8();
    let (image, slim) = normalize_skin_image(decoded)?;
    std::fs::create_dir_all(skins_dir).map_err(|e| e.to_string())?;
    let dest = skins_dir.join(format!("{username}.png"));
    image.save(&dest).map_err(|e| e.to_string())?;

    Ok((
        ColorImage::from_rgba_unmultiplied(
            [image.width() as usize, image.height() as usize],
            image.as_raw(),
        ),
        slim,
    ))
}

pub(crate) fn remove_offline_skin(skins_dir: &std::path::Path, username: &str) {
    let path = skins_dir.join(format!("{username}.png"));
    if path.is_file() {
        let _ = std::fs::remove_file(path);
    }
}

pub(crate) fn has_offline_skin(skins_dir: &std::path::Path, username: &str) -> bool {
    skins_dir.join(format!("{username}.png")).is_file()
}

pub(crate) fn default_steve_skin() -> ColorImage {
    let bytes = include_bytes!("../../../assets/skins/steve.png");
    let image = image::load_from_memory(bytes)
        .expect("steve skin")
        .to_rgba8();
    ColorImage::from_rgba_unmultiplied(
        [image.width() as usize, image.height() as usize],
        image.as_raw(),
    )
}

pub(crate) fn default_alex_skin() -> ColorImage {
    let bytes = include_bytes!("../../../assets/skins/alex.png");
    let image = image::load_from_memory(bytes)
        .expect("alex skin")
        .to_rgba8();
    ColorImage::from_rgba_unmultiplied(
        [image.width() as usize, image.height() as usize],
        image.as_raw(),
    )
}

pub(crate) fn default_skin_for_player(username: &str) -> (ColorImage, bool) {
    let hash = username
        .bytes()
        .fold(0u32, |acc, b| acc.wrapping_add(b as u32));
    if (hash & 1) == 1 {
        (default_alex_skin(), true)
    } else {
        (default_steve_skin(), false)
    }
}

pub(crate) fn save_offline_preset(
    skins_dir: &std::path::Path,
    username: &str,
    is_alex: bool,
) -> Result<ColorImage, String> {
    let bytes: &[u8] = if is_alex {
        include_bytes!("../../../assets/skins/alex.png")
    } else {
        include_bytes!("../../../assets/skins/steve.png")
    };
    let decoded = image::load_from_memory(bytes)
        .map_err(|e| e.to_string())?
        .to_rgba8();
    std::fs::create_dir_all(skins_dir).map_err(|e| e.to_string())?;
    let dest = skins_dir.join(format!("{username}.png"));
    decoded.save(&dest).map_err(|e| e.to_string())?;
    Ok(ColorImage::from_rgba_unmultiplied(
        [decoded.width() as usize, decoded.height() as usize],
        decoded.as_raw(),
    ))
}

pub(crate) async fn load_capes(http: &reqwest::Client, token: &str) -> Result<Vec<Cape>, String> {
    let request = http
        .get("https://api.minecraftservices.com/minecraft/profile")
        .bearer_auth(token);

    let profile = send(request)
        .await?
        .json::<Profile>()
        .await
        .map_err(|e| e.to_string())?;

    Ok(profile.capes)
}

pub(crate) async fn apply_cape(
    http: &reqwest::Client,
    token: &str,
    id: &str,
) -> Result<(), String> {
    let request = http
        .put("https://api.minecraftservices.com/minecraft/profile/capes/active")
        .bearer_auth(token)
        .json(&serde_json::json!({ "capeId": id }));

    send(request).await?;

    Ok(())
}

#[must_use]
pub fn build_skinsrestorer_command(skin_url: &str, slim: bool) -> String {
    let variant = if slim { "slim" } else { "classic" };
    let trimmed = skin_url.trim();
    if trimmed.starts_with('"') && trimmed.ends_with('"') {
        format!("/skin url {trimmed} {variant}")
    } else {
        format!("/skin url \"{trimmed}\" {variant}")
    }
}

pub async fn upload_offline_skin(
    http: &reqwest::Client,
    endpoint: &str,
    username: &str,
    mut png: Vec<u8>,
    mut slim: bool,
) -> Result<String, String> {
    if png.len() > MAX_TEXTURE_BYTES {
        return Err("Skin file is too large.".into());
    }

    if image::guess_format(&png).ok() != Some(image::ImageFormat::Png) {
        return Err("Skin must be a PNG file.".into());
    }

    let decoded = image::load_from_memory(&png).map_err(|e| e.to_string())?;

    if decoded.width() != 64 || !matches!(decoded.height(), 32 | 64) {
        return Err("Skin must be a 64x64 or 64x32 PNG.".into());
    }

    if decoded.height() == 32 {
        let rgba = decoded.to_rgba8();
        let upgraded = upgrade_legacy_skin(&rgba);
        let mut buffer = std::io::Cursor::new(Vec::with_capacity(4096));
        upgraded
            .write_to(&mut buffer, image::ImageFormat::Png)
            .map_err(|e| e.to_string())?;
        png = buffer.into_inner();
        slim = false;
    }

    let target_url = if endpoint.trim().is_empty() {
        crate::utils::links::DEFAULT_SKIN_SERVER_URL
    } else {
        endpoint.trim()
    };

    let model_str = if slim { "slim" } else { "classic" };
    let filename = format!(
        "{}.png",
        if username.trim().is_empty() {
            "skin"
        } else {
            username.trim()
        }
    );

    let part = reqwest::multipart::Part::bytes(png)
        .file_name(filename)
        .mime_str("image/png")
        .map_err(|e| e.to_string())?;

    let form = reqwest::multipart::Form::new()
        .text("username", username.trim().to_string())
        .text("model", model_str.to_string())
        .text("variant", model_str.to_string())
        .part("file", part);

    let response = http
        .post(target_url)
        .multipart(form)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let status = response.status();
    if !status.is_success() {
        let body = response.text().await.unwrap_or_default();
        return Err(format!(
            "Upload to skin server failed (HTTP {status}): {body}"
        ));
    }

    let bytes = response.bytes().await.map_err(|e| e.to_string())?;
    if let Ok(json) = serde_json::from_slice::<serde_json::Value>(&bytes) {
        if let Some(url) = extract_url_from_json(&json, Some(target_url)) {
            return Ok(url);
        }
    }

    let text = String::from_utf8_lossy(&bytes).trim().to_string();
    if let Some(resolved) = normalize_skin_url(&text, Some(target_url)) {
        return Ok(resolved);
    }

    Err(format!(
        "Skin server responded successfully but did not provide a URL: {text}"
    ))
}

fn normalize_skin_url(val: &str, base_url: Option<&str>) -> Option<String> {
    let trimmed = val.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return Some(trimmed.to_string());
    }
    if let Some(base) = base_url {
        if let Ok(base_parsed) = reqwest::Url::parse(base) {
            if let Ok(joined) = base_parsed.join(trimmed) {
                return Some(joined.to_string());
            }
        }
    }
    None
}

fn extract_url_from_json(json: &serde_json::Value, base_url: Option<&str>) -> Option<String> {
    for ptr in [
        "/url",
        "/skin_url",
        "/direct_url",
        "/file_url",
        "/download_url",
        "/imageUrl",
        "/image_url",
        "/data/url",
        "/data/skin_url",
        "/data/texture/url",
        "/skin/texture/url",
        "/skin/url",
        "/texture/url",
        "/result/url",
        "/response/url",
        "/files/0/url",
    ] {
        if let Some(val) = json.pointer(ptr).and_then(|v| v.as_str()) {
            if let Some(resolved) = normalize_skin_url(val, base_url) {
                return Some(resolved);
            }
        }
    }

    find_url_in_value(json, base_url)
}

fn find_url_in_value(value: &serde_json::Value, base_url: Option<&str>) -> Option<String> {
    match value {
        serde_json::Value::Object(map) => {
            for (key, val) in map {
                let lower = key.to_lowercase();
                if lower.contains("url") || lower.contains("link") {
                    if let Some(s) = val.as_str() {
                        if let Some(resolved) = normalize_skin_url(s, base_url) {
                            return Some(resolved);
                        }
                    }
                }
                if let Some(found) = find_url_in_value(val, base_url) {
                    return Some(found);
                }
            }
            None
        }
        serde_json::Value::Array(arr) => {
            for item in arr {
                if let Some(found) = find_url_in_value(item, base_url) {
                    return Some(found);
                }
            }
            None
        }
        serde_json::Value::String(s) => normalize_skin_url(s, base_url),
        _ => None,
    }
}

pub fn instance_has_skin_mod(game_dir: &std::path::Path) -> bool {
    has_skin_mod_jar(&game_dir.join("mods"), 2)
}

fn has_skin_mod_jar(dir: &std::path::Path, depth: usize) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if depth > 0 && has_skin_mod_jar(&path, depth - 1) {
                return true;
            }
            continue;
        }

        let Some(file_name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let lower = file_name.to_ascii_lowercase();
        if lower.ends_with(".jar")
            && (lower.contains("customskinloader") || lower.contains("offlineskins"))
        {
            return true;
        }
    }

    false
}

pub fn sync_instance_skins(
    skins_dir: &std::path::Path,
    game_dir: &std::path::Path,
    username: &str,
) -> Result<(), String> {
    let clean_user = username.trim();
    if clean_user.is_empty() {
        return Ok(());
    }

    let source_skin = skins_dir.join(format!("{clean_user}.png"));
    let csl_dir = game_dir.join("CustomSkinLoader");
    let csl_local_skins = csl_dir.join("LocalSkin").join("skins");
    let csl_legacy_skins = csl_dir.join("skins");
    let offlineskins_dir = game_dir.join("config").join("offlineskins");
    let generic_skins = game_dir.join("skins");
    let cached_skins = game_dir.join("cachedImages").join("skins");

    let skin_dirs = [
        &csl_local_skins,
        &csl_legacy_skins,
        &offlineskins_dir,
        &generic_skins,
        &cached_skins,
    ];

    let csl_local_capes = csl_dir.join("LocalSkin").join("capes");
    let csl_legacy_capes = csl_dir.join("capes");
    let cached_capes = game_dir.join("cachedImages").join("capes");
    let offlineskins_capes = offlineskins_dir.join("capes");
    let generic_capes = game_dir.join("capes");

    let cape_dirs = [
        &csl_local_capes,
        &csl_legacy_capes,
        &cached_capes,
        &offlineskins_capes,
        &generic_capes,
    ];

    if source_skin.is_file() {
        let skin_bytes = std::fs::read(&source_skin).map_err(|e| e.to_string())?;

        for dir in skin_dirs {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            let dest = dir.join(format!("{clean_user}.png"));
            let _ = std::fs::write(dest, &skin_bytes);
        }

        let source_cape = skins_dir.join(format!("{clean_user}_cape.png"));
        if source_cape.is_file() {
            if let Ok(cape_bytes) = std::fs::read(&source_cape) {
                for dir in cape_dirs {
                    if std::fs::create_dir_all(dir).is_ok() {
                        let _ = std::fs::write(dir.join(format!("{clean_user}.png")), &cape_bytes);
                    }
                }
                if std::fs::create_dir_all(&offlineskins_dir).is_ok() {
                    let _ = std::fs::write(
                        offlineskins_dir.join(format!("{clean_user}_cape.png")),
                        &cape_bytes,
                    );
                }
            }
        }

        ensure_custom_skin_loader_config(&csl_dir)?;
    } else {
        for dir in skin_dirs {
            let target = dir.join(format!("{clean_user}.png"));
            if target.is_file() {
                let _ = std::fs::remove_file(target);
            }
        }
        for dir in cape_dirs {
            let target = dir.join(format!("{clean_user}.png"));
            if target.is_file() {
                let _ = std::fs::remove_file(target);
            }
        }
        let offlineskins_cape_file = offlineskins_dir.join(format!("{clean_user}_cape.png"));
        if offlineskins_cape_file.is_file() {
            let _ = std::fs::remove_file(offlineskins_cape_file);
        }
    }

    Ok(())
}

pub fn clean_instance_skins(game_dir: &std::path::Path, username: &str) -> Result<(), String> {
    let empty_dir = std::path::PathBuf::new();
    sync_instance_skins(&empty_dir, game_dir, username)
}

fn ensure_custom_skin_loader_config(csl_dir: &std::path::Path) -> Result<(), String> {
    std::fs::create_dir_all(csl_dir).map_err(|e| e.to_string())?;
    let config_path = csl_dir.join("CustomSkinLoader.json");

    if !config_path.exists() {
        let default_config = serde_json::json!({
            "version": "14.12",
            "loadlist": [
                {
                    "name": "LocalSkin",
                    "type": "Legacy",
                    "checkPNG": false,
                    "skin": "LocalSkin/skins/{USERNAME}.png",
                    "model": "auto",
                    "cape": "LocalSkin/capes/{USERNAME}.png",
                    "elytra": "LocalSkin/elytras/{USERNAME}.png"
                },
                {
                    "name": "MojangAPI",
                    "type": "MojangAPI"
                }
            ]
        });
        let formatted = serde_json::to_string_pretty(&default_config).map_err(|e| e.to_string())?;
        std::fs::write(&config_path, formatted).map_err(|e| e.to_string())?;
        return Ok(());
    }

    let existing_text = std::fs::read_to_string(&config_path).map_err(|e| e.to_string())?;
    if let Ok(mut parsed) = serde_json::from_str::<serde_json::Value>(&existing_text) {
        if let Some(list) = parsed.get_mut("loadlist").and_then(|v| v.as_array_mut()) {
            let has_local_skin = list
                .iter()
                .any(|entry| entry.get("name").and_then(|n| n.as_str()) == Some("LocalSkin"));
            if !has_local_skin {
                let local_entry = serde_json::json!({
                    "name": "LocalSkin",
                    "type": "Legacy",
                    "checkPNG": false,
                    "skin": "LocalSkin/skins/{USERNAME}.png",
                    "model": "auto",
                    "cape": "LocalSkin/capes/{USERNAME}.png",
                    "elytra": "LocalSkin/elytras/{USERNAME}.png"
                });
                list.insert(0, local_entry);
                if let Ok(updated) = serde_json::to_string_pretty(&parsed) {
                    let _ = std::fs::write(&config_path, updated);
                }
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_skinsrestorer_command_formatting() {
        assert_eq!(
            build_skinsrestorer_command("https://demonz.org/skins/Steve.png", false),
            "/skin url \"https://demonz.org/skins/Steve.png\" classic"
        );
        assert_eq!(
            build_skinsrestorer_command("https://demonz.org/skins/Alex.png", true),
            "/skin url \"https://demonz.org/skins/Alex.png\" slim"
        );
        assert_eq!(
            build_skinsrestorer_command("\"https://demonz.org/skins/Quoted.png\"", false),
            "/skin url \"https://demonz.org/skins/Quoted.png\" classic"
        );
    }

    #[test]
    fn test_detects_skin_mods_in_instance_mod_folders() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!instance_has_skin_mod(dir.path()));

        let mods = dir.path().join("mods");
        std::fs::create_dir_all(&mods).unwrap();
        std::fs::write(mods.join("sodium.jar"), b"jar").unwrap();
        assert!(!instance_has_skin_mod(dir.path()));

        std::fs::write(mods.join("CustomSkinLoader_Universal-15.0.1.jar"), b"jar").unwrap();
        assert!(instance_has_skin_mod(dir.path()));

        std::fs::remove_file(mods.join("CustomSkinLoader_Universal-15.0.1.jar")).unwrap();
        let nested = mods.join("1.20.1");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::write(nested.join("OfflineSkins-1.20.1.jar"), b"jar").unwrap();
        assert!(instance_has_skin_mod(dir.path()));
    }

    #[test]
    fn test_extract_url_from_various_json_structures() {
        let v1 = serde_json::json!({ "url": "https://demonz.org/api/skins/download/123.png" });
        assert_eq!(
            extract_url_from_json(&v1, None).as_deref(),
            Some("https://demonz.org/api/skins/download/123.png")
        );

        let v2 = serde_json::json!({ "direct_url": "https://cdn.demonz.org/skin.png" });
        assert_eq!(
            extract_url_from_json(&v2, None).as_deref(),
            Some("https://cdn.demonz.org/skin.png")
        );

        let v3 = serde_json::json!({
            "data": {
                "texture": {
                    "url": "https://textures.minecraft.net/texture/abc"
                }
            }
        });
        assert_eq!(
            extract_url_from_json(&v3, None).as_deref(),
            Some("https://textures.minecraft.net/texture/abc")
        );

        let v4 = serde_json::json!({
            "skin": {
                "texture": {
                    "url": "https://textures.minecraft.net/texture/mskin"
                }
            }
        });
        assert_eq!(
            extract_url_from_json(&v4, None).as_deref(),
            Some("https://textures.minecraft.net/texture/mskin")
        );

        let v5 = serde_json::json!({ "url": "/api/skins/download/999.png" });
        assert_eq!(
            extract_url_from_json(&v5, Some("https://demonz.org/api/skins/upload")).as_deref(),
            Some("https://demonz.org/api/skins/download/999.png")
        );

        let invalid = serde_json::json!({ "status": "ok" });
        assert_eq!(extract_url_from_json(&invalid, None), None);
    }

    #[test]
    fn test_detect_slim_skin_distinguishes_classic_and_slim() {
        let mut classic = image::RgbaImage::new(64, 64);
        for y in 20..32 {
            for x in 40..56 {
                classic.put_pixel(x, y, image::Rgba([40, 40, 40, 255]));
            }
        }
        assert!(!detect_slim_skin(&classic));

        let mut slim = image::RgbaImage::new(64, 64);
        for y in 20..32 {
            for x in 40..54 {
                slim.put_pixel(x, y, image::Rgba([40, 40, 40, 255]));
            }
        }
        assert!(detect_slim_skin(&slim));
    }

    #[test]
    fn test_normalize_mirrors_empty_left_limbs_in_64x64() {
        let mut partial = image::RgbaImage::new(64, 64);
        for y in 16..32 {
            for x in 40..56 {
                partial.put_pixel(x, y, image::Rgba([90, 120, 160, 255]));
            }
            for x in 0..16 {
                partial.put_pixel(x, y, image::Rgba([50, 70, 90, 255]));
            }
        }
        let (fixed, slim) = normalize_skin_image(partial).unwrap();
        assert!(!slim);
        assert_eq!(fixed.get_pixel(36, 52).0[3], 255);
        assert_eq!(fixed.get_pixel(20, 52).0[3], 255);
    }

    #[test]
    fn test_upgrade_legacy_skin_converts_to_64x64() {
        let legacy = image::RgbaImage::new(64, 32);
        let upgraded = upgrade_legacy_skin(&legacy);
        assert_eq!(upgraded.dimensions(), (64, 64));
    }

    #[test]
    fn test_sync_instance_skins_creates_expected_tree_and_config() {
        let temp = tempfile::tempdir().unwrap();
        let skins_dir = temp.path().join("skins");
        let game_dir = temp.path().join("game");
        std::fs::create_dir_all(&skins_dir).unwrap();

        let dummy_skin = vec![137, 80, 78, 71, 13, 10, 26, 10];
        let dummy_cape = vec![137, 80, 78, 71, 13, 10, 26, 11];
        std::fs::write(skins_dir.join("TestPlayer.png"), &dummy_skin).unwrap();
        std::fs::write(skins_dir.join("TestPlayer_cape.png"), &dummy_cape).unwrap();

        let sync_result = sync_instance_skins(&skins_dir, &game_dir, "TestPlayer");
        assert!(sync_result.is_ok());

        let csl_skin = game_dir
            .join("CustomSkinLoader")
            .join("LocalSkin")
            .join("skins")
            .join("TestPlayer.png");
        assert!(csl_skin.is_file());
        assert_eq!(std::fs::read(csl_skin).unwrap(), dummy_skin);

        let offlineskins_skin = game_dir
            .join("config")
            .join("offlineskins")
            .join("TestPlayer.png");
        assert!(offlineskins_skin.is_file());
        assert_eq!(std::fs::read(offlineskins_skin).unwrap(), dummy_skin);

        let csl_cape = game_dir
            .join("CustomSkinLoader")
            .join("LocalSkin")
            .join("capes")
            .join("TestPlayer.png");
        assert!(csl_cape.is_file());
        assert_eq!(std::fs::read(csl_cape).unwrap(), dummy_cape);

        let offlineskins_cape = game_dir
            .join("config")
            .join("offlineskins")
            .join("capes")
            .join("TestPlayer.png");
        assert!(offlineskins_cape.is_file());
        assert_eq!(std::fs::read(offlineskins_cape).unwrap(), dummy_cape);

        let generic_skin = game_dir.join("skins").join("TestPlayer.png");
        assert!(generic_skin.is_file());
        assert_eq!(std::fs::read(generic_skin).unwrap(), dummy_skin);

        let csl_config = game_dir
            .join("CustomSkinLoader")
            .join("CustomSkinLoader.json");
        assert!(csl_config.is_file());
        let content = std::fs::read_to_string(csl_config).unwrap();
        assert!(content.contains("\"LocalSkin\""));
        assert!(content.contains("LocalSkin/skins/{USERNAME}.png"));

        let remove_result = sync_instance_skins(&skins_dir, &game_dir, "GhostPlayer");
        assert!(remove_result.is_ok());

        std::fs::remove_file(skins_dir.join("TestPlayer.png")).unwrap();
        std::fs::remove_file(skins_dir.join("TestPlayer_cape.png")).unwrap();
        let clean_result = sync_instance_skins(&skins_dir, &game_dir, "TestPlayer");
        assert!(clean_result.is_ok());
        assert!(!game_dir
            .join("CustomSkinLoader")
            .join("LocalSkin")
            .join("skins")
            .join("TestPlayer.png")
            .exists());
        assert!(!game_dir
            .join("config")
            .join("offlineskins")
            .join("TestPlayer.png")
            .exists());
        assert!(!game_dir.join("skins").join("TestPlayer.png").exists());
    }

    #[test]
    fn test_sync_instance_skins_preserves_existing_custom_skin_loader_json() {
        let temp = tempfile::tempdir().unwrap();
        let skins_dir = temp.path().join("skins");
        let game_dir = temp.path().join("game");
        let csl_dir = game_dir.join("CustomSkinLoader");
        std::fs::create_dir_all(&skins_dir).unwrap();
        std::fs::create_dir_all(&csl_dir).unwrap();

        std::fs::write(skins_dir.join("Modder.png"), b"pngdata").unwrap();

        let initial_json = serde_json::json!({
            "version": "14.12",
            "loadlist": [
                {
                    "name": "CustomServer",
                    "type": "Custom"
                }
            ]
        });
        std::fs::write(
            csl_dir.join("CustomSkinLoader.json"),
            serde_json::to_string(&initial_json).unwrap(),
        )
        .unwrap();

        let res = sync_instance_skins(&skins_dir, &game_dir, "Modder");
        assert!(res.is_ok());

        let updated_text = std::fs::read_to_string(csl_dir.join("CustomSkinLoader.json")).unwrap();
        let updated: serde_json::Value = serde_json::from_str(&updated_text).unwrap();
        let loadlist = updated.get("loadlist").unwrap().as_array().unwrap();
        assert_eq!(loadlist.len(), 2);
        assert_eq!(loadlist[0]["name"], "LocalSkin");
        assert_eq!(loadlist[1]["name"], "CustomServer");

        let res_repeat = sync_instance_skins(&skins_dir, &game_dir, "Modder");
        assert!(res_repeat.is_ok());
        let updated_repeat: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(csl_dir.join("CustomSkinLoader.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(
            updated_repeat
                .get("loadlist")
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn test_clean_instance_skins_removes_mod_skins() {
        let temp = tempfile::tempdir().unwrap();
        let game_dir = temp.path().join("game");
        let offlineskins = game_dir.join("config").join("offlineskins");
        let csl = game_dir
            .join("CustomSkinLoader")
            .join("LocalSkin")
            .join("skins");
        std::fs::create_dir_all(&offlineskins).unwrap();
        std::fs::create_dir_all(&csl).unwrap();

        std::fs::write(offlineskins.join("Hero.png"), b"skin").unwrap();
        std::fs::write(csl.join("Hero.png"), b"skin").unwrap();

        assert!(clean_instance_skins(&game_dir, "Hero").is_ok());
        assert!(!offlineskins.join("Hero.png").exists());
        assert!(!csl.join("Hero.png").exists());
    }
}
