use std::path::{Path, PathBuf};

#[must_use]
pub fn is_sensitive_env_key(key: &str) -> bool {
    let upper = key.to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "LD_PRELOAD"
            | "LD_LIBRARY_PATH"
            | "LD_AUDIT"
            | "DYLD_INSERT_LIBRARIES"
            | "DYLD_LIBRARY_PATH"
            | "DYLD_FALLBACK_LIBRARY_PATH"
            | "SSH_AUTH_SOCK"
            | "SSH_AGENT_PID"
            | "JAVA_TOOL_OPTIONS"
            | "JDK_JAVA_OPTIONS"
            | "_JAVA_OPTIONS"
            | "PYTHONPATH"
            | "PERL5LIB"
    ) || upper.ends_with("_TOKEN")
        || upper.ends_with("_SECRET")
        || upper.ends_with("_API_KEY")
        || upper.ends_with("_PASSWORD")
        || upper.ends_with("_PASSWD")
}

#[must_use]
pub fn find_bwrap() -> Option<PathBuf> {
    for candidate in ["/usr/bin/bwrap", "/bin/bwrap", "/usr/local/bin/bwrap"] {
        let path = PathBuf::from(candidate);
        if path.is_file() {
            return Some(path);
        }
    }
    let path_var = std::env::var_os("PATH")?;
    std::env::split_paths(&path_var)
        .map(|dir| dir.join("bwrap"))
        .find(|p| p.is_file())
}

#[derive(Debug, Clone)]
pub struct BwrapSpec {
    pub game_dir: PathBuf,
    pub home_dir: PathBuf,
    pub app_data_dir: PathBuf,
    pub java_exe: PathBuf,
    pub isolate_network: bool,
    pub display_socket_dirs: Vec<PathBuf>,
    pub runtime_socket_files: Vec<PathBuf>,
}

fn path_is_under(path: &Path, root: &Path) -> bool {
    path.starts_with(root)
}

#[must_use]
pub fn bwrap_program_args(spec: &BwrapSpec, java_args: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push = |args: &[&str]| {
        out.extend(args.iter().map(|s| s.to_string()));
    };
    push(&["--ro-bind", "/usr", "/usr"]);
    push(&["--ro-bind", "/etc", "/etc"]);
    push(&["--proc", "/proc"]);
    push(&["--dev", "/dev"]);
    push(&["--tmpfs", "/tmp"]);
    for dir in &spec.display_socket_dirs {
        out.push("--ro-bind".into());
        out.push(dir.display().to_string());
        out.push(dir.display().to_string());
    }
    for file in &spec.runtime_socket_files {
        out.push("--ro-bind".into());
        out.push(file.display().to_string());
        out.push(file.display().to_string());
    }
    out.push("--bind".into());
    out.push(spec.home_dir.display().to_string());
    out.push(spec.home_dir.display().to_string());
    out.push("--bind".into());
    out.push(spec.game_dir.display().to_string());
    out.push(spec.game_dir.display().to_string());
    if !spec.app_data_dir.as_os_str().is_empty() {
        out.push("--ro-bind".into());
        out.push(spec.app_data_dir.display().to_string());
        out.push(spec.app_data_dir.display().to_string());
    }
    let covered = path_is_under(&spec.java_exe, &spec.app_data_dir)
        || path_is_under(&spec.java_exe, Path::new("/usr"));
    if !covered {
        if let Some(parent) = spec.java_exe.parent() {
            if !parent.as_os_str().is_empty() {
                out.push("--ro-bind".into());
                out.push(parent.display().to_string());
                out.push(parent.display().to_string());
            }
        }
    }
    out.push("--setenv".into());
    out.push("HOME".into());
    out.push(spec.home_dir.display().to_string());
    if spec.isolate_network {
        out.push("--unshare-net".into());
    }
    out.push("--chdir".into());
    out.push(spec.game_dir.display().to_string());
    out.push("--".into());
    out.push(spec.java_exe.display().to_string());
    out.extend(java_args.iter().cloned());
    out
}

#[must_use]
pub fn linux_socket_plan() -> (Vec<PathBuf>, Vec<PathBuf>) {
    let mut dirs = Vec::new();
    let x11 = PathBuf::from("/tmp/.X11-unix");
    if x11.is_dir() {
        dirs.push(x11);
    }
    if let Ok(runtime) = std::env::var("XDG_RUNTIME_DIR") {
        if !runtime.is_empty() {
            if let Ok(display) = std::env::var("WAYLAND_DISPLAY") {
                if !display.is_empty() && !display.contains('/') {
                    let sock = Path::new(&runtime).join(&display);
                    if sock.exists() {
                        return (dirs, vec![sock]);
                    }
                }
            }
        }
    }
    (dirs, Vec::new())
}

pub fn apply_env_scrub(cmd: &mut tokio::process::Command, home_dir: &Path) {
    for (key, _) in std::env::vars_os() {
        if let Some(key_str) = key.to_str() {
            if is_sensitive_env_key(key_str) {
                cmd.env_remove(&key);
            }
        }
    }
    cmd.env("HOME", home_dir);
    cmd.env("MONORYX_SANDBOX_HOME", home_dir);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(isolate: bool) -> BwrapSpec {
        BwrapSpec {
            game_dir: PathBuf::from("/home/test/.local/share/MONORYX/instances/abc/game"),
            home_dir: PathBuf::from("/home/test/.local/share/MONORYX/instances/abc/sandbox-home"),
            app_data_dir: PathBuf::from("/home/test/.local/share/MONORYX"),
            java_exe: PathBuf::from("/home/test/.local/share/MONORYX/java/21/bin/java"),
            isolate_network: isolate,
            display_socket_dirs: vec![PathBuf::from("/tmp/.X11-unix")],
            runtime_socket_files: vec![PathBuf::from("/run/user/1000/wayland-0")],
        }
    }

    #[test]
    fn bwrap_args_bind_only_instance_appdata_and_system() {
        let args = bwrap_program_args(&spec(false), &["-Xmx2G".into(), "Main".into()]);
        let joined = args.join(" ");
        assert!(joined.contains("--ro-bind /usr /usr"));
        assert!(joined.contains("--bind /home/test/.local/share/MONORYX/instances/abc/game"));
        assert!(joined
            .contains("--ro-bind /home/test/.local/share/MONORYX /home/test/.local/share/MONORYX"));
        assert!(joined.contains("--setenv HOME"));
        assert!(joined.contains("--ro-bind /tmp/.X11-unix /tmp/.X11-unix"));
        assert!(joined.contains("--ro-bind /run/user/1000/wayland-0"));
        assert!(!args.contains(&"--unshare-net".to_string()));
        assert_eq!(args.last().unwrap(), "Main");
        let sep = args.iter().position(|a| a == "--").unwrap();
        assert_eq!(
            args[sep + 1],
            "/home/test/.local/share/MONORYX/java/21/bin/java"
        );
    }

    #[test]
    fn bwrap_args_isolate_network_only_when_requested() {
        let args = bwrap_program_args(&spec(true), &[]);
        assert!(args.contains(&"--unshare-net".to_string()));
    }

    #[test]
    fn sensitive_env_keys_cover_injection_and_secret_patterns() {
        for key in [
            "LD_PRELOAD",
            "DYLD_INSERT_LIBRARIES",
            "SSH_AUTH_SOCK",
            "JAVA_TOOL_OPTIONS",
            "SERVICE_API_KEY",
            "GITHUB_TOKEN",
            "DB_PASSWORD",
        ] {
            assert!(is_sensitive_env_key(key), "{key}");
        }
        for key in ["PATH", "HOME", "DISPLAY", "LANG"] {
            assert!(!is_sensitive_env_key(key), "{key}");
        }
    }
}
