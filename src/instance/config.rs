use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LoaderKind {
    #[default]
    Vanilla,
    Fabric,
    Quilt,
    Neoforge,
    Forge,
    Custom,
}

impl LoaderKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Vanilla => "vanilla",
            Self::Fabric => "fabric",
            Self::Quilt => "quilt",
            Self::Neoforge => "neoforge",
            Self::Forge => "forge",
            Self::Custom => "custom",
        }
    }

    #[must_use]
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Vanilla => "Vanilla",
            Self::Fabric => "Fabric",
            Self::Quilt => "Quilt",
            Self::Neoforge => "NeoForge",
            Self::Forge => "Forge",
            Self::Custom => "Custom",
        }
    }

    #[must_use]
    pub fn parse(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "fabric" => Self::Fabric,
            "quilt" => Self::Quilt,
            "neoforge" | "neo-forge" => Self::Neoforge,
            "forge" => Self::Forge,
            "custom" => Self::Custom,
            _ => Self::Vanilla,
        }
    }

    #[must_use]
    pub const fn all() -> [Self; 6] {
        [
            Self::Vanilla,
            Self::Fabric,
            Self::Quilt,
            Self::Neoforge,
            Self::Forge,
            Self::Custom,
        ]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpgradeRecord {
    pub from_version: String,
    pub to_version: String,
    pub from_loader_version: String,
    pub to_loader_version: String,
    pub at: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub quarantined_mods: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum JavaMode {
    #[default]
    Automatic,
    System,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaySession {
    pub started_at: String,
    pub duration_secs: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceConfig {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub minecraft_version: String,
    pub loader: LoaderKind,
    #[serde(default)]
    pub loader_version: String,

    #[serde(default)]
    pub resolved_version_id: String,
    #[serde(default = "default_min")]
    pub memory_min_mb: u64,
    #[serde(default = "default_max")]
    pub memory_max_mb: u64,
    #[serde(default)]
    pub java_mode: JavaMode,
    #[serde(default)]
    pub java_path: String,
    #[serde(default)]
    pub jvm_args: String,
    #[serde(default)]
    pub game_args: String,
    #[serde(default)]
    pub width: Option<u32>,
    #[serde(default)]
    pub height: Option<u32>,
    #[serde(default)]
    pub fullscreen: bool,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub last_played_at: Option<String>,
    #[serde(default)]
    pub total_plays: u64,
    #[serde(default)]
    pub play_time_secs: u64,
    #[serde(default)]
    pub boost_mode: Option<bool>,
    #[serde(default)]
    pub appcds_pending: bool,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub custom_software_label: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub custom_version_json: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub custom_extra_jars: Vec<String>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub server_playtime_secs: std::collections::BTreeMap<String, u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recent_sessions: Vec<PlaySession>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub upgrade_history: Vec<UpgradeRecord>,
    #[serde(default)]
    pub sandbox: bool,
    #[serde(default)]
    pub sandbox_isolate_network: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub banner_style: String,
}

fn default_min() -> u64 {
    512
}
fn default_max() -> u64 {
    crate::utils::system::default_max_memory_mb()
}

impl InstanceConfig {
    #[must_use]
    pub fn new(
        name: String,
        minecraft_version: String,
        loader: LoaderKind,
        loader_version: String,
    ) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            icon: "cube".to_string(),
            minecraft_version,
            loader,
            loader_version,
            resolved_version_id: String::new(),
            memory_min_mb: default_min(),
            memory_max_mb: crate::utils::system::default_max_memory_mb(),
            java_mode: JavaMode::Automatic,
            java_path: String::new(),
            jvm_args: String::new(),
            game_args: String::new(),
            width: None,
            height: None,
            fullscreen: false,
            created_at: chrono::Utc::now().to_rfc3339(),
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
        }
    }

    pub fn record_session(
        &mut self,
        started_at: String,
        duration_secs: u64,
        target: Option<String>,
    ) {
        if duration_secs == 0 {
            return;
        }
        self.recent_sessions.push(PlaySession {
            started_at,
            duration_secs,
            target,
        });
        if self.recent_sessions.len() > 14 {
            let drain_count = self.recent_sessions.len() - 14;
            self.recent_sessions.drain(..drain_count);
        }
    }

    pub fn record_server_playtime(&mut self, address: &str, secs: u64) {
        if secs == 0 {
            return;
        }
        let key = crate::instance::servers::normalize_server_address(address);
        if key.is_empty() {
            return;
        }
        *self.server_playtime_secs.entry(key).or_insert(0) += secs;
    }

    #[must_use]
    pub fn server_playtime(&self, address: &str) -> u64 {
        let key = crate::instance::servers::normalize_server_address(address);
        self.server_playtime_secs.get(&key).copied().unwrap_or(0)
    }

    #[must_use]
    pub fn loader_badge(&self) -> &str {
        if self.loader == LoaderKind::Custom && !self.custom_software_label.trim().is_empty() {
            self.custom_software_label.trim()
        } else {
            self.loader.display_name()
        }
    }

    pub fn validate(&self) -> crate::error::Result<()> {
        crate::utils::validation::validate_instance_name(&self.name)?;
        crate::utils::system::validate_memory(self.memory_min_mb, self.memory_max_mb)
            .map_err(crate::error::MonoryxError::InvalidConfig)?;
        if self.minecraft_version.trim().is_empty() {
            return Err(crate::error::MonoryxError::InvalidConfig(
                "Minecraft version must be set".to_string(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_roundtrip_toml() {
        let c = InstanceConfig::new(
            "Perf".into(),
            "1.21".into(),
            LoaderKind::Fabric,
            "0.16.9".into(),
        );
        let s = toml::to_string_pretty(&c).unwrap();
        let back: InstanceConfig = toml::from_str(&s).unwrap();
        assert_eq!(back.id, c.id);
        assert_eq!(back.loader, LoaderKind::Fabric);
    }

    #[test]
    fn loader_parse() {
        assert_eq!(LoaderKind::parse("FABRIC"), LoaderKind::Fabric);
        assert_eq!(LoaderKind::parse("neo-forge"), LoaderKind::Neoforge);
        assert_eq!(LoaderKind::parse("unknown"), LoaderKind::Vanilla);
    }

    #[test]
    fn instance_boost_mode_roundtrip() {
        let mut c = InstanceConfig::new(
            "Test".into(),
            "1.21".into(),
            LoaderKind::Vanilla,
            String::new(),
        );
        assert_eq!(c.boost_mode, None);
        c.boost_mode = Some(true);
        let s = toml::to_string_pretty(&c).unwrap();
        let back: InstanceConfig = toml::from_str(&s).unwrap();
        assert_eq!(back.boost_mode, Some(true));
    }
}
