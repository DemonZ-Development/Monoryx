use crate::config::GpuPreference;
use crate::error::{MonoryxError, Result};
use crate::minecraft::arguments::{
    expand_args, expand_legacy_args, split_user_args, LaunchSubstitutions,
};
use crate::minecraft::libraries::build_classpath;
use crate::minecraft::rules::RuleFeatures;
use crate::minecraft::version::VersionJson;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncBufReadExt as _, BufReader};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessState {
    Idle,
    Starting,
    Running,
    Stopped,
    Crashed(i32),
}

#[derive(Debug, Clone)]
pub struct LaunchContext {
    pub version: VersionJson,
    pub version_id: String,
    pub game_dir: PathBuf,
    pub assets_dir: PathBuf,
    pub libraries_dir: PathBuf,
    pub client_jar: PathBuf,
    pub natives_dir: PathBuf,
    pub java_exe: PathBuf,
    pub username: String,
    pub uuid: uuid::Uuid,

    pub access_token: String,
    pub user_type: String,
    pub memory_min_mb: u64,
    pub memory_max_mb: u64,
    pub resolution: Option<(u32, u32)>,
    pub fullscreen: bool,
    pub extra_jvm_args: String,
    pub extra_game_args: String,
    pub log_file: PathBuf,
    pub skins_restorer_compat: bool,
    pub appcds: AppCds,
    pub quick_play_singleplayer: Option<String>,
    pub quick_play_multiplayer: Option<String>,
    pub extra_classpath_jars: Vec<PathBuf>,
    pub sandbox: bool,
    pub sandbox_isolate_network: bool,
    pub sandbox_home: PathBuf,
    pub app_data_dir: PathBuf,
}

#[must_use]
pub fn supports_quick_play(minecraft_version: &str) -> bool {
    let trimmed = minecraft_version.trim();
    let core = trimmed.split(['-', ' ']).next().unwrap_or(trimmed);
    let mut parts = core.split('.');
    let Some(major) = parts.next().and_then(|s| s.parse::<u32>().ok()) else {
        return false;
    };
    let minor = parts
        .next()
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);
    major > 1 || (major == 1 && minor >= 20)
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum AppCds {
    #[default]
    Off,
    Record(PathBuf),
    Use(PathBuf),
}

#[must_use]
pub fn blocking_classpath_dir(cp_entries: &[PathBuf]) -> Option<&Path> {
    cp_entries.iter().find_map(|entry| {
        if entry.is_dir() && std::fs::read_dir(entry).is_ok_and(|mut d| d.next().is_some()) {
            Some(entry.as_path())
        } else {
            None
        }
    })
}

#[derive(Debug, Clone)]
pub struct LaunchPlan {
    pub java_exe: PathBuf,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub appcds_note: Option<String>,
    pub sandbox_home: Option<PathBuf>,
    pub sandbox_isolate_network: bool,
    pub app_data_dir: PathBuf,
}

pub fn build_launch_plan(ctx: &LaunchContext) -> Result<LaunchPlan> {
    let sep = if cfg!(target_os = "windows") {
        ";"
    } else {
        ":"
    };
    let mut cp_entries: Vec<PathBuf> = ctx
        .extra_classpath_jars
        .iter()
        .filter(|path| path.is_file())
        .cloned()
        .collect();
    cp_entries.extend(build_classpath(
        &ctx.version.libraries,
        &ctx.libraries_dir,
        &ctx.client_jar,
        "https://libraries.minecraft.net",
    ));
    let classpath = cp_entries
        .iter()
        .map(|p| p.display().to_string())
        .collect::<Vec<_>>()
        .join(sep);

    let assets_index = ctx
        .version
        .asset_index
        .as_ref()
        .map(|a| a.id.clone())
        .or_else(|| ctx.version.assets.clone())
        .unwrap_or_else(|| "legacy".to_string());

    let features = RuleFeatures {
        has_custom_resolution: ctx.resolution.is_some(),
        has_quick_plays_support: ctx.quick_play_singleplayer.is_some()
            || ctx.quick_play_multiplayer.is_some(),
        is_quick_play_singleplayer: ctx.quick_play_singleplayer.is_some(),
        is_quick_play_multiplayer: ctx.quick_play_multiplayer.is_some(),
        ..RuleFeatures::default()
    };

    let subs = LaunchSubstitutions {
        auth_player_name: ctx.username.clone(),
        version_name: ctx.version_id.clone(),
        game_directory: ctx.game_dir.display().to_string(),
        assets_root: ctx.assets_dir.display().to_string(),
        assets_index_name: assets_index,
        auth_uuid: ctx.uuid.hyphenated().to_string(),
        auth_uuid_undashed: ctx.uuid.as_simple().to_string(),
        auth_access_token: ctx.access_token.clone(),
        user_type: if ctx.skins_restorer_compat
            && (ctx.user_type == "legacy" || ctx.user_type.is_empty())
        {
            "mojang".to_string()
        } else if !ctx.user_type.is_empty() {
            ctx.user_type.clone()
        } else {
            "legacy".to_string()
        },
        version_type: ctx
            .version
            .kind
            .clone()
            .unwrap_or_else(|| "release".to_string()),
        natives_directory: ctx.natives_dir.display().to_string(),
        launcher_name: "MONORYX".to_string(),
        launcher_version: env!("CARGO_PKG_VERSION").to_string(),
        classpath: classpath.clone(),
        classpath_separator: sep.to_string(),
        primary_jar: ctx.client_jar.display().to_string(),
        resolution_width: ctx.resolution.map(|(w, _)| w.to_string()),
        resolution_height: ctx.resolution.map(|(_, h)| h.to_string()),
        quick_play_path: None,
        quick_play_singleplayer: ctx.quick_play_singleplayer.clone(),
        quick_play_multiplayer: ctx.quick_play_multiplayer.clone(),
        quick_play_realms: None,
    };
    let map = subs.as_map();

    let main_class = ctx.version.main_class.clone().ok_or_else(|| {
        MonoryxError::Launch("version metadata is missing the main class".to_string())
    })?;

    let max_mem = ctx.memory_max_mb.max(256);
    let min_mem = ctx.memory_min_mb.clamp(128, max_mem);

    let mut jvm: Vec<String> = vec![format!("-Xms{min_mem}M"), format!("-Xmx{max_mem}M")];

    let modern = ctx.version.arguments.is_some();
    if modern {
        if let Some(args) = &ctx.version.arguments {
            jvm.extend(expand_args(&args.jvm, &features, &map));
        }
    } else {
        jvm.push(format!("-Djava.library.path={}", subs.natives_directory));
        jvm.push("-cp".to_string());
        jvm.push(classpath);
    }

    if let Some(logging) = &ctx.version.logging {
        if let Some(arg) = logging
            .get("client")
            .and_then(|c| c.get("argument"))
            .and_then(|a| a.as_str())
        {
            jvm.push(substitute_logging_arg(
                arg,
                &ctx.game_dir,
                &logging_path(ctx),
            ));
        }
    }

    let user_jvm_args = split_user_args(&ctx.extra_jvm_args);

    jvm.extend(user_jvm_args);

    if ctx.skins_restorer_compat {
        let skin_flag = "-Dskinsrestorer.compat=true".to_string();
        if !jvm.contains(&skin_flag) {
            jvm.push(skin_flag);
        }
    }

    let mut appcds_note = None;
    match (&ctx.appcds, blocking_classpath_dir(&cp_entries)) {
        (_, Some(dir)) => {
            let note = format!(
                "Startup archive skipped: the classpath contains a folder that is not empty \
                 ({}). The JVM cannot archive classes that way.",
                dir.display()
            );
            tracing::warn!("{note}");
            if !matches!(ctx.appcds, AppCds::Off) {
                appcds_note = Some(note);
            }
        }
        (AppCds::Record(path), None) => {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            jvm.push(format!("-XX:ArchiveClassesAtExit={}", path.display()));
        }
        (AppCds::Use(path), None) => {
            if path.is_file() {
                jvm.push(format!("-XX:SharedArchiveFile={}", path.display()));
                jvm.push("-Xshare:auto".to_string());
                jvm.push(format!(
                    "-Xlog:cds=warning:file={}:time,uptime",
                    path.with_extension("cds.log").display()
                ));
            } else {
                tracing::debug!("startup archive enabled but none recorded yet");
            }
        }
        (AppCds::Off, None) => {}
    }

    let mut game: Vec<String> = Vec::new();
    if let Some(args) = &ctx.version.arguments {
        game.extend(expand_args(&args.game, &features, &map));
    } else if let Some(legacy) = &ctx.version.minecraft_arguments {
        game.extend(expand_legacy_args(legacy, &map));
    } else {
        return Err(MonoryxError::Launch(
            "version metadata has neither arguments nor minecraftArguments".to_string(),
        ));
    }
    game.extend(split_user_args(&ctx.extra_game_args));

    if let Some((w, h)) = ctx.resolution {
        if !modern {
            game.push("--width".to_string());
            game.push(w.to_string());
            game.push("--height".to_string());
            game.push(h.to_string());
        }
    }
    if let Some(server_addr) = &ctx.quick_play_multiplayer {
        if !game.iter().any(|a| a == "--quickPlayMultiplayer")
            && !game.iter().any(|a| a == "--server")
        {
            if supports_quick_play(&ctx.version.id) {
                game.push("--quickPlayMultiplayer".to_string());
                game.push(server_addr.clone());
            } else {
                let (host, port) = crate::instance::servers::split_host_port(server_addr);
                game.push("--server".to_string());
                game.push(host);
                game.push("--port".to_string());
                game.push(port.to_string());
            }
        }
    }
    if ctx.fullscreen && !game.iter().any(|a| a == "--fullscreen") {
        game.push("--fullscreen".to_string());
    }

    let mut args = jvm;
    args.push(main_class);
    args.extend(game);

    let sandbox_home = if ctx.sandbox {
        let _ = std::fs::create_dir_all(&ctx.sandbox_home);
        Some(ctx.sandbox_home.clone())
    } else {
        None
    };

    Ok(LaunchPlan {
        java_exe: ctx.java_exe.clone(),
        args,
        cwd: ctx.game_dir.clone(),
        appcds_note,
        sandbox_home,
        sandbox_isolate_network: ctx.sandbox_isolate_network,
        app_data_dir: ctx.app_data_dir.clone(),
    })
}

fn logging_path(ctx: &LaunchContext) -> PathBuf {
    if let Some(logging) = &ctx.version.logging {
        if let Some(id) = logging
            .get("client")
            .and_then(|c| c.get("file"))
            .and_then(|f| f.get("id"))
            .and_then(|v| v.as_str())
        {
            return ctx.client_jar.parent().unwrap_or(Path::new(".")).join(id);
        }
    }
    ctx.client_jar
        .parent()
        .unwrap_or(Path::new("."))
        .join("client.xml")
}

fn substitute_logging_arg(template: &str, _game_dir: &Path, path: &Path) -> String {
    template.replace("${path}", &path.display().to_string())
}

#[cfg(any(target_os = "windows", test))]
fn gpu_preference_code(preference: GpuPreference) -> &'static str {
    match preference {
        GpuPreference::System => "0",
        GpuPreference::HighPerformance => "2",
        GpuPreference::PowerSaving => "1",
    }
}

#[cfg(any(target_os = "windows", test))]
fn gpu_reg_args(java_exe: &Path, code: &str) -> Vec<String> {
    vec![
        "add".to_string(),
        r"HKCU\Software\Microsoft\DirectX\UserGpuPreferences".to_string(),
        "/v".to_string(),
        java_exe.display().to_string(),
        "/t".to_string(),
        "REG_SZ".to_string(),
        "/d".to_string(),
        format!("GpuPreference={code};"),
        "/f".to_string(),
    ]
}

#[cfg(target_os = "windows")]
fn system_reg_exe() -> PathBuf {
    let system_root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string());
    PathBuf::from(system_root).join("System32").join("reg.exe")
}

#[cfg(target_os = "windows")]
fn windows_registry_error(context: &str, status: Option<i32>) -> MonoryxError {
    MonoryxError::Launch(format!(
        "{context} failed{}",
        status.map_or_else(String::new, |c| format!(" (exit code {c})"))
    ))
}

#[cfg(target_os = "windows")]
async fn query_gpu_preference(java_exe: &Path) -> Result<Option<String>> {
    let reg = system_reg_exe();
    let mut cmd = tokio::process::Command::new(&reg);
    cmd.args([
        "query",
        r"HKCU\Software\Microsoft\DirectX\UserGpuPreferences",
        "/v",
        &java_exe.display().to_string(),
    ])
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .creation_flags(CREATE_NO_WINDOW)
    .kill_on_drop(true);
    let child = cmd
        .spawn()
        .map_err(|e| MonoryxError::Launch(format!("couldn't query GPU preference: {e}")))?;
    let output = match tokio::time::timeout(REG_QUERY_TIMEOUT, child.wait_with_output()).await {
        Ok(r) => {
            r.map_err(|e| MonoryxError::Launch(format!("couldn't query GPU preference: {e}")))?
        }
        Err(_) => {
            return Err(MonoryxError::Launch(
                "querying GPU preference timed out".to_string(),
            ));
        }
    };
    if !output.status.success() {
        return Ok(None);
    }
    let text = String::from_utf8_lossy(&output.stdout);
    Ok(parse_reg_query_value(
        &text,
        &java_exe.display().to_string(),
    ))
}

#[cfg(any(target_os = "windows", test))]
fn parse_reg_query_value(text: &str, value_name: &str) -> Option<String> {
    for line in text.lines() {
        let trimmed = line.trim_start();
        let Some(rest) = trimmed.strip_prefix(value_name) else {
            continue;
        };
        if !rest.starts_with(char::is_whitespace) {
            continue;
        }
        let mut parts = rest.split_whitespace();
        if parts.next().is_some() {
            if let Some(data) = parts.next() {
                return Some(data.to_string());
            }
        }
    }
    None
}

#[cfg(target_os = "windows")]
async fn write_gpu_preference(java_exe: &Path, code: &str) -> Result<()> {
    let reg = system_reg_exe();
    let mut cmd = tokio::process::Command::new(&reg);
    cmd.args(gpu_reg_args(java_exe, code))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW)
        .kill_on_drop(true);
    let child = cmd
        .spawn()
        .map_err(|e| MonoryxError::Launch(format!("couldn't update GPU preference: {e}")))?;
    let output = match tokio::time::timeout(REG_QUERY_TIMEOUT, child.wait_with_output()).await {
        Ok(r) => {
            r.map_err(|e| MonoryxError::Launch(format!("couldn't update GPU preference: {e}")))?
        }
        Err(_) => {
            return Err(MonoryxError::Launch(
                "updating GPU preference timed out".to_string(),
            ));
        }
    };
    if !output.status.success() {
        return Err(windows_registry_error(
            "updating GPU preference",
            output.status.code(),
        ));
    }
    Ok(())
}

pub async fn apply_gpu_preference(java_exe: &Path, preference: GpuPreference) -> Result<()> {
    #[cfg(target_os = "windows")]
    {
        apply_gpu_preference_windows(java_exe, preference).await
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = java_exe;
        match preference {
            GpuPreference::System => Ok(()),
            _ => Err(MonoryxError::Launch(
                "GPU preference is only supported on Windows".to_string(),
            )),
        }
    }
}

#[cfg(target_os = "windows")]
async fn apply_gpu_preference_windows(java_exe: &Path, preference: GpuPreference) -> Result<()> {
    let code = gpu_preference_code(preference);
    if code == "0" && query_gpu_preference(java_exe).await?.is_none() {
        tracing::debug!(
            "no existing GPU preference for {}; nothing to do",
            java_exe.display()
        );
        return Ok(());
    }
    write_gpu_preference(java_exe, code).await
}

#[cfg(target_os = "windows")]
const REG_QUERY_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[cfg(target_os = "linux")]
fn sandbox_command(plan: &LaunchPlan, home: &Path) -> Result<tokio::process::Command> {
    let Some(bwrap) = crate::minecraft::sandbox::find_bwrap() else {
        return Err(MonoryxError::Launch(
            "Sandbox mode needs bubblewrap on Linux. Install it (sudo apt install bubblewrap) or turn off Sandbox in this instance's settings."
                .to_string(),
        ));
    };
    let (dirs, files) = crate::minecraft::sandbox::linux_socket_plan();
    let spec = crate::minecraft::sandbox::BwrapSpec {
        game_dir: plan.cwd.clone(),
        home_dir: home.to_path_buf(),
        app_data_dir: plan.app_data_dir.clone(),
        java_exe: plan.java_exe.clone(),
        isolate_network: plan.sandbox_isolate_network,
        display_socket_dirs: dirs,
        runtime_socket_files: files,
    };
    let mut wrapped = tokio::process::Command::new(bwrap);
    wrapped.args(crate::minecraft::sandbox::bwrap_program_args(
        &spec, &plan.args,
    ));
    Ok(wrapped)
}

#[cfg(not(target_os = "linux"))]
fn sandbox_command(plan: &LaunchPlan, _home: &Path) -> Result<tokio::process::Command> {
    let mut plain = tokio::process::Command::new(&plan.java_exe);
    plain.args(&plan.args);
    Ok(plain)
}

fn build_spawn_command(plan: &LaunchPlan) -> Result<tokio::process::Command> {
    let mut cmd = match &plan.sandbox_home {
        Some(home) => sandbox_command(plan, home)?,
        None => {
            let mut plain = tokio::process::Command::new(&plan.java_exe);
            plain.args(&plan.args);
            plain
        }
    };
    if let Some(home) = &plan.sandbox_home {
        crate::minecraft::sandbox::apply_env_scrub(&mut cmd, home);
    }
    cmd.current_dir(&plan.cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    Ok(cmd)
}

#[derive(Debug)]
pub struct SupervisedProcess {
    state: Arc<Mutex<ProcessState>>,
    activity: Arc<Mutex<super::activity::GameActivity>>,
    child: Option<tokio::process::Child>,
    log_path: PathBuf,
}

impl SupervisedProcess {
    pub async fn spawn(plan: &LaunchPlan, log_file: &Path) -> Result<Self> {
        if let Some(parent) = log_file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let state = Arc::new(Mutex::new(ProcessState::Starting));
        let activity = Arc::new(Mutex::new(super::activity::GameActivity::Loading));
        let mut cmd = build_spawn_command(plan)?;

        #[cfg(target_os = "windows")]
        {
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child = cmd.spawn().map_err(|e| {
            MonoryxError::Launch(format!(
                "couldn't start Java ({}): {e}",
                plan.java_exe.display()
            ))
        })?;
        *state.lock().unwrap_or_else(|e| e.into_inner()) = ProcessState::Running;

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let log_path = log_file.to_path_buf();
        let state_clone = state.clone();
        let activity_clone = activity.clone();
        tokio::spawn(async move {
            let _ = pump_logs(stdout, stderr, &log_path, state_clone, activity_clone).await;
        });

        Ok(Self {
            state,
            activity,
            child: Some(child),
            log_path: log_file.to_path_buf(),
        })
    }

    pub fn activity_handle(&self) -> Arc<Mutex<super::activity::GameActivity>> {
        self.activity.clone()
    }

    pub fn process_id(&self) -> Option<u32> {
        self.child.as_ref().and_then(tokio::process::Child::id)
    }

    #[must_use]
    pub fn state(&self) -> ProcessState {
        *self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    #[must_use]
    pub fn log_path(&self) -> &Path {
        &self.log_path
    }

    pub async fn wait(&mut self) -> Result<i32> {
        let child = self
            .child
            .as_mut()
            .ok_or_else(|| MonoryxError::Launch("game process already reaped".to_string()))?;
        let status = child
            .wait()
            .await
            .map_err(|e| MonoryxError::Launch(format!("error waiting for game process: {e}")))?;
        let code = status.code().unwrap_or(-1);
        *self.state.lock().unwrap_or_else(|e| e.into_inner()) = if status.success() {
            ProcessState::Stopped
        } else {
            ProcessState::Crashed(code)
        };
        Ok(code)
    }

    pub async fn kill(&mut self) -> Result<()> {
        if let Some(child) = self.child.as_mut() {
            child
                .kill()
                .await
                .map_err(|e| MonoryxError::Launch(format!("couldn't stop game process: {e}")))?;
            *self.state.lock().unwrap_or_else(|e| e.into_inner()) = ProcessState::Stopped;
        }
        Ok(())
    }
}

async fn pump_logs(
    stdout: Option<tokio::process::ChildStdout>,
    stderr: Option<tokio::process::ChildStderr>,
    log_path: &Path,
    _state: Arc<Mutex<ProcessState>>,
    activity: Arc<Mutex<super::activity::GameActivity>>,
) -> Result<()> {
    let file = tokio::fs::File::create(log_path)
        .await
        .map_err(MonoryxError::Io)?;
    let writer = Arc::new(tokio::sync::Mutex::new(tokio::io::BufWriter::new(file)));

    use tokio::io::AsyncWriteExt as _;

    let stdout_fut = {
        let writer = writer.clone();
        let activity = activity.clone();
        async move {
            if let Some(stdout) = stdout {
                let mut lines = BufReader::new(stdout).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    if let Ok(mut activity) = activity.lock() {
                        activity.observe(&line);
                    }
                    let mut guard = writer.lock().await;
                    let _ = guard
                        .write_all(format!("[STDOUT] {line}\n").as_bytes())
                        .await;
                }
            }
        }
    };

    let stderr_fut = {
        let writer = writer.clone();
        async move {
            if let Some(stderr) = stderr {
                let mut lines = BufReader::new(stderr).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    if let Ok(mut activity) = activity.lock() {
                        activity.observe(&line);
                    }
                    let mut guard = writer.lock().await;
                    let _ = guard
                        .write_all(format!("[STDERR] {line}\n").as_bytes())
                        .await;
                }
            }
        }
    };

    tokio::join!(stdout_fut, stderr_fut);

    let mut guard = writer.lock().await;
    guard.flush().await.map_err(MonoryxError::Io)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::minecraft::version::VersionJson;

    fn minimal_version() -> VersionJson {
        serde_json::from_value(serde_json::json!({
            "id": "1.21",
            "type": "release",
            "mainClass": "net.minecraft.client.main.Main",
            "minecraftArguments": "--username ${auth_player_name} --version ${version_name} --gameDir ${game_directory} --assetsDir ${assets_root} --assetIndex ${assets_index_name} --uuid ${auth_uuid} --accessToken ${auth_access_token} --userType ${user_type}",
            "libraries": [],
            "assets": "1.21"
        }))
        .unwrap()
    }

    fn ctx() -> LaunchContext {
        LaunchContext {
            version: minimal_version(),
            version_id: "1.21".into(),
            appcds: AppCds::Off,
            game_dir: PathBuf::from("/tmp/game"),
            assets_dir: PathBuf::from("/tmp/assets"),
            libraries_dir: PathBuf::from("/tmp/libraries"),
            client_jar: PathBuf::from("/tmp/client.jar"),
            natives_dir: PathBuf::from("/tmp/natives"),
            java_exe: PathBuf::from("java"),
            username: "Steve".into(),
            uuid: uuid::Uuid::nil(),
            access_token: "token".into(),
            user_type: "legacy".into(),
            memory_min_mb: 512,
            memory_max_mb: 2048,
            resolution: None,
            fullscreen: false,
            extra_jvm_args: String::new(),
            extra_game_args: String::new(),
            log_file: PathBuf::from("/tmp/game.log"),
            skins_restorer_compat: true,
            quick_play_singleplayer: None,
            quick_play_multiplayer: None,
            extra_classpath_jars: Vec::new(),
            sandbox: false,
            sandbox_isolate_network: false,
            sandbox_home: PathBuf::from("/tmp/sandbox-home"),
            app_data_dir: PathBuf::from("/tmp/monoryx"),
        }
    }

    #[test]
    fn quick_play_version_detection() {
        assert!(!supports_quick_play("1.19.4"));
        assert!(!supports_quick_play("1.16.5"));
        assert!(supports_quick_play("1.20"));
        assert!(supports_quick_play("1.20.4"));
        assert!(supports_quick_play("1.21.4"));
        assert!(supports_quick_play("26.1"));
        assert!(supports_quick_play("26.4.1"));
    }

    #[test]
    fn skins_restorer_compat_plan_flags() {
        let mut c = ctx();
        c.skins_restorer_compat = true;
        let plan = build_launch_plan(&c).unwrap();
        assert!(plan
            .args
            .contains(&"-Dskinsrestorer.compat=true".to_string()));

        let mut c_legacy = ctx();
        c_legacy.skins_restorer_compat = false;
        let plan_legacy = build_launch_plan(&c_legacy).unwrap();
        assert!(!plan_legacy
            .args
            .contains(&"-Dskinsrestorer.compat=true".to_string()));
    }

    #[test]
    fn microsoft_account_preserves_msa_user_type() {
        let mut c = ctx();
        c.user_type = "msa".into();
        c.skins_restorer_compat = true;
        let plan = build_launch_plan(&c).unwrap();
        assert!(plan.args.contains(&"msa".to_string()));
    }

    #[test]
    fn default_plan_keeps_jvm_defaults() {
        let plan = build_launch_plan(&ctx()).unwrap();
        assert!(!plan.args.iter().any(|arg| arg.starts_with("-XX:")));
        assert!(plan.args.contains(&"-Xms512M".to_string()));
    }

    #[test]
    fn custom_jvm_flags_are_left_alone() {
        let mut c = ctx();
        c.extra_jvm_args = "-XX:+UseZGC -XX:MaxGCPauseMillis=100".to_string();
        let plan = build_launch_plan(&c).unwrap();

        assert!(!plan.args.contains(&"-XX:+UseG1GC".to_string()));
        assert!(plan.args.contains(&"-XX:+UseZGC".to_string()));

        assert!(plan.args.contains(&"-XX:MaxGCPauseMillis=100".to_string()));
        assert!(!plan.args.contains(&"-XX:MaxGCPauseMillis=50".to_string()));
    }

    #[test]
    fn inverted_heap_sizes_clamped_safely() {
        let mut c = ctx();
        c.memory_min_mb = 4096;
        c.memory_max_mb = 2048;
        let plan = build_launch_plan(&c).unwrap();
        assert!(plan.args.contains(&"-Xms2048M".to_string()));
        assert!(plan.args.contains(&"-Xmx2048M".to_string()));
    }

    #[test]
    fn legacy_plan_substitutes() {
        let plan = build_launch_plan(&ctx()).unwrap();
        let joined = plan.args.join(" ");
        assert!(joined.contains("--username Steve"));
        assert!(joined.contains("--version 1.21"));
        assert!(joined.contains("-Xmx2048M"));
        assert!(joined.contains("net.minecraft.client.main.Main"));
    }

    #[test]
    fn user_args_appended() {
        let mut c = ctx();
        c.extra_game_args = "--demo".into();
        c.extra_jvm_args = "-Dfoo=bar".into();
        let plan = build_launch_plan(&c).unwrap();
        assert!(plan.args.contains(&"-Dfoo=bar".to_string()));
        assert!(plan.args.contains(&"--demo".to_string()));
    }

    #[test]
    fn gpu_reg_args_use_explicit_value_data() {
        let java_exe = Path::new(r"C:\Program Files\Java\bin\javaw.exe");
        for (preference, code) in [
            (GpuPreference::System, "0"),
            (GpuPreference::HighPerformance, "2"),
            (GpuPreference::PowerSaving, "1"),
        ] {
            let args = gpu_reg_args(java_exe, gpu_preference_code(preference));
            assert_eq!(args[0], "add");
            assert_eq!(
                args[1],
                r"HKCU\Software\Microsoft\DirectX\UserGpuPreferences"
            );
            assert_eq!(args[2], "/v");
            assert_eq!(args[3], java_exe.display().to_string());
            assert_eq!(args[4], "/t");
            assert_eq!(args[5], "REG_SZ");
            assert_eq!(args[6], "/d");
            assert_eq!(args[7], format!("GpuPreference={code};"));
            assert_eq!(args[8], "/f");
        }
    }

    #[test]
    fn parse_reg_query_value_extracts_value_data() {
        let text = "\r\nHKEY_CURRENT_USER\\Software\\Microsoft\\DirectX\\UserGpuPreferences\r\n    C:\\Program Files\\Java\\bin\\javaw.exe    REG_SZ    GpuPreference=1\r\n\r\n";
        assert_eq!(
            parse_reg_query_value(text, r"C:\Program Files\Java\bin\javaw.exe"),
            Some("GpuPreference=1".to_string())
        );
        assert_eq!(
            parse_reg_query_value(text, r"C:\Program Files\Other\bin\javaw.exe"),
            None
        );
    }

    #[test]
    fn builds_launch_plan_for_26_4_1_with_modern_jvm_and_lwjgl_natives() {
        let os_name = crate::utils::system::mojang_os();
        let version: VersionJson = serde_json::from_value(serde_json::json!({
            "id": "26.4.1",
            "type": "release",
            "mainClass": "net.minecraft.client.main.Main",
            "javaVersion": { "component": "java-runtime-epsilon", "majorVersion": 25 },
            "arguments": {
                "jvm": [
                    "-XX:StackShadowPages=32",
                    "--enable-native-access=ALL-UNNAMED",
                    "--add-exports",
                    "java.base/jdk.internal.misc=ALL-UNNAMED",
                    "-Djava.library.path=${natives_directory}/java",
                    "-Djna.tmpdir=${natives_directory}/jna",
                    "-Dorg.lwjgl.system.SharedLibraryExtractPath=${natives_directory}/lwjgl",
                    "-Dio.netty.native.workdir=${natives_directory}/netty",
                    "-cp",
                    "${classpath}"
                ],
                "game": [
                    "--username",
                    "${auth_player_name}",
                    "--version",
                    "${version_name}",
                    "--gameDir",
                    "${game_directory}",
                    "--assetsDir",
                    "${assets_root}",
                    "--assetIndex",
                    "${assets_index_name}",
                    "--uuid",
                    "${auth_uuid}",
                    "--accessToken",
                    "${auth_access_token}"
                ]
            },
            "libraries": [
                { "name": "org.lwjgl:lwjgl-sdl:3.4.3-mojang" },
                {
                    "name": "org.lwjgl:lwjgl-sdl:3.4.3-mojang:natives-windows",
                    "rules": [{ "action": "allow", "os": { "name": "windows" } }]
                },
                {
                    "name": "org.lwjgl:lwjgl-sdl:3.4.3-mojang:natives-windows-arm64",
                    "rules": [{ "action": "allow", "os": { "name": "windows" } }]
                },
                {
                    "name": "org.lwjgl:lwjgl-sdl:3.4.3-mojang:natives-linux",
                    "rules": [{ "action": "allow", "os": { "name": "linux" } }]
                },
                {
                    "name": "org.lwjgl:lwjgl-vulkan:3.4.3-mojang"
                }
            ]
        }))
        .unwrap();
        let mut c = ctx();
        c.version = version;
        c.version_id = "26.4.1".into();
        c.quick_play_multiplayer = Some("play.example.com".into());
        let plan = build_launch_plan(&c).unwrap();
        assert!(plan.args.contains(&"-XX:StackShadowPages=32".to_string()));
        assert!(plan
            .args
            .contains(&"--enable-native-access=ALL-UNNAMED".to_string()));
        let exports_pos = plan.args.iter().position(|a| a == "--add-exports").unwrap();
        assert_eq!(
            plan.args.get(exports_pos + 1).map(String::as_str),
            Some("java.base/jdk.internal.misc=ALL-UNNAMED")
        );
        let cp_pos = plan.args.iter().position(|a| a == "-cp").unwrap();
        let cp = &plan.args[cp_pos + 1];
        assert!(cp.contains("lwjgl-sdl-3.4.3-mojang.jar"));
        assert!(cp.contains("lwjgl-vulkan-3.4.3-mojang.jar"));
        if os_name == "windows" {
            assert!(cp.contains("natives-windows.jar"));
            assert!(cp.contains("natives-windows-arm64.jar"));
            assert!(!cp.contains("natives-linux.jar"));
        } else if os_name == "linux" {
            assert!(cp.contains("natives-linux.jar"));
            assert!(!cp.contains("natives-windows.jar"));
        }
        assert!(plan
            .args
            .iter()
            .any(|a| a.ends_with("/lwjgl") || a.ends_with("\\lwjgl")));
        assert!(plan.args.contains(&"--quickPlayMultiplayer".to_string()));
    }
}

#[cfg(test)]
mod appcds_tests {
    use super::{blocking_classpath_dir, AppCds};
    use std::path::PathBuf;

    #[test]
    fn a_jar_classpath_does_not_block_archiving() {
        let temp = tempfile::tempdir().unwrap();
        let jar = temp.path().join("some-library.jar");
        std::fs::write(&jar, b"PK").unwrap();
        assert_eq!(blocking_classpath_dir(&[jar]), None);
    }

    #[test]
    fn a_non_empty_directory_blocks_archiving() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join("classes");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("Something.class"), b"x").unwrap();
        assert_eq!(
            blocking_classpath_dir(std::slice::from_ref(&dir)),
            Some(dir.as_path())
        );
    }

    #[test]
    fn an_empty_directory_is_fine() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join("empty");
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(blocking_classpath_dir(&[dir]), None);
    }

    #[test]
    fn a_missing_entry_does_not_block_archiving() {
        let temp = tempfile::tempdir().unwrap();
        assert_eq!(blocking_classpath_dir(&[temp.path().join("gone")]), None);
    }

    #[test]
    fn off_is_the_default() {
        assert_eq!(AppCds::default(), AppCds::Off);
    }

    #[test]
    fn record_and_use_carry_their_path() {
        let p = PathBuf::from("/tmp/game.jsa");
        assert_eq!(AppCds::Record(p.clone()), AppCds::Record(p.clone()));
        assert_eq!(AppCds::Use(p.clone()), AppCds::Use(p));
        assert_ne!(
            AppCds::Use(PathBuf::from("/a")),
            AppCds::Record(PathBuf::from("/a"))
        );
    }
}
