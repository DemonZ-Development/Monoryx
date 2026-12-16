use crate::config::FontChoice;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

pub const MIN_FONT_SCALE: f32 = 0.85;
pub const MAX_FONT_SCALE: f32 = 1.30;
const MAX_CUSTOM_FONT_BYTES: usize = 24 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemFontEntry {
    pub name: String,
    pub path: PathBuf,
}

#[must_use]
pub fn clamp_font_scale(scale: f32) -> f32 {
    if scale.is_finite() {
        scale.clamp(MIN_FONT_SCALE, MAX_FONT_SCALE)
    } else {
        1.0
    }
}

pub fn validate_font_bytes(bytes: &[u8]) -> Result<(), String> {
    if bytes.len() < 12 {
        return Err("Font file is too small or empty.".to_string());
    }
    if bytes.len() > MAX_CUSTOM_FONT_BYTES {
        return Err("Font file exceeds the 24 MB size limit.".to_string());
    }
    let magic = &bytes[..4];
    let valid = magic == [0x00, 0x01, 0x00, 0x00]
        || magic == b"OTTO"
        || magic == b"true"
        || magic == b"ttcf";
    if !valid {
        return Err("Unsupported font format. Choose a valid .ttf or .otf file.".to_string());
    }
    Ok(())
}

pub fn import_custom_font(source: &Path, fonts_dir: &Path) -> Result<String, String> {
    let ext = source
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    if ext != "ttf" && ext != "otf" {
        return Err("Only .ttf and .otf font files are supported.".to_string());
    }
    let raw_name = source
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "Font file has an invalid file name.".to_string())?;
    crate::utils::fs::safe_file_name(raw_name).map_err(|e| e.user_message())?;
    let bytes = std::fs::read(source).map_err(|e| format!("Could not read font file: {e}"))?;
    validate_font_bytes(&bytes)?;
    std::fs::create_dir_all(fonts_dir)
        .map_err(|e| format!("Could not create fonts folder: {e}"))?;
    let dest = fonts_dir.join(raw_name);
    crate::utils::fs::atomic_write(&dest, &bytes)
        .map_err(|e| format!("Could not save font file: {e}"))?;
    invalidate_cached_path(&dest);
    Ok(raw_name.to_string())
}

pub fn delete_custom_font(file_name: &str, fonts_dir: &Path) -> Result<(), String> {
    crate::utils::fs::safe_file_name(file_name).map_err(|e| e.user_message())?;
    let path = fonts_dir.join(file_name);
    if path.is_file() {
        std::fs::remove_file(&path).map_err(|e| format!("Could not remove font file: {e}"))?;
    }
    invalidate_cached_path(&path);
    Ok(())
}

#[must_use]
pub fn list_custom_fonts(fonts_dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(fonts_dir) else {
        return Vec::new();
    };
    let mut files: Vec<String> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if !path.is_file() {
                return None;
            }
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(str::to_ascii_lowercase)?;
            if ext != "ttf" && ext != "otf" {
                return None;
            }
            let name = entry.file_name().to_str()?.to_string();
            crate::utils::fs::safe_file_name(&name).ok()?;
            Some(name)
        })
        .collect();
    files.sort_by_key(|a| a.to_ascii_lowercase());
    files
}

#[must_use]
pub fn list_system_fonts() -> &'static [SystemFontEntry] {
    static CATALOG: OnceLock<Vec<SystemFontEntry>> = OnceLock::new();
    CATALOG.get_or_init(discover_system_fonts)
}

fn discover_system_fonts() -> Vec<SystemFontEntry> {
    let mut by_family: HashMap<String, (u8, SystemFontEntry)> = HashMap::new();
    let mut scratch = Vec::new();
    for path in collect_system_font_paths() {
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let lower_stem = stem.to_ascii_lowercase();
        if is_symbol_font(&lower_stem) {
            continue;
        }
        let (family, weight_rank) = read_sfnt_family(&path, &mut scratch)
            .unwrap_or_else(|| (prettify_stem(stem), stem_style_rank(&lower_stem)));
        let trimmed = family.trim();
        if trimmed.is_empty() || is_symbol_font(&trimmed.to_ascii_lowercase()) {
            continue;
        }
        let key = trimmed.to_ascii_lowercase();
        let entry = SystemFontEntry {
            name: trimmed.to_string(),
            path,
        };
        match by_family.get(&key) {
            Some((existing_rank, _)) if *existing_rank <= weight_rank => {}
            _ => {
                by_family.insert(key, (weight_rank, entry));
            }
        }
    }
    let mut list: Vec<SystemFontEntry> = by_family.into_values().map(|(_, e)| e).collect();
    list.sort_by(|a, b| {
        a.name
            .to_ascii_lowercase()
            .cmp(&b.name.to_ascii_lowercase())
    });
    list
}

fn is_symbol_font(lower: &str) -> bool {
    const BLOCKED: &[&str] = &[
        "webdings",
        "wingding",
        "symbol",
        "marlett",
        "holomdl2",
        "segmdl2",
        "segoeicons",
        "segoe fluent",
        "segoe mdl2",
        "mtextra",
        "opensymbol",
        "dingbats",
        "bookshelf",
        "refspcl",
        "outl",
        "emoji",
    ];
    BLOCKED.iter().any(|item| lower.contains(item))
}

fn stem_style_rank(lower: &str) -> u8 {
    if lower.ends_with("bi")
        || lower.ends_with("z")
        || lower.contains("bolditalic")
        || lower.contains("bold-italic")
    {
        4
    } else if lower.contains("italic") || lower.contains("oblique") || lower.ends_with('i') {
        3
    } else if lower.contains("bold") || lower.contains("black") || lower.contains("heavy") {
        2
    } else if lower.contains("light") || lower.contains("thin") {
        1
    } else {
        0
    }
}

fn prettify_stem(stem: &str) -> String {
    stem.replace(['_', '-'], " ")
}

fn collect_system_font_paths() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    #[cfg(target_os = "windows")]
    {
        dirs.push(PathBuf::from(r"C:\Windows\Fonts"));
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            dirs.push(
                PathBuf::from(local)
                    .join("Microsoft")
                    .join("Windows")
                    .join("Fonts"),
            );
        }
    }
    #[cfg(target_os = "macos")]
    {
        dirs.push(PathBuf::from("/System/Library/Fonts"));
        dirs.push(PathBuf::from("/System/Library/Fonts/Supplemental"));
        dirs.push(PathBuf::from("/Library/Fonts"));
        if let Ok(home) = std::env::var("HOME") {
            dirs.push(PathBuf::from(home).join("Library").join("Fonts"));
        }
    }
    #[cfg(target_os = "linux")]
    {
        dirs.push(PathBuf::from("/usr/share/fonts"));
        dirs.push(PathBuf::from("/usr/local/share/fonts"));
        if let Ok(home) = std::env::var("HOME") {
            dirs.push(
                PathBuf::from(&home)
                    .join(".local")
                    .join("share")
                    .join("fonts"),
            );
            dirs.push(PathBuf::from(home).join(".fonts"));
        }
    }

    let mut out = Vec::new();
    for dir in dirs {
        scan_font_dir(&dir, 0, &mut out);
    }
    out
}

fn scan_font_dir(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > 3 || out.len() >= 1200 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if out.len() >= 1200 {
            break;
        }
        let path = entry.path();
        if path.is_dir() {
            scan_font_dir(&path, depth + 1, out);
            continue;
        }
        if !path.is_file() {
            continue;
        }
        let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
            continue;
        };
        if ext.eq_ignore_ascii_case("ttf") || ext.eq_ignore_ascii_case("otf") {
            out.push(path);
        }
    }
}

fn read_sfnt_family(path: &Path, scratch: &mut Vec<u8>) -> Option<(String, u8)> {
    use std::io::{Read, Seek, SeekFrom};
    let mut file = std::fs::File::open(path).ok()?;
    let mut header = [0u8; 12];
    file.read_exact(&mut header).ok()?;
    let magic = &header[..4];
    if magic != [0x00, 0x01, 0x00, 0x00] && magic != b"OTTO" && magic != b"true" {
        return None;
    }
    let num_tables = u16::from_be_bytes([header[4], header[5]]) as usize;
    if num_tables == 0 || num_tables > 128 {
        return None;
    }
    let mut table_dir = [0u8; 128 * 16];
    let dir_bytes = &mut table_dir[..num_tables * 16];
    file.read_exact(dir_bytes).ok()?;
    let mut name_offset = None;
    let mut name_len = 0usize;
    for chunk in dir_bytes.as_chunks::<16>().0 {
        if &chunk[0..4] == b"name" {
            name_offset =
                Some(u32::from_be_bytes([chunk[8], chunk[9], chunk[10], chunk[11]]) as u64);
            name_len = u32::from_be_bytes([chunk[12], chunk[13], chunk[14], chunk[15]]) as usize;
            break;
        }
    }
    let offset = name_offset?;
    if !(6..=256 * 1024).contains(&name_len) {
        return None;
    }
    file.seek(SeekFrom::Start(offset)).ok()?;
    scratch.resize(name_len, 0);
    file.read_exact(scratch).ok()?;
    parse_sfnt_name_table(scratch)
}

fn parse_sfnt_name_table(buf: &[u8]) -> Option<(String, u8)> {
    if buf.len() < 6 {
        return None;
    }
    let count = u16::from_be_bytes([buf[2], buf[3]]) as usize;
    let string_offset = u16::from_be_bytes([buf[4], buf[5]]) as usize;
    let mut family: Option<(u8, String)> = None;
    let mut subfamily: Option<(u8, String)> = None;

    for idx in 0..count {
        let base = 6 + idx * 12;
        if base + 12 > buf.len() {
            break;
        }
        let platform_id = u16::from_be_bytes([buf[base], buf[base + 1]]);
        let encoding_id = u16::from_be_bytes([buf[base + 2], buf[base + 3]]);
        let language_id = u16::from_be_bytes([buf[base + 4], buf[base + 5]]);
        let name_id = u16::from_be_bytes([buf[base + 6], buf[base + 7]]);
        let length = u16::from_be_bytes([buf[base + 8], buf[base + 9]]) as usize;
        let str_off = u16::from_be_bytes([buf[base + 10], buf[base + 11]]) as usize;
        if name_id != 1 && name_id != 2 && name_id != 16 {
            continue;
        }
        let start = string_offset.checked_add(str_off)?;
        let end = start.checked_add(length)?;
        let raw = buf.get(start..end)?;
        let decoded = decode_name_record(platform_id, encoding_id, raw)?;
        let trimmed = decoded.trim();
        if trimmed.is_empty() {
            continue;
        }
        let priority = match (platform_id, language_id) {
            (3, 0x0409) => 0,
            (3, _) => 1,
            (0, _) => 2,
            (1, 0) => 3,
            _ => 4,
        };
        if name_id == 1 || name_id == 16 {
            let bonus = if name_id == 16 { 0 } else { 1 };
            let score = priority * 2 + bonus;
            if family.as_ref().is_none_or(|(p, _)| score < *p) {
                family = Some((score, trimmed.to_string()));
            }
        } else if name_id == 2 && subfamily.as_ref().is_none_or(|(p, _)| priority < *p) {
            subfamily = Some((priority, trimmed.to_string()));
        }
    }

    let (_, name) = family?;
    let rank = subfamily.map(|(_, sub)| subfamily_rank(&sub)).unwrap_or(1);
    Some((name, rank))
}

fn decode_name_record(platform_id: u16, encoding_id: u16, raw: &[u8]) -> Option<String> {
    if platform_id == 3 || platform_id == 0 {
        if raw.len() & 1 != 0 {
            return None;
        }
        let units: Vec<u16> = raw
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_be_bytes(*c))
            .collect();
        String::from_utf16(&units).ok()
    } else if platform_id == 1 && encoding_id == 0 {
        Some(raw.iter().map(|&b| b as char).collect())
    } else {
        None
    }
}

fn subfamily_rank(subfamily: &str) -> u8 {
    let lower = subfamily.to_ascii_lowercase();
    if lower == "regular" || lower == "normal" || lower == "book" || lower == "roman" {
        0
    } else if lower == "medium" || lower == "semilight" {
        1
    } else if lower.contains("bold") && lower.contains("italic") {
        5
    } else if lower.contains("italic") || lower.contains("oblique") {
        4
    } else if lower.contains("bold") || lower.contains("black") {
        3
    } else {
        2
    }
}

fn font_cache() -> &'static Mutex<HashMap<PathBuf, Arc<egui::FontData>>> {
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, Arc<egui::FontData>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn invalidate_cached_path(path: &Path) {
    if let Ok(mut cache) = font_cache().lock() {
        cache.remove(path);
    }
}

const CJK_HANGUL: u8 = 1 << 0;
const CJK_KANA: u8 = 1 << 1;
const CJK_HAN: u8 = 1 << 2;

#[must_use]
pub fn detect_cjk_scripts(text: &str) -> u8 {
    let mut mask = 0u8;
    for ch in text.chars() {
        let code = ch as u32;
        if code < 0x2E80 {
            continue;
        }
        if (0xAC00..=0xD7AF).contains(&code) || (0x1100..=0x11FF).contains(&code) {
            mask |= CJK_HANGUL;
        } else if (0x3040..=0x30FF).contains(&code) || (0x31F0..=0x31FF).contains(&code) {
            mask |= CJK_KANA;
        } else if (0x4E00..=0x9FFF).contains(&code)
            || (0x3400..=0x4DBF).contains(&code)
            || (0x3000..=0x303F).contains(&code)
            || (0xFF00..=0xFFEF).contains(&code)
        {
            mask |= CJK_HAN;
        }
        if mask == (CJK_HANGUL | CJK_KANA | CJK_HAN) {
            break;
        }
    }
    mask
}

pub fn note_cjk_scripts(ctx: &egui::Context, scripts: u8) {
    if scripts == 0 {
        return;
    }
    let req_id = egui::Id::new("requested-cjk-scripts");
    ctx.data_mut(|data| {
        let current = data.get_temp::<u8>(req_id).unwrap_or(0);
        if (current | scripts) != current {
            data.insert_temp(req_id, current | scripts);
        }
    });
}

fn load_cached_font(path: &Path) -> Option<Arc<egui::FontData>> {
    if let Ok(cache) = font_cache().lock() {
        if let Some(existing) = cache.get(path) {
            return Some(Arc::clone(existing));
        }
    }
    let bytes = std::fs::read(path).ok()?;
    validate_font_bytes(&bytes).ok()?;
    let data = Arc::new(egui::FontData::from_owned(bytes));
    if let Ok(mut cache) = font_cache().lock() {
        if cache.len() >= 2 {
            cache.clear();
        }
        cache.insert(path.to_path_buf(), Arc::clone(&data));
    }
    Some(data)
}

fn mmap_fallback_font(path: &Path) -> Option<Arc<egui::FontData>> {
    if let Ok(file) = std::fs::File::open(path) {
        if let Ok(mmap) = unsafe { memmap2::Mmap::map(&file) } {
            let bytes: &'static [u8] = Box::leak(Box::new(mmap));
            return Some(Arc::new(egui::FontData::from_static(bytes)));
        }
    }
    std::fs::read(path)
        .ok()
        .map(|bytes| Arc::new(egui::FontData::from_owned(bytes)))
}

fn base_fallback_fonts() -> &'static [(String, Arc<egui::FontData>)] {
    static BASE: OnceLock<Vec<(String, Arc<egui::FontData>)>> = OnceLock::new();
    BASE.get_or_init(|| {
        #[cfg(target_os = "windows")]
        {
            let mut loaded = Vec::new();
            let path = Path::new(r"C:\Windows\Fonts\segoeui.ttf");
            if path.exists() {
                if let Some(font) = mmap_fallback_font(path) {
                    loaded.push(("system_fallback_base".to_string(), font));
                }
            }
            loaded
        }
        #[cfg(not(target_os = "windows"))]
        {
            Vec::new()
        }
    })
}

fn cjk_fallback_fonts(scripts: u8) -> Vec<(String, Arc<egui::FontData>)> {
    if scripts == 0 {
        return Vec::new();
    }
    type CjkFontMap = HashMap<&'static str, Option<Arc<egui::FontData>>>;
    static CJK_CACHE: OnceLock<Mutex<CjkFontMap>> = OnceLock::new();
    let cache = CJK_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let load_script =
        |key: &'static str, path_str: &str| -> Option<(String, Arc<egui::FontData>)> {
            let mut guard = cache
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let entry = guard.entry(key).or_insert_with(|| {
                let path = Path::new(path_str);
                if path.exists() {
                    mmap_fallback_font(path)
                } else {
                    None
                }
            });
            entry
                .as_ref()
                .map(|font| (format!("system_cjk_{key}"), Arc::clone(font)))
        };

    let mut out = Vec::new();
    #[cfg(target_os = "windows")]
    {
        if scripts & CJK_HANGUL != 0 {
            if let Some(pair) = load_script("kr", r"C:\Windows\Fonts\malgun.ttf") {
                out.push(pair);
            }
        }
        if scripts & CJK_KANA != 0 {
            if let Some(pair) = load_script("jp", r"C:\Windows\Fonts\msgothic.ttc") {
                out.push(pair);
            }
        }
        if scripts & CJK_HAN != 0 {
            if let Some(pair) = load_script("sc", r"C:\Windows\Fonts\msyh.ttc") {
                out.push(pair);
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        if scripts & CJK_HAN != 0 {
            if let Some(pair) = load_script("sc", "/System/Library/Fonts/PingFang.ttc") {
                out.push(pair);
            }
        }
        if scripts & CJK_KANA != 0 {
            if let Some(pair) = load_script("jp", "/System/Library/Fonts/Hiragino Sans GB.ttc") {
                out.push(pair);
            }
        }
        if scripts & CJK_HANGUL != 0 {
            if let Some(pair) = load_script("kr", "/System/Library/Fonts/AppleSDGothicNeo.ttc") {
                out.push(pair);
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        let _ = &load_script;
        let mut guard = cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let entry = guard.entry("linux_cjk").or_insert_with(|| {
            for family in [
                "Noto Sans CJK KR",
                "Noto Sans CJK JP",
                "Noto Sans CJK SC",
                "Noto Sans",
            ] {
                let Ok(output) = std::process::Command::new("fc-match")
                    .args(["-f", "%{file}", family])
                    .output()
                else {
                    continue;
                };
                if !output.status.success() {
                    continue;
                }
                let raw = String::from_utf8_lossy(&output.stdout);
                let trimmed = raw.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let path = Path::new(trimmed);
                if path.exists() {
                    if let Some(font) = mmap_fallback_font(path) {
                        return Some(font);
                    }
                }
            }
            None
        });
        if let Some(font) = entry.as_ref() {
            out.push(("system_cjk_linux".to_string(), Arc::clone(font)));
        }
    }

    out
}

fn resolve_preset_path(choice: &FontChoice) -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let candidates: &[&str] = match choice {
        FontChoice::SystemSans => &[
            r"C:\Windows\Fonts\segoeui.ttf",
            r"C:\Windows\Fonts\arial.ttf",
        ],
        FontChoice::Geometric => &[
            r"C:\Windows\Fonts\bahnschrift.ttf",
            r"C:\Windows\Fonts\calibri.ttf",
            r"C:\Windows\Fonts\candara.ttf",
        ],
        FontChoice::ClassicSerif => &[
            r"C:\Windows\Fonts\georgia.ttf",
            r"C:\Windows\Fonts\cambria.ttc",
            r"C:\Windows\Fonts\times.ttf",
        ],
        FontChoice::Monospace => &[
            r"C:\Windows\Fonts\CascadiaMono.ttf",
            r"C:\Windows\Fonts\consola.ttf",
            r"C:\Windows\Fonts\cour.ttf",
        ],
        _ => &[],
    };

    #[cfg(target_os = "macos")]
    let candidates: &[&str] = match choice {
        FontChoice::SystemSans => &[
            "/System/Library/Fonts/SFNS.ttf",
            "/System/Library/Fonts/Helvetica.ttc",
        ],
        FontChoice::Geometric => &[
            "/System/Library/Fonts/Avenir.ttc",
            "/System/Library/Fonts/Supplemental/Futura.ttc",
        ],
        FontChoice::ClassicSerif => &[
            "/System/Library/Fonts/NewYork.ttf",
            "/System/Library/Fonts/Supplemental/Georgia.ttf",
        ],
        FontChoice::Monospace => &[
            "/System/Library/Fonts/SFNSMono.ttf",
            "/System/Library/Fonts/Menlo.ttc",
        ],
        _ => &[],
    };

    #[cfg(target_os = "linux")]
    let candidates: &[&str] = match choice {
        FontChoice::SystemSans => &["Inter", "Noto Sans", "DejaVu Sans", "sans-serif"],
        FontChoice::Geometric => &["Ubuntu", "Cantarell", "Poppins", "sans-serif"],
        FontChoice::ClassicSerif => &["Noto Serif", "Liberation Serif", "DejaVu Serif", "serif"],
        FontChoice::Monospace => &[
            "JetBrains Mono",
            "Fira Code",
            "DejaVu Sans Mono",
            "monospace",
        ],
        _ => &[],
    };

    #[cfg(any(target_os = "windows", target_os = "macos"))]
    {
        for raw in candidates {
            let path = PathBuf::from(raw);
            if path.is_file() {
                return Some(path);
            }
        }
        None
    }

    #[cfg(target_os = "linux")]
    {
        for family in candidates {
            if let Ok(output) = std::process::Command::new("fc-match")
                .args(["-f", "%{file}", family])
                .output()
            {
                if output.status.success() {
                    let raw = String::from_utf8_lossy(&output.stdout);
                    let path = PathBuf::from(raw.trim());
                    if path.is_file() {
                        return Some(path);
                    }
                }
            }
        }
        None
    }
}

fn resolve_primary_font(choice: &FontChoice, fonts_dir: &Path) -> Option<Arc<egui::FontData>> {
    match choice {
        FontChoice::Default => None,
        FontChoice::SystemSans
        | FontChoice::Geometric
        | FontChoice::ClassicSerif
        | FontChoice::Monospace => {
            let path = resolve_preset_path(choice)?;
            load_cached_font(&path)
        }
        FontChoice::SystemFamily(family) => {
            let target = family.trim().to_ascii_lowercase();
            let entry = list_system_fonts()
                .iter()
                .find(|entry| entry.name.to_ascii_lowercase() == target)?;
            load_cached_font(&entry.path)
        }
        FontChoice::CustomFile(file) => {
            crate::utils::fs::safe_file_name(file).ok()?;
            let path = fonts_dir.join(file);
            load_cached_font(&path)
        }
    }
}

pub fn apply_fonts(ctx: &egui::Context, choice: &FontChoice, fonts_dir: &Path) {
    let key_id = egui::Id::new("applied-font-choice");
    let cjk_req_id = egui::Id::new("requested-cjk-scripts");
    let cjk_applied_id = egui::Id::new("applied-cjk-scripts");
    let requested_cjk = ctx.data(|data| data.get_temp::<u8>(cjk_req_id).unwrap_or(0));
    let already_applied = ctx.data(|data| {
        data.get_temp::<FontChoice>(key_id)
            .is_some_and(|existing| &existing == choice)
            && data.get_temp::<u8>(cjk_applied_id).unwrap_or(0) == requested_cjk
    });
    if already_applied {
        return;
    }

    let mut fonts = egui::FontDefinitions::default();
    if let Some(primary) = resolve_primary_font(choice, fonts_dir) {
        let primary_key = "monoryx_primary".to_string();
        fonts.font_data.insert(primary_key.clone(), primary);
        if let Some(proportional) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            proportional.insert(0, primary_key.clone());
        }
        if matches!(choice, FontChoice::Monospace) {
            if let Some(mono) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
                mono.insert(0, primary_key);
            }
        }
    }

    for (name, data) in base_fallback_fonts() {
        fonts.font_data.insert(name.clone(), Arc::clone(data));
        if let Some(proportional) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            proportional.push(name.clone());
        }
        if let Some(mono) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            mono.push(name.clone());
        }
    }

    for (name, data) in cjk_fallback_fonts(requested_cjk) {
        fonts.font_data.insert(name.clone(), data);
        if let Some(proportional) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            proportional.push(name.clone());
        }
        if let Some(mono) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            mono.push(name.clone());
        }
    }

    ctx.set_fonts(fonts);
    ctx.data_mut(|data| {
        data.insert_temp(key_id, choice.clone());
        data.insert_temp(cjk_applied_id, requested_cjk);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_font_magic_and_limits() {
        assert!(validate_font_bytes(&[]).is_err());
        assert!(validate_font_bytes(b"not a font file at all").is_err());
        let mut ttf = vec![0x00, 0x01, 0x00, 0x00];
        ttf.extend_from_slice(&[0u8; 32]);
        assert!(validate_font_bytes(&ttf).is_ok());

        let mut otf = b"OTTO".to_vec();
        otf.extend_from_slice(&[0u8; 32]);
        assert!(validate_font_bytes(&otf).is_ok());
    }

    #[test]
    fn import_list_and_delete_custom_font_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("SampleSans.ttf");
        let fonts_dir = dir.path().join("fonts");
        let mut bytes = vec![0x00, 0x01, 0x00, 0x00];
        bytes.extend_from_slice(&[0u8; 64]);
        std::fs::write(&src, &bytes).unwrap();

        let imported = import_custom_font(&src, &fonts_dir).unwrap();
        assert_eq!(imported, "SampleSans.ttf");
        assert_eq!(list_custom_fonts(&fonts_dir), vec!["SampleSans.ttf"]);

        delete_custom_font(&imported, &fonts_dir).unwrap();
        assert!(list_custom_fonts(&fonts_dir).is_empty());
    }

    #[test]
    fn clamp_font_scale_handles_extremes_and_nan() {
        assert_eq!(clamp_font_scale(0.2), MIN_FONT_SCALE);
        assert_eq!(clamp_font_scale(3.0), MAX_FONT_SCALE);
        assert_eq!(clamp_font_scale(f32::NAN), 1.0);
        assert!((clamp_font_scale(1.1) - 1.1).abs() < 0.001);
    }

    #[test]
    fn detect_cjk_scripts_identifies_each_script_and_skips_latin() {
        assert_eq!(detect_cjk_scripts("MONORYX Fabric 1.21.1"), 0);
        assert_ne!(detect_cjk_scripts("안녕하세요") & CJK_HANGUL, 0);
        assert_ne!(detect_cjk_scripts("マインクラフト") & CJK_KANA, 0);
        assert_ne!(detect_cjk_scripts("我的世界") & CJK_HAN, 0);
    }

    #[test]
    fn apply_fonts_switches_between_choices_without_panicking() {
        let ctx = egui::Context::default();
        let dir = tempfile::tempdir().unwrap();
        for choice in FontChoice::presets() {
            apply_fonts(&ctx, &choice, dir.path());
        }
        apply_fonts(&ctx, &FontChoice::Default, dir.path());
    }
}
