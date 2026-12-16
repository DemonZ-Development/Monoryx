use crate::error::{MonoryxError, Result};
use crate::instance::config::InstanceConfig;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceExportManifest {
    pub format_version: u32,
    pub instance: InstanceConfig,
    pub mods: Vec<ContentRef>,
    pub resourcepacks: Vec<ContentRef>,
    pub shaderpacks: Vec<ContentRef>,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentRef {
    pub file_name: String,
    pub sha512: Option<String>,
    pub sha1: Option<String>,
    pub size: u64,
    pub modrinth_project: Option<String>,
    pub modrinth_version: Option<String>,
}

struct ImportGuard<'a> {
    manager: &'a crate::instance::manager::InstanceManager,
    id: String,
    committed: bool,
}

impl Drop for ImportGuard<'_> {
    fn drop(&mut self) {
        if !self.committed {
            let _ = self.manager.delete(&self.id, true);
        }
    }
}

pub fn export_instance(
    instance_dir: &Path,
    cfg: &InstanceConfig,
    out_zip: &Path,
    include_mods: bool,
    modrinth_meta: &std::collections::HashMap<String, (Option<String>, Option<String>)>,
) -> Result<()> {
    let game = instance_dir.join("game");
    let mut manifest = InstanceExportManifest {
        format_version: 1,
        instance: cfg.clone(),
        mods: Vec::new(),
        resourcepacks: Vec::new(),
        shaderpacks: Vec::new(),
        notes: "MONORYX instance export. Install Minecraft files via launcher metadata on import."
            .to_string(),
    };
    for (subdir, slot) in [
        ("mods", &mut manifest.mods),
        ("resourcepacks", &mut manifest.resourcepacks),
        ("shaderpacks", &mut manifest.shaderpacks),
    ] {
        let dir = game.join(subdir);
        if !dir.exists() {
            continue;
        }
        for entry in std::fs::read_dir(&dir)? {
            let entry = entry?;
            if !entry.file_type()?.is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.ends_with(".jar") && !name.ends_with(".zip") {
                continue;
            }
            let p = entry.path();
            let size = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
            let sha512 = crate::utils::hash::sha512_file(&p).ok();
            let sha1 = crate::utils::hash::sha1_file(&p).ok();
            let (proj, ver) = modrinth_meta.get(&name).cloned().unwrap_or((None, None));
            slot.push(ContentRef {
                file_name: name,
                sha512,
                sha1,
                size,
                modrinth_project: proj,
                modrinth_version: ver,
            });
        }
    }

    let file = std::fs::File::create(out_zip)?;
    let mut zip = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("monoryx-instance.json", opts)
        .map_err(|e| MonoryxError::Archive(e.to_string()))?;
    let manifest_json = serde_json::to_string_pretty(&manifest)?;
    use std::io::Write as _;
    zip.write_all(manifest_json.as_bytes())
        .map_err(MonoryxError::Io)?;
    if include_mods {
        for subdir in ["mods", "resourcepacks", "shaderpacks"] {
            let dir = game.join(subdir);
            if !dir.exists() {
                continue;
            }
            for entry in std::fs::read_dir(&dir)? {
                let entry = entry?;
                if !entry.file_type()?.is_file() {
                    continue;
                }
                let name = entry.file_name().to_string_lossy().to_string();
                let arc = format!("files/{subdir}/{name}");
                zip.start_file(arc, opts)
                    .map_err(|e| MonoryxError::Archive(e.to_string()))?;
                let bytes = std::fs::read(entry.path())?;
                zip.write_all(&bytes).map_err(MonoryxError::Io)?;
            }
        }
    }

    zip.finish()
        .map_err(|e| MonoryxError::Archive(e.to_string()))?;
    Ok(())
}

pub fn export_mod_list_markdown(
    cfg: &InstanceConfig,
    entries: &[crate::content::InstalledEntry],
) -> String {
    let mut out = String::new();
    out.push_str(&format!("# {} — Mod List\n\n", cfg.name));
    out.push_str(&format!(
        "- **Minecraft:** {}\n- **Loader:** {}\n- **Installed Mods:** {}\n\n",
        cfg.minecraft_version,
        cfg.loader.display_name(),
        entries
            .iter()
            .filter(|e| e.kind == crate::content::ContentKind::Mod)
            .count()
    ));
    out.push_str("| Mod | Version | Filename | Links |\n");
    out.push_str("| :--- | :--- | :--- | :--- |\n");
    for entry in entries {
        if entry.kind != crate::content::ContentKind::Mod {
            continue;
        }
        let name = entry.project_title.as_deref().unwrap_or(&entry.file_name);
        let ver = entry.version_number.as_deref().unwrap_or("-");
        let link = if let Some(slug) = &entry.project_slug {
            format!("[Modrinth](https://modrinth.com/mod/{slug})")
        } else {
            "-".to_string()
        };
        out.push_str(&format!(
            "| **{name}** | {ver} | `{}` | {link} |\n",
            entry.file_name
        ));
    }
    out
}

pub fn export_mod_list_text(
    cfg: &InstanceConfig,
    entries: &[crate::content::InstalledEntry],
) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "{} (Minecraft {} - {})\n",
        cfg.name,
        cfg.minecraft_version,
        cfg.loader.display_name()
    ));
    out.push_str(&format!(
        "Total mods: {}\n\n",
        entries
            .iter()
            .filter(|e| e.kind == crate::content::ContentKind::Mod)
            .count()
    ));
    for entry in entries {
        if entry.kind != crate::content::ContentKind::Mod {
            continue;
        }
        let name = entry.project_title.as_deref().unwrap_or(&entry.file_name);
        if let Some(ver) = &entry.version_number {
            out.push_str(&format!("• {} ({})\n", name, ver));
        } else {
            out.push_str(&format!("• {}\n", name));
        }
    }
    out
}

pub fn export_quick_zip(
    instance_dir: &Path,
    cfg: &InstanceConfig,
    entries: &[crate::content::InstalledEntry],
) -> Result<std::path::PathBuf> {
    let exports_dir = crate::storage::paths::data_root().join("exports");
    crate::utils::fs::ensure_dir(&exports_dir)?;
    let safe_name = cfg
        .name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect::<String>();
    let out_file = exports_dir.join(format!("{safe_name}-v{}.zip", cfg.minecraft_version));
    let meta: std::collections::HashMap<String, (Option<String>, Option<String>)> = entries
        .iter()
        .map(|e| {
            (
                e.file_name.clone(),
                (e.project_id.clone(), e.version_id.clone()),
            )
        })
        .collect();
    export_instance(instance_dir, cfg, &out_file, true, &meta)?;
    Ok(out_file)
}

pub fn export_mrpack(
    instance_dir: &Path,
    cfg: &InstanceConfig,
    entries: &[crate::content::InstalledEntry],
    out_mrpack: &Path,
) -> Result<()> {
    use std::io::Write as _;
    let game = instance_dir.join("game");
    let entry_map: std::collections::HashMap<(&str, &str), &crate::content::InstalledEntry> =
        entries
            .iter()
            .map(|e| ((e.kind.subdir(), e.file_name.as_str()), e))
            .collect();

    let mut dependencies = serde_json::Map::new();
    dependencies.insert(
        "minecraft".to_string(),
        serde_json::Value::String(cfg.minecraft_version.clone()),
    );
    if !cfg.loader_version.trim().is_empty() {
        let loader_key = match cfg.loader {
            crate::instance::config::LoaderKind::Fabric => Some("fabric-loader"),
            crate::instance::config::LoaderKind::Quilt => Some("quilt-loader"),
            crate::instance::config::LoaderKind::Forge => Some("forge"),
            crate::instance::config::LoaderKind::Neoforge => Some("neoforge"),
            crate::instance::config::LoaderKind::Vanilla
            | crate::instance::config::LoaderKind::Custom => None,
        };
        if let Some(key) = loader_key {
            dependencies.insert(
                key.to_string(),
                serde_json::Value::String(cfg.loader_version.clone()),
            );
        }
    }

    let mut index_files = Vec::new();
    let mut overrides: Vec<(String, std::path::PathBuf)> = Vec::new();

    for subdir in ["mods", "resourcepacks", "shaderpacks"] {
        let dir = game.join(subdir);
        if !dir.is_dir() {
            continue;
        }
        for item in std::fs::read_dir(&dir)? {
            let item = item?;
            if !item.file_type()?.is_file() {
                continue;
            }
            let name = item.file_name().to_string_lossy().to_string();
            if !name.ends_with(".jar") && !name.ends_with(".zip") {
                continue;
            }
            let path = item.path();
            let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
            let meta = entry_map.get(&(subdir, name.as_str())).copied();
            let modrinth_url = meta.and_then(|entry| {
                let proj = entry.project_id.as_deref()?;
                let ver = entry.version_id.as_deref()?;
                if proj.is_empty() || ver.is_empty() {
                    return None;
                }
                let encoded = url::form_urlencoded::byte_serialize(name.as_bytes())
                    .collect::<String>()
                    .replace('+', "%20");
                Some(format!(
                    "https://cdn.modrinth.com/data/{proj}/versions/{ver}/{encoded}"
                ))
            });
            if let Some(download_url) = modrinth_url {
                let sha1 = meta
                    .and_then(|e| e.file_hash_sha1.clone())
                    .or_else(|| crate::utils::hash::sha1_file(&path).ok())
                    .unwrap_or_default();
                let sha512 = meta
                    .and_then(|e| e.file_hash_sha512.clone())
                    .or_else(|| crate::utils::hash::sha512_file(&path).ok())
                    .unwrap_or_default();
                if !sha1.is_empty() && !sha512.is_empty() {
                    index_files.push(serde_json::json!({
                        "path": format!("{subdir}/{name}"),
                        "hashes": { "sha1": sha1, "sha512": sha512 },
                        "env": { "client": "required", "server": "optional" },
                        "downloads": [download_url],
                        "fileSize": size
                    }));
                    continue;
                }
            }
            overrides.push((format!("overrides/{subdir}/{name}"), path));
        }
    }

    let config_dir = game.join("config");
    if config_dir.is_dir() {
        collect_mrpack_overrides(
            &config_dir,
            &config_dir,
            "overrides/config",
            &mut overrides,
            0,
        );
    }

    let index = serde_json::json!({
        "formatVersion": 1,
        "game": "minecraft",
        "versionId": "1.0.0",
        "name": cfg.name,
        "summary": format!("Exported from MONORYX v{}", env!("CARGO_PKG_VERSION")),
        "files": index_files,
        "dependencies": dependencies
    });

    let file = std::fs::File::create(out_mrpack)?;
    let mut zip = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("modrinth.index.json", opts)
        .map_err(|e| MonoryxError::Archive(e.to_string()))?;
    zip.write_all(serde_json::to_string_pretty(&index)?.as_bytes())
        .map_err(MonoryxError::Io)?;

    for (arc_path, disk_path) in overrides {
        if let Ok(bytes) = std::fs::read(&disk_path) {
            zip.start_file(arc_path, opts)
                .map_err(|e| MonoryxError::Archive(e.to_string()))?;
            zip.write_all(&bytes).map_err(MonoryxError::Io)?;
        }
    }

    zip.finish()
        .map_err(|e| MonoryxError::Archive(e.to_string()))?;
    Ok(())
}

fn collect_mrpack_overrides(
    root: &Path,
    dir: &Path,
    prefix: &str,
    out: &mut Vec<(String, std::path::PathBuf)>,
    depth: usize,
) {
    if depth > 4 || out.len() >= 400 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if out.len() >= 400 {
            break;
        }
        let path = entry.path();
        if path.is_dir() {
            collect_mrpack_overrides(root, &path, prefix, out, depth + 1);
        } else if path.is_file()
            && std::fs::metadata(&path).is_ok_and(|m| m.len() <= 4 * 1024 * 1024)
        {
            if let Ok(rel) = path.strip_prefix(root) {
                let rel_str = rel.to_string_lossy().replace('\\', "/");
                out.push((format!("{prefix}/{rel_str}"), path));
            }
        }
    }
}

pub fn read_export_manifest(zip_path: &Path) -> Result<InstanceExportManifest> {
    let f = std::fs::File::open(zip_path)?;
    let mut zip = zip::ZipArchive::new(f).map_err(|e| MonoryxError::Archive(e.to_string()))?;
    let mut entry = zip
        .by_name("monoryx-instance.json")
        .map_err(|e| MonoryxError::Archive(e.to_string()))?;
    let mut s = String::new();
    use std::io::Read as _;
    if entry.size() > 4_000_000 {
        return Err(MonoryxError::Archive(
            "export manifest is too large".to_string(),
        ));
    }
    entry.read_to_string(&mut s).map_err(MonoryxError::Io)?;
    Ok(serde_json::from_str(&s)?)
}

const BLOCKED_JVM_PREFIXES: &[&str] = &[
    "-javaagent",
    "-agentlib",
    "-agentpath",
    "-xbootclasspath",
    "-xx:onoutofmemoryerror",
    "-xx:onerror",
    "-xx:onrangecheckexception",
    "-dlog4j.configurationfile",
    "-dlog4j2.configurationfile",
    "-djava.util.logging.config.file",
    "-dlogback.configurationfile",
    "--patch-module",
    "--upgrade-module-path",
    "--add-opens",
    "--add-exports",
    "--add-reads",
];

const BLOCKED_GAME_ARGS: &[&str] = &[
    "--accesstoken",
    "--xboxaccesstoken",
    "--uuid",
    "--username",
    "--sessionid",
    "--xuid",
    "--clientid",
    "--usertype",
    "--server",
    "--quickplaypath",
    "--quickplaysingleplayer",
    "--quickplaymultiplayer",
    "--quickplayrealms",
    "--demo",
];

fn is_blocked_jvm_arg(arg: &str) -> bool {
    let lower = arg.trim().to_ascii_lowercase();
    if lower.starts_with('@') {
        return true;
    }
    BLOCKED_JVM_PREFIXES
        .iter()
        .any(|prefix| lower.starts_with(prefix))
}

fn is_blocked_game_arg(arg: &str) -> bool {
    let lower = arg.trim().to_ascii_lowercase();
    let name = lower.split('=').next().unwrap_or(&lower);
    BLOCKED_GAME_ARGS
        .iter()
        .any(|blocked| name == *blocked || lower.starts_with(&format!("{blocked} ")))
}

fn sanitize_imported_args(jvm_args: &str, game_args: &str) -> (String, String, Vec<String>) {
    let mut stripped = Vec::new();
    let mut jvm_kept = Vec::new();
    for arg in crate::minecraft::arguments::split_user_args(jvm_args) {
        if is_blocked_jvm_arg(&arg) {
            stripped.push(arg);
        } else {
            jvm_kept.push(arg);
        }
    }
    let mut game_kept = Vec::new();
    let mut consume_next = false;
    for arg in crate::minecraft::arguments::split_user_args(game_args) {
        if consume_next {
            consume_next = false;
            stripped.push(arg);
        } else if is_blocked_game_arg(&arg) {
            stripped.push(arg.clone());
            consume_next = !arg.to_ascii_lowercase().contains('=');
        } else {
            game_kept.push(arg);
        }
    }
    (jvm_kept.join(" "), game_kept.join(" "), stripped)
}

pub struct ImportReport {
    pub config: InstanceConfig,
    pub stripped_args: Vec<String>,
}

pub fn import_instance_export(
    manager: &crate::instance::manager::InstanceManager,
    zip_path: &Path,
) -> Result<ImportReport> {
    use std::io::Read as _;
    let manifest = read_export_manifest(zip_path)?;
    if manifest.format_version != 1 {
        return Err(MonoryxError::Archive(
            "unsupported MONORYX export version".to_string(),
        ));
    }
    let count = manifest.mods.len() + manifest.resourcepacks.len() + manifest.shaderpacks.len();
    if count > 1000 {
        return Err(MonoryxError::Archive(
            "export contains too many files".to_string(),
        ));
    }
    let mut total = 0u64;
    for reference in manifest
        .mods
        .iter()
        .chain(&manifest.resourcepacks)
        .chain(&manifest.shaderpacks)
    {
        crate::utils::fs::safe_file_name(&reference.file_name)?;
        total = total.saturating_add(reference.size);
    }
    if total > 2_000_000_000 {
        return Err(MonoryxError::Archive(
            "export exceeds the 2 GB import limit".to_string(),
        ));
    }
    let mut cfg = manager.create(
        format!("{} Import", manifest.instance.name),
        manifest.instance.minecraft_version.clone(),
        manifest.instance.loader,
        manifest.instance.loader_version.clone(),
    )?;
    let mut guard = ImportGuard {
        manager,
        id: cfg.id.clone(),
        committed: false,
    };
    cfg.memory_min_mb = manifest.instance.memory_min_mb;
    cfg.memory_max_mb = manifest.instance.memory_max_mb;
    let (jvm_args, game_args, stripped_args) =
        sanitize_imported_args(&manifest.instance.jvm_args, &manifest.instance.game_args);
    cfg.jvm_args = jvm_args;
    cfg.game_args = game_args;
    cfg.width = manifest.instance.width;
    cfg.height = manifest.instance.height;
    cfg.fullscreen = manifest.instance.fullscreen;
    cfg.resolved_version_id.clear();
    manager.save(&cfg)?;
    let file = std::fs::File::open(zip_path)?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| MonoryxError::Archive(e.to_string()))?;
    for (dir, references) in [
        ("mods", &manifest.mods),
        ("resourcepacks", &manifest.resourcepacks),
        ("shaderpacks", &manifest.shaderpacks),
    ] {
        let kind = match dir {
            "mods" => crate::content::ContentKind::Mod,
            "resourcepacks" => crate::content::ContentKind::Resourcepack,
            _ => crate::content::ContentKind::Shader,
        };
        for reference in references {
            let archive_name = format!("files/{dir}/{}", reference.file_name);
            let Ok(mut entry) = archive.by_name(&archive_name) else {
                continue;
            };
            if entry.size() != reference.size || entry.size() > 500_000_000 {
                return Err(MonoryxError::Archive(format!(
                    "invalid size for {}",
                    reference.file_name
                )));
            }
            let destination = manager
                .game_dir(&cfg.id)
                .join(dir)
                .join(&reference.file_name);
            let mut output = std::fs::File::create(&destination)?;
            let copied = std::io::copy(&mut entry.by_ref().take(reference.size + 1), &mut output)?;
            if copied != reference.size {
                return Err(MonoryxError::Archive(format!(
                    "incomplete {}",
                    reference.file_name
                )));
            }
            drop(output);
            if let Some(expected) = &reference.sha512 {
                if !crate::utils::hash::sha512_file(&destination)?.eq_ignore_ascii_case(expected) {
                    return Err(MonoryxError::Archive(format!(
                        "hash mismatch for {}",
                        reference.file_name
                    )));
                }
            } else if let Some(expected) = &reference.sha1 {
                if !crate::utils::hash::sha1_file(&destination)?.eq_ignore_ascii_case(expected) {
                    return Err(MonoryxError::Archive(format!(
                        "hash mismatch for {}",
                        reference.file_name
                    )));
                }
            }
            crate::content::ContentStore::for_instance(&manager.instance_dir(&cfg.id)).upsert(
                crate::content::InstalledEntry {
                    file_name: reference.file_name.clone(),
                    kind,
                    project_id: reference.modrinth_project.clone(),
                    project_slug: None,
                    project_title: None,
                    version_id: reference.modrinth_version.clone(),
                    version_number: None,
                    file_hash_sha512: reference.sha512.clone(),
                    file_hash_sha1: reference.sha1.clone(),
                    size: reference.size,
                    enabled: true,
                    installed_at: chrono::Utc::now().to_rfc3339(),
                    loader: cfg.loader.as_str().to_string(),
                    game_version: cfg.minecraft_version.clone(),
                },
            )?;
        }
    }
    guard.committed = true;
    Ok(ImportReport {
        config: cfg,
        stripped_args,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instance::config::LoaderKind;
    use crate::instance::manager::InstanceManager;
    use crate::storage::paths::MonoryxPaths;

    #[test]
    fn export_import_roundtrip_restores_local_mod() {
        let temp = tempfile::tempdir().unwrap();
        let paths = MonoryxPaths::new(temp.path().join("data"));
        paths.ensure_all().unwrap();
        let manager = InstanceManager::new(paths);
        let original = manager
            .create(
                "Test".into(),
                "1.21.1".into(),
                LoaderKind::Fabric,
                "0.19.5".into(),
            )
            .unwrap();
        std::fs::write(
            manager.mods_dir(&original.id).join("hello.jar"),
            b"mod bytes",
        )
        .unwrap();
        let export = temp.path().join("instance.zip");
        export_instance(
            &manager.instance_dir(&original.id),
            &original,
            &export,
            true,
            &Default::default(),
        )
        .unwrap();
        let imported = import_instance_export(&manager, &export).unwrap().config;
        assert_ne!(imported.id, original.id);
        assert_eq!(imported.loader_version, "0.19.5");
        assert_eq!(
            std::fs::read(manager.mods_dir(&imported.id).join("hello.jar")).unwrap(),
            b"mod bytes"
        );
    }

    #[test]
    fn export_mod_list_markdown_and_text_formatting() {
        let cfg = InstanceConfig {
            id: "inst-1".into(),
            name: "Survival World".into(),
            icon: "default".into(),
            minecraft_version: "1.20.1".into(),
            loader: LoaderKind::Fabric,
            loader_version: "0.15.11".into(),
            resolved_version_id: "1.20.1-fabric".into(),
            memory_min_mb: 512,
            memory_max_mb: 4096,
            java_mode: crate::instance::config::JavaMode::Automatic,
            java_path: String::new(),
            jvm_args: String::new(),
            game_args: String::new(),
            width: None,
            height: None,
            fullscreen: false,
            created_at: String::new(),
            last_played_at: None,
            total_plays: 0,
            play_time_secs: 0,
            boost_mode: None,
            appcds_pending: false,
            pinned: false,
            custom_software_label: String::new(),
            custom_version_json: String::new(),
            custom_extra_jars: Vec::new(),
            server_playtime_secs: std::collections::BTreeMap::new(),
            recent_sessions: Vec::new(),
            upgrade_history: Vec::new(),
            sandbox: false,
            sandbox_isolate_network: false,
            banner_style: String::new(),
        };
        let entries = vec![
            crate::content::InstalledEntry {
                file_name: "sodium-mc1.20.1-0.5.8.jar".into(),
                kind: crate::content::ContentKind::Mod,
                project_id: None,
                project_slug: Some("sodium".into()),
                project_title: Some("Sodium".into()),
                version_id: None,
                version_number: Some("0.5.8".into()),
                file_hash_sha512: None,
                file_hash_sha1: None,
                size: 1024,
                enabled: true,
                installed_at: String::new(),
                loader: "fabric".into(),
                game_version: "1.20.1".into(),
            },
            crate::content::InstalledEntry {
                file_name: "iris-mc1.20.1-1.7.0.jar".into(),
                kind: crate::content::ContentKind::Mod,
                project_id: None,
                project_slug: Some("iris".into()),
                project_title: Some("Iris Shaders".into()),
                version_id: None,
                version_number: Some("1.7.0".into()),
                file_hash_sha512: None,
                file_hash_sha1: None,
                size: 2048,
                enabled: false,
                installed_at: String::new(),
                loader: "fabric".into(),
                game_version: "1.20.1".into(),
            },
        ];

        let md = export_mod_list_markdown(&cfg, &entries);
        assert!(md.contains("# Survival World — Mod List"));
        assert!(md.contains("1.20.1"));
        assert!(md.contains("Sodium"));
        assert!(md.contains("Iris Shaders"));
        assert!(md.contains("0.5.8"));
        assert!(md.contains("1.7.0"));

        let txt = export_mod_list_text(&cfg, &entries);
        assert!(txt.contains("Survival World (Minecraft 1.20.1 - Fabric)"));
        assert!(txt.contains("Total mods: 2"));
        assert!(txt.contains("• Sodium (0.5.8)"));
        assert!(txt.contains("• Iris Shaders (1.7.0)"));
    }

    #[test]
    fn imported_archives_cannot_inject_jvm_or_credential_arguments() {
        let hostile_jvm = "-javaagent:/tmp/evil.jar -XX:OnOutOfMemoryError=rm -rf / \
             -agentlib:payload -Xbootclasspath/a:/tmp/evil.jar -Dlog4j2.configurationFile=http://evil/x.xml \
             -Djava.util.logging.config.file=/tmp/jul.properties -Dlogback.configurationFile=/tmp/lb.xml \
             --add-opens java.base/java.lang=ALL-UNNAMED @/tmp/args -XX:OnError=/tmp/boom \
             -Xmx4G -XX:+UseG1GC -Dfile.encoding=UTF-8 -agentpath:/tmp/evil.so";
        let hostile_game =
            "--accessToken stolen-token-value --uuid 11111111-2222-3333-4444-555555555555 \
             --username Attacker --server evil.example --quickPlaySingleplayer Secret \
             --xboxAccessToken xbl-secret-value --xuid 1234567890 --clientId msapp-id --userType mojang \
             --width 1280 --height 720";
        let (jvm, game, stripped) = sanitize_imported_args(hostile_jvm, hostile_game);
        for forbidden in [
            "javaagent",
            "OnOutOfMemoryError",
            "agentlib",
            "agentpath",
            "Xbootclasspath",
            "log4j2.configurationFile",
            "java.util.logging.config.file",
            "logback.configurationFile",
            "add-opens",
            "stolen-token-value",
            "xbl-secret-value",
            "1234567890",
            "msapp-id",
            "11111111-2222-3333-4444-555555555555",
            "Attacker",
            "evil.example",
            "Secret",
            "evil.jar",
            "evil.so",
            "/tmp/args",
            "rm -rf",
        ] {
            assert!(
                !jvm.contains(forbidden) && !game.contains(forbidden),
                "{forbidden} survived import sanitisation"
            );
        }
        assert!(!stripped.is_empty());
        assert!(jvm.contains("-Xmx4G"));
        assert!(jvm.contains("-XX:+UseG1GC"));
        assert!(jvm.contains("-Dfile.encoding=UTF-8"));
        assert!(game.contains("--width 1280"));
        assert!(game.contains("--height 720"));
    }

    #[test]
    fn imported_arguments_are_case_and_spacing_tolerant() {
        let (jvm, game, stripped) = sanitize_imported_args(
            "-JavaAgent:/tmp/evil.jar -javaagent:/tmp/evil2.jar",
            "--AccessToken  stolen --USERNAME=Attacker --width 800",
        );
        assert_eq!(jvm, "");
        assert_eq!(game, "--width 800");
        assert_eq!(stripped.len(), 5);
        assert!(stripped.contains(&"--AccessToken".to_string()));
        assert!(stripped.contains(&"stolen".to_string()));
        assert!(stripped.contains(&"--USERNAME=Attacker".to_string()));
    }

    #[test]
    fn harmless_imported_arguments_are_preserved_verbatim() {
        let (jvm, game, stripped) = sanitize_imported_args(
            "-Xms1G -Xmx4G -XX:+UseG1GC -Djava.library.path=natives -Dsun.java.command=x",
            "--width 1280 --height 720 --fullscreen",
        );
        assert!(jvm.contains("-Xmx4G"));
        assert!(jvm.contains("-XX:+UseG1GC"));
        assert!(jvm.contains("-Djava.library.path=natives"));
        assert!(game.contains("--fullscreen"));
        assert!(stripped.is_empty(), "stripped {stripped:?}");
    }

    #[test]
    fn export_mrpack_writes_modrinth_index_and_overrides() {
        let dir = tempfile::tempdir().unwrap();
        let inst_dir = dir.path().join("inst");
        let mods_dir = inst_dir.join("game").join("mods");
        let cfg_dir = inst_dir.join("game").join("config");
        std::fs::create_dir_all(&mods_dir).unwrap();
        std::fs::create_dir_all(&cfg_dir).unwrap();
        std::fs::write(mods_dir.join("sodium.jar"), b"sodium-bytes").unwrap();
        std::fs::write(mods_dir.join("local.jar"), b"local-bytes").unwrap();
        std::fs::write(cfg_dir.join("sodium.json"), b"{}").unwrap();

        let cfg = InstanceConfig::new(
            "Pack".into(),
            "1.21.1".into(),
            crate::instance::config::LoaderKind::Fabric,
            "0.16.14".into(),
        );
        let entries = vec![crate::content::InstalledEntry {
            file_name: "sodium.jar".into(),
            kind: crate::content::ContentKind::Mod,
            project_id: Some("AANobbMI".into()),
            project_slug: Some("sodium".into()),
            project_title: Some("Sodium".into()),
            version_id: Some("ver123".into()),
            version_number: Some("0.6.0".into()),
            file_hash_sha512: None,
            file_hash_sha1: None,
            size: 12,
            enabled: true,
            installed_at: String::new(),
            loader: "fabric".into(),
            game_version: "1.21.1".into(),
        }];
        let out = dir.path().join("pack.mrpack");
        export_mrpack(&inst_dir, &cfg, &entries, &out).unwrap();

        let file = std::fs::File::open(&out).unwrap();
        let mut zip = zip::ZipArchive::new(file).unwrap();
        let mut idx_str = String::new();
        std::io::Read::read_to_string(
            &mut zip.by_name("modrinth.index.json").unwrap(),
            &mut idx_str,
        )
        .unwrap();
        let idx: serde_json::Value = serde_json::from_str(&idx_str).unwrap();
        assert_eq!(idx["formatVersion"], 1);
        assert_eq!(idx["dependencies"]["minecraft"], "1.21.1");
        assert_eq!(idx["dependencies"]["fabric-loader"], "0.16.14");
        assert_eq!(idx["files"].as_array().unwrap().len(), 1);
        assert!(zip.by_name("overrides/mods/local.jar").is_ok());
        assert!(zip.by_name("overrides/config/sodium.json").is_ok());
    }
}
