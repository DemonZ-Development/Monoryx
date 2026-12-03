use crate::downloads::DownloadManager;
use crate::error::{MonoryxError, Result};
use crate::instance::config::LoaderKind;
use crate::loaders::{persist_profile, ModLoader};
use crate::minecraft::manifest::fetch_manifest;
use crate::minecraft::version::{fetch_version_json, merge_versions, VersionJson};
use crate::storage::paths::MonoryxPaths;
use async_trait::async_trait;
use std::path::{Path, PathBuf};

pub struct CustomLoader;

#[async_trait]
impl ModLoader for CustomLoader {
    fn id(&self) -> LoaderKind {
        LoaderKind::Custom
    }

    async fn latest_stable(
        &self,
        _client: &reqwest::Client,
        _minecraft_version: &str,
    ) -> Result<String> {
        Ok("custom".to_string())
    }

    async fn available_versions(
        &self,
        _client: &reqwest::Client,
        _minecraft_version: &str,
    ) -> Result<Vec<String>> {
        let mut versions = vec!["custom".to_string()];
        versions.extend(list_local_custom_profiles(&MonoryxPaths::global()));
        Ok(versions)
    }

    async fn install(
        &self,
        dm: &DownloadManager,
        paths: &MonoryxPaths,
        minecraft_version: &str,
        loader_version: &str,
    ) -> Result<VersionJson> {
        let cache = crate::storage::cache::DiskCache::new(
            paths.manifests_dir(),
            std::time::Duration::from_secs(3600),
        );
        let manifest = fetch_manifest(dm.client(), &cache).await?;
        let entry = manifest
            .versions
            .iter()
            .find(|v| v.id == minecraft_version)
            .ok_or_else(|| {
                MonoryxError::VersionNotFound(format!("Minecraft {minecraft_version} not found"))
            })?;
        let base = fetch_version_json(dm.client(), &cache, minecraft_version, &entry.url).await?;

        let trimmed = loader_version.trim();
        if trimmed.is_empty() || trimmed == "custom" {
            return Ok(base);
        }

        let json_path = resolve_custom_json_path(paths, trimmed)?;
        let raw = std::fs::read_to_string(&json_path).map_err(|e| {
            MonoryxError::LoaderUnavailable(format!(
                "Could not read custom software profile '{}': {e}",
                json_path.display()
            ))
        })?;
        let mut fragment: VersionJson = serde_json::from_str(&raw).map_err(|e| {
            MonoryxError::LoaderUnavailable(format!("Invalid custom version JSON: {e}"))
        })?;
        crate::utils::fs::safe_file_name(&fragment.id)?;
        for lib in &mut fragment.libraries {
            let has_remote_url = lib
                .downloads
                .as_ref()
                .and_then(|d| d.artifact.as_ref())
                .is_some_and(|a| !a.url.trim().is_empty())
                || lib.url.as_deref().is_some_and(|u| !u.trim().is_empty());
            if !has_remote_url {
                if let Some(rel) = crate::minecraft::libraries::maven_path(&lib.name) {
                    if let Ok(local_path) =
                        crate::utils::fs::safe_join(&paths.libraries_dir(), &rel)
                    {
                        if local_path.is_file() {
                            lib.local = true;
                        }
                    }
                }
            }
        }
        let merged = merge_versions(&base, &fragment);
        persist_profile(paths, &merged).await?;
        Ok(merged)
    }
}

fn resolve_custom_json_path(paths: &MonoryxPaths, spec: &str) -> Result<PathBuf> {
    let direct = Path::new(spec);
    if direct.is_file() {
        return Ok(direct.to_path_buf());
    }
    crate::utils::fs::safe_file_name(spec)?;
    let candidate = paths.versions_dir().join(spec).join(format!("{spec}.json"));
    if candidate.is_file() {
        return Ok(candidate);
    }
    Err(MonoryxError::LoaderUnavailable(format!(
        "Custom software profile '{spec}' was not found."
    )))
}

#[must_use]
pub fn list_local_custom_profiles(paths: &MonoryxPaths) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(paths.versions_dir()) else {
        return Vec::new();
    };
    let mut ids: Vec<String> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if !path.is_dir() {
                return None;
            }
            let id = entry.file_name().to_str()?.to_string();
            crate::utils::fs::safe_file_name(&id).ok()?;
            let json = path.join(format!("{id}.json"));
            json.is_file().then_some(id)
        })
        .collect();
    ids.sort();
    ids
}

pub fn import_custom_version_json(paths: &MonoryxPaths, source_json: &Path) -> Result<String> {
    let raw = std::fs::read_to_string(source_json)?;
    let parsed: VersionJson = serde_json::from_str(&raw)
        .map_err(|e| MonoryxError::InvalidConfig(format!("Custom profile JSON is invalid: {e}")))?;
    crate::utils::fs::safe_file_name(&parsed.id)?;
    let target_dir = paths.versions_dir().join(&parsed.id);
    std::fs::create_dir_all(&target_dir)?;
    let dest_json = target_dir.join(format!("{}.json", parsed.id));
    crate::utils::fs::atomic_write(&dest_json, raw.as_bytes())?;

    let sibling_jar = source_json.with_extension("jar");
    if sibling_jar.is_file() {
        let jar_name = parsed.jar.as_deref().unwrap_or(&parsed.id);
        if crate::utils::fs::safe_file_name(jar_name).is_ok() {
            let dest_jar = target_dir.join(format!("{jar_name}.jar"));
            std::fs::copy(&sibling_jar, &dest_jar)?;
        }
    }
    Ok(parsed.id)
}

pub fn attach_custom_jar(instance_dir: &Path, source_jar: &Path) -> Result<String> {
    let ext = source_jar
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    if ext != "jar" {
        return Err(MonoryxError::InvalidConfig(
            "Select a valid .jar file for custom software.".to_string(),
        ));
    }
    let name = source_jar
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| MonoryxError::InvalidConfig("Invalid JAR file name.".to_string()))?;
    crate::utils::fs::safe_file_name(name)?;
    let libs_dir = instance_dir.join("custom-libs");
    std::fs::create_dir_all(&libs_dir)?;
    let dest = libs_dir.join(name);
    std::fs::copy(source_jar, &dest)?;
    Ok(name.to_string())
}

pub fn remove_custom_jar(instance_dir: &Path, jar_name: &str) -> Result<()> {
    crate::utils::fs::safe_file_name(jar_name)?;
    let path = instance_dir.join("custom-libs").join(jar_name);
    if path.is_file() {
        std::fs::remove_file(path)?;
    }
    Ok(())
}

#[must_use]
pub fn resolve_custom_jars(instance_dir: &Path, names: &[String]) -> Vec<PathBuf> {
    let libs_dir = instance_dir.join("custom-libs");
    names
        .iter()
        .filter_map(|name| {
            crate::utils::fs::safe_file_name(name).ok()?;
            let path = libs_dir.join(name);
            path.is_file().then_some(path)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_custom_version_json_and_lists_profile() {
        let dir = tempfile::tempdir().unwrap();
        let paths = MonoryxPaths::new(dir.path().to_path_buf());
        paths.ensure_all().unwrap();
        let src = dir.path().join("my-custom-client.json");
        std::fs::write(
            &src,
            r#"{"id":"1.21.1-custom-dev","inheritsFrom":"1.21.1","mainClass":"net.minecraft.client.main.Main","libraries":[]}"#,
        )
        .unwrap();

        let id = import_custom_version_json(&paths, &src).unwrap();
        assert_eq!(id, "1.21.1-custom-dev");
        assert!(list_local_custom_profiles(&paths).contains(&id));
    }

    #[test]
    fn attaches_resolves_and_removes_custom_jars() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("custom-mod.jar");
        std::fs::write(&src, b"PK\x03\x04dummy").unwrap();
        let inst_dir = dir.path().join("instance");

        let attached = attach_custom_jar(&inst_dir, &src).unwrap();
        assert_eq!(attached, "custom-mod.jar");
        let resolved = resolve_custom_jars(&inst_dir, std::slice::from_ref(&attached));
        assert_eq!(resolved.len(), 1);
        assert!(resolved[0].ends_with("custom-mod.jar"));

        remove_custom_jar(&inst_dir, &attached).unwrap();
        assert!(resolve_custom_jars(&inst_dir, &[attached]).is_empty());
    }
}
