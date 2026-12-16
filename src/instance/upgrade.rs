use crate::content::{ContentKind, ContentStore, InstalledEntry};
use crate::error::Result;
use crate::instance::config::{InstanceConfig, LoaderKind, UpgradeRecord};
use crate::instance::manager::InstanceManager;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpgradeAssessment {
    pub from_version: String,
    pub to_version: String,
    pub downgrade: bool,
    pub compatible_mods: Vec<String>,
    pub incompatible_mods: Vec<String>,
    pub unknown_mods: Vec<String>,
    pub loader_supported: Option<bool>,
}

impl UpgradeAssessment {
    #[must_use]
    pub fn is_blocked(&self) -> bool {
        self.loader_supported == Some(false)
    }

    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        if self.downgrade {
            lines.push(
                "Downgrade: newer worlds may not open in an older version. A snapshot is taken first."
                    .to_string(),
            );
        }
        match self.loader_supported {
            Some(true) => lines.push("The loader has a build for the target version.".to_string()),
            Some(false) => {
                lines.push("No loader build is published for the target version yet.".to_string())
            }
            None => {
                lines.push("Loader support for the target version was not checked.".to_string())
            }
        }
        if !self.compatible_mods.is_empty() {
            lines.push(format!(
                "{} installed mod(s) already target this version.",
                self.compatible_mods.len()
            ));
        }
        if !self.incompatible_mods.is_empty() {
            lines.push(format!(
                "{} mod(s) target another version and will be quarantined (not deleted).",
                self.incompatible_mods.len()
            ));
        }
        if !self.unknown_mods.is_empty() {
            lines.push(format!(
                "{} local or unknown mod(s) will be left in place. Check them after upgrading.",
                self.unknown_mods.len()
            ));
        }
        if lines.is_empty() || self.incompatible_mods.is_empty() && self.unknown_mods.is_empty() {
            lines.push("No installed mods need attention.".to_string());
        }
        lines
    }
}

#[must_use]
pub fn core_tuple(version: &str) -> (u64, u64, u64) {
    let core = version.split('-').next().unwrap_or(version);
    let mut parts = core.split('.');
    let major = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

#[must_use]
pub fn is_downgrade(from: &str, to: &str) -> bool {
    core_tuple(to) < core_tuple(from)
}

#[must_use]
pub fn assess(
    cfg: &InstanceConfig,
    entries: &[InstalledEntry],
    target_mc: &str,
    loader_versions: Option<&[String]>,
) -> UpgradeAssessment {
    let mut compatible = Vec::new();
    let mut incompatible = Vec::new();
    let mut unknown = Vec::new();
    for entry in entries.iter().filter(|e| e.kind == ContentKind::Mod) {
        if entry.game_version.trim().is_empty() {
            unknown.push(entry.file_name.clone());
        } else if entry.game_version.trim() == target_mc.trim() {
            compatible.push(entry.file_name.clone());
        } else {
            incompatible.push(entry.file_name.clone());
        }
    }
    let loader_supported = match cfg.loader {
        LoaderKind::Vanilla => Some(true),
        LoaderKind::Custom => None,
        _ => loader_versions.map(|v| !v.is_empty()),
    };
    UpgradeAssessment {
        from_version: cfg.minecraft_version.clone(),
        to_version: target_mc.trim().to_string(),
        downgrade: is_downgrade(&cfg.minecraft_version, target_mc),
        compatible_mods: compatible,
        incompatible_mods: incompatible,
        unknown_mods: unknown,
        loader_supported,
    }
}

#[must_use]
pub fn quarantine_dir(game_dir: &Path, target_mc: &str) -> PathBuf {
    let safe = target_mc
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect::<String>();
    game_dir.join(".monoryx-quarantine").join(safe)
}

pub fn quarantine_mods(
    manager: &InstanceManager,
    cfg: &InstanceConfig,
    file_names: &[String],
    target_mc: &str,
) -> Result<Vec<String>> {
    let mods = manager.mods_dir(&cfg.id);
    let dest_dir = quarantine_dir(&manager.game_dir(&cfg.id), target_mc);
    std::fs::create_dir_all(&dest_dir)?;
    let mut moved = Vec::new();
    for name in file_names {
        crate::utils::fs::safe_file_name(name)?;
        let src = mods.join(name);
        if src.is_file() {
            std::fs::rename(&src, dest_dir.join(name))?;
            moved.push(name.clone());
        }
    }
    if !moved.is_empty() {
        let store = ContentStore::for_instance(&manager.instance_dir(&cfg.id));
        let mut content = store.load();
        for entry in &mut content.entries {
            if moved.contains(&entry.file_name) {
                entry.enabled = false;
            }
        }
        store.save(&content)?;
    }
    Ok(moved)
}

pub fn restore_quarantined(
    manager: &InstanceManager,
    cfg: &InstanceConfig,
    record: &UpgradeRecord,
) -> Result<Vec<String>> {
    let mods = manager.mods_dir(&cfg.id);
    let src_dir = quarantine_dir(&manager.game_dir(&cfg.id), &record.to_version);
    std::fs::create_dir_all(&mods)?;
    let mut restored = Vec::new();
    for name in &record.quarantined_mods {
        crate::utils::fs::safe_file_name(name)?;
        let src = src_dir.join(name);
        if src.is_file() {
            std::fs::rename(&src, mods.join(name))?;
            restored.push(name.clone());
        }
    }
    if !restored.is_empty() {
        let store = ContentStore::for_instance(&manager.instance_dir(&cfg.id));
        let mut content = store.load();
        for entry in &mut content.entries {
            if restored.contains(&entry.file_name) {
                entry.enabled = true;
            }
        }
        store.save(&content)?;
    }
    Ok(restored)
}

pub fn rollback_last_upgrade(
    manager: &InstanceManager,
    instance_id: &str,
) -> Result<InstanceConfig> {
    let mut cfg = manager.get(instance_id)?;
    let record = cfg.upgrade_history.pop().ok_or_else(|| {
        crate::error::MonoryxError::Instance("No recorded upgrade to roll back.".to_string())
    })?;
    restore_quarantined(manager, &cfg, &record)?;
    cfg.minecraft_version = record.from_version;
    cfg.loader_version = record.from_loader_version;
    cfg.resolved_version_id.clear();
    cfg.appcds_pending = false;
    manager.save(&cfg)?;
    Ok(cfg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::paths::MonoryxPaths;

    fn cfg() -> InstanceConfig {
        InstanceConfig::new(
            "Up".into(),
            "1.21.1".into(),
            LoaderKind::Fabric,
            "0.16.9".into(),
        )
    }

    fn entry(file: &str, gv: &str) -> InstalledEntry {
        InstalledEntry {
            file_name: file.into(),
            kind: ContentKind::Mod,
            project_id: None,
            project_slug: None,
            project_title: None,
            version_id: None,
            version_number: None,
            file_hash_sha512: None,
            file_hash_sha1: None,
            size: 0,
            enabled: true,
            installed_at: String::new(),
            loader: "fabric".into(),
            game_version: gv.into(),
        }
    }

    #[test]
    fn assessment_splits_mods_by_target_version() {
        let report = assess(
            &cfg(),
            &[
                entry("new.jar", "26.4"),
                entry("old.jar", "1.21.1"),
                entry("local.jar", ""),
            ],
            "26.4",
            Some(&["0.20.0".to_string()]),
        );
        assert_eq!(report.compatible_mods, vec!["new.jar"]);
        assert_eq!(report.incompatible_mods, vec!["old.jar"]);
        assert_eq!(report.unknown_mods, vec!["local.jar"]);
        assert_eq!(report.loader_supported, Some(true));
        assert!(!report.is_blocked());
    }

    #[test]
    fn assessment_blocks_missing_loader_and_flags_downgrade() {
        let report = assess(&cfg(), &[], "1.20.1", Some(&[]));
        assert!(report.is_blocked());
        assert!(report.downgrade);
        assert!(!is_downgrade("1.21.1", "26.4"));
        assert!(is_downgrade("26.4", "1.21.1"));
    }

    #[test]
    fn quarantine_then_rollback_restores_mods_and_version() {
        let dir = tempfile::tempdir().unwrap();
        let paths = MonoryxPaths::new(dir.path().to_path_buf());
        paths.ensure_all().unwrap();
        let manager = InstanceManager::new(paths);
        let mut original = manager
            .create(
                "Up".into(),
                "1.21.1".into(),
                LoaderKind::Fabric,
                "0.16.9".into(),
            )
            .unwrap();
        manager.ensure_game_dirs(&original.id).unwrap();
        let mods = manager.mods_dir(&original.id);
        std::fs::write(mods.join("old.jar"), b"jar").unwrap();
        let store = ContentStore::for_instance(&manager.instance_dir(&original.id));
        store
            .save(&crate::content::InstalledContent {
                entries: vec![entry("old.jar", "1.21.1")],
            })
            .unwrap();

        let moved = quarantine_mods(&manager, &original, &["old.jar".into()], "26.4").unwrap();
        assert_eq!(moved, vec!["old.jar"]);
        assert!(!mods.join("old.jar").exists());

        original.upgrade_history.push(UpgradeRecord {
            from_version: "1.21.1".into(),
            to_version: "26.4".into(),
            from_loader_version: "0.16.9".into(),
            to_loader_version: "0.20.0".into(),
            at: chrono::Utc::now().to_rfc3339(),
            quarantined_mods: moved,
        });
        original.minecraft_version = "26.4".into();
        original.loader_version = "0.20.0".into();
        manager.save(&original).unwrap();

        let rolled = rollback_last_upgrade(&manager, &original.id).unwrap();
        assert_eq!(rolled.minecraft_version, "1.21.1");
        assert_eq!(rolled.loader_version, "0.16.9");
        assert!(rolled.upgrade_history.is_empty());
        assert!(mods.join("old.jar").is_file());
    }
}
