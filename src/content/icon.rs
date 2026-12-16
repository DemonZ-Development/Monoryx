use crate::content::store::ContentKind;
use std::io::Read as _;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct IconImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

const MAX_ICON_BYTES: usize = 2 * 1024 * 1024;
const MAX_META_BYTES: usize = 512 * 1024;

fn read_zip_entry_limited(
    archive: &mut zip::ZipArchive<std::fs::File>,
    name: &str,
) -> Option<Vec<u8>> {
    let mut entry = archive.by_name(name).ok()?;
    if entry.size() > MAX_ICON_BYTES as u64 {
        return None;
    }
    let mut buf = Vec::with_capacity(entry.size() as usize);
    entry.read_to_end(&mut buf).ok()?;
    Some(buf)
}

fn trim_transparent_border(img: image::RgbaImage) -> image::RgbaImage {
    let (width, height) = img.dimensions();
    let mut min_x = width;
    let mut min_y = height;
    let mut max_x = 0u32;
    let mut max_y = 0u32;
    let mut found = false;
    for y in 0..height {
        for x in 0..width {
            if img.get_pixel(x, y).0[3] > 8 {
                found = true;
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    if !found {
        return img;
    }
    let pad = 4u32;
    let x0 = min_x.saturating_sub(pad);
    let y0 = min_y.saturating_sub(pad);
    let x1 = (max_x + pad).min(width - 1);
    let y1 = (max_y + pad).min(height - 1);
    if x0 == 0 && y0 == 0 && x1 == width - 1 && y1 == height - 1 {
        return img;
    }
    let mut out = image::RgbaImage::new(x1 - x0 + 1, y1 - y0 + 1);
    for y in y0..=y1 {
        for x in x0..=x1 {
            out.put_pixel(x - x0, y - y0, *img.get_pixel(x, y));
        }
    }
    out
}

fn decode_icon(bytes: &[u8]) -> Option<IconImage> {
    let img = image::load_from_memory(bytes).ok()?;
    let thumb = img.thumbnail(96, 96);
    let rgba = trim_transparent_border(thumb.to_rgba8());
    let (width, height) = rgba.dimensions();
    Some(IconImage {
        width,
        height,
        rgba: rgba.into_raw(),
    })
}

fn icon_path_from_mod_json(text: &[u8]) -> Option<String> {
    let value: serde_json::Value = serde_json::from_slice(text).ok()?;
    match value.get("icon")? {
        serde_json::Value::String(path) => Some(path.trim().trim_start_matches('/').to_string()),
        serde_json::Value::Object(map) => map
            .values()
            .find_map(|v| v.as_str().map(str::trim))
            .map(|s| s.trim_start_matches('/').to_string()),
        _ => None,
    }
}

fn icon_path_from_mods_toml(text: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(text);
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("logoFile") {
            if let Some(eq) = rest.find('=') {
                let value = rest[eq + 1..].trim().trim_matches('"').trim_matches('\'');
                if !value.is_empty() {
                    return Some(value.trim_start_matches('/').to_string());
                }
            }
        }
    }
    None
}

fn zip_entry_names_limited(archive: &mut zip::ZipArchive<std::fs::File>) -> Vec<String> {
    let mut names = Vec::new();
    for i in 0..archive.len().min(512) {
        if let Ok(entry) = archive.by_index(i) {
            names.push(entry.name().to_string());
        }
    }
    names
}

#[must_use]
pub fn extract_content_icon(path: &Path, kind: ContentKind) -> Option<IconImage> {
    if path.extension().and_then(|e| e.to_str()) != Some("zip")
        && path.extension().and_then(|e| e.to_str()) != Some("jar")
    {
        return None;
    }
    let file = std::fs::File::open(path).ok()?;
    let mut archive = zip::ZipArchive::new(file).ok()?;

    let mut icon_entry: Option<String> = None;
    for meta_name in ["fabric.mod.json", "quilt.mod.json"] {
        if let Some(bytes) = read_zip_entry_limited(&mut archive, meta_name) {
            if bytes.len() <= MAX_META_BYTES {
                icon_entry = icon_path_from_mod_json(&bytes).or(icon_entry);
            }
        }
    }
    if icon_entry.is_none() {
        if let Some(bytes) = read_zip_entry_limited(&mut archive, "META-INF/mods.toml") {
            if bytes.len() <= MAX_META_BYTES {
                icon_entry = icon_path_from_mods_toml(&bytes);
            }
        }
    }
    if let Some(entry_name) = icon_entry {
        if let Some(bytes) = read_zip_entry_limited(&mut archive, &entry_name) {
            if let Some(icon) = decode_icon(&bytes) {
                return Some(icon);
            }
        }
    }

    if kind == ContentKind::Resourcepack {
        if let Some(bytes) = read_zip_entry_limited(&mut archive, "pack.png") {
            if let Some(icon) = decode_icon(&bytes) {
                return Some(icon);
            }
        }
    }

    let names = zip_entry_names_limited(&mut archive);
    let candidate = names.iter().find(|name| {
        let lower = name.to_ascii_lowercase();
        lower.starts_with("assets/")
            && (lower.ends_with("/icon.png")
                || lower.ends_with("/logo.png")
                || lower == "assets/icon.png"
                || lower.ends_with("pack.png"))
    });
    if let Some(name) = candidate.cloned() {
        if let Some(bytes) = read_zip_entry_limited(&mut archive, &name) {
            return decode_icon(&bytes);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write as _;

    fn tiny_png_bytes() -> Vec<u8> {
        let img = image::RgbaImage::from_pixel(8, 8, image::Rgba([200, 40, 60, 255]));
        let mut cursor = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut cursor, image::ImageFormat::Png)
            .unwrap();
        cursor.into_inner()
    }

    fn write_zip(path: &Path, entries: &[(&str, &[u8])]) {
        let file = std::fs::File::create(path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default();
        for (name, bytes) in entries {
            zip.start_file(*name, options).unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap();
    }

    #[test]
    fn extracts_fabric_mod_icon_from_jar() {
        let dir = tempfile::tempdir().unwrap();
        let jar = dir.path().join("mymod.jar");
        let png = tiny_png_bytes();
        write_zip(
            &jar,
            &[
                (
                    "fabric.mod.json",
                    br#"{"id":"mymod","icon":"assets/mymod/icon.png"}"#,
                ),
                ("assets/mymod/icon.png", &png),
            ],
        );
        let icon = extract_content_icon(&jar, ContentKind::Mod).expect("icon");
        assert_eq!(icon.width, 96);
        assert_eq!(icon.height, 96);
        assert_eq!(icon.rgba.len(), 96 * 96 * 4);
    }

    #[test]
    fn extracts_resource_pack_png() {
        let dir = tempfile::tempdir().unwrap();
        let pack = dir.path().join("pack.zip");
        let png = tiny_png_bytes();
        write_zip(&pack, &[("pack.png", &png), ("pack.mcmeta", b"{}")]);
        let icon = extract_content_icon(&pack, ContentKind::Resourcepack).expect("icon");
        assert_eq!(icon.width, 96);
    }

    #[test]
    fn padded_icon_is_trimmed_to_its_visible_bounds() {
        let dir = tempfile::tempdir().unwrap();
        let jar = dir.path().join("padded.jar");
        let mut img = image::RgbaImage::new(32, 32);
        for y in 8..24 {
            for x in 8..24 {
                img.put_pixel(x, y, image::Rgba([40, 180, 90, 255]));
            }
        }
        let mut cursor = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut cursor, image::ImageFormat::Png)
            .unwrap();
        let png = cursor.into_inner();
        write_zip(
            &jar,
            &[
                (
                    "fabric.mod.json",
                    br#"{"id":"padded","icon":"assets/padded/icon.png"}"#,
                ),
                ("assets/padded/icon.png", &png),
            ],
        );
        let icon = extract_content_icon(&jar, ContentKind::Mod).expect("icon");
        assert!(icon.width < 96 && icon.width >= 48, "width {}", icon.width);
        assert_eq!(icon.height, icon.width);
        assert_eq!(icon.rgba.len(), (icon.width * icon.height * 4) as usize);
    }

    #[test]
    fn missing_icon_returns_none() {
        let dir = tempfile::tempdir().unwrap();
        let jar = dir.path().join("plain.jar");
        write_zip(&jar, &[("com/example/Main.class", &[1, 2, 3])]);
        assert!(extract_content_icon(&jar, ContentKind::Mod).is_none());
    }
}
