#[cfg(target_os = "windows")]
pub fn copy_image_file_to_clipboard(path: &std::path::Path) -> Result<(), String> {
    let rgba = image::open(path)
        .map_err(|e| format!("Could not read image: {e}"))?
        .to_rgba8();
    let (width, height) = rgba.dimensions();
    if width == 0 || height == 0 || u64::from(width) * u64::from(height) > 36_000_000 {
        return Err("Image dimensions are invalid or too large.".to_string());
    }
    let header_size = 40usize;
    let pixel_bytes = (width as usize) * (height as usize) * 4;
    let total_size = header_size + pixel_bytes;
    let mut dib = Vec::with_capacity(total_size);
    dib.extend_from_slice(&(header_size as u32).to_le_bytes());
    dib.extend_from_slice(&(width as i32).to_le_bytes());
    dib.extend_from_slice(&(height as i32).to_le_bytes());
    dib.extend_from_slice(&1u16.to_le_bytes());
    dib.extend_from_slice(&32u16.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    dib.extend_from_slice(&(pixel_bytes as u32).to_le_bytes());
    dib.extend_from_slice(&0i32.to_le_bytes());
    dib.extend_from_slice(&0i32.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());

    for y in (0..height).rev() {
        for x in 0..width {
            let px = rgba.get_pixel(x, y).0;
            dib.push(px[2]);
            dib.push(px[1]);
            dib.push(px[0]);
            dib.push(px[3]);
        }
    }

    const GMEM_MOVEABLE: u32 = 0x0002;
    const CF_DIB: u32 = 8;

    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalAlloc(flags: u32, bytes: usize) -> *mut core::ffi::c_void;
        fn GlobalLock(hmem: *mut core::ffi::c_void) -> *mut u8;
        fn GlobalUnlock(hmem: *mut core::ffi::c_void) -> i32;
        fn GlobalFree(hmem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    }
    #[link(name = "user32")]
    extern "system" {
        fn OpenClipboard(hwnd: *mut core::ffi::c_void) -> i32;
        fn EmptyClipboard() -> i32;
        fn SetClipboardData(format: u32, hmem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
        fn CloseClipboard() -> i32;
    }

    unsafe {
        let hmem = GlobalAlloc(GMEM_MOVEABLE, dib.len());
        if hmem.is_null() {
            return Err("Could not allocate clipboard buffer.".to_string());
        }
        let ptr = GlobalLock(hmem);
        if ptr.is_null() {
            GlobalFree(hmem);
            return Err("Could not lock clipboard buffer.".to_string());
        }
        core::ptr::copy_nonoverlapping(dib.as_ptr(), ptr, dib.len());
        GlobalUnlock(hmem);

        if OpenClipboard(core::ptr::null_mut()) == 0 {
            GlobalFree(hmem);
            return Err("Clipboard is currently busy.".to_string());
        }
        EmptyClipboard();
        let placed = SetClipboardData(CF_DIB, hmem);
        CloseClipboard();
        if placed.is_null() {
            GlobalFree(hmem);
            return Err("Could not copy image to clipboard.".to_string());
        }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
pub fn copy_image_file_to_clipboard(path: &std::path::Path) -> Result<(), String> {
    let escaped = path.display().to_string().replace('"', "\\\"");
    let script = format!("set the clipboard to (read (POSIX file \"{escaped}\") as «class PNGf»)");
    let status = std::process::Command::new("osascript")
        .args(["-e", &script])
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err("Could not copy image to clipboard.".to_string())
    }
}

#[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
pub fn copy_image_file_to_clipboard(path: &std::path::Path) -> Result<(), String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    for (cmd, args) in [
        ("wl-copy", &["--type", "image/png"][..]),
        (
            "xclip",
            &["-selection", "clipboard", "-t", "image/png", "-i"][..],
        ),
    ] {
        if let Ok(mut child) = std::process::Command::new(cmd)
            .args(args)
            .stdin(std::process::Stdio::piped())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                use std::io::Write as _;
                let _ = stdin.write_all(&bytes);
            }
            if child.wait().is_ok_and(|s| s.success()) {
                return Ok(());
            }
        }
    }
    Err("Install wl-copy or xclip to copy images to clipboard.".to_string())
}

#[cfg(target_os = "windows")]
pub fn trim_process_memory() {
    extern "system" {
        fn SetProcessWorkingSetSize(
            process: *mut core::ffi::c_void,
            minimum_working_set_size: usize,
            maximum_working_set_size: usize,
        ) -> i32;
    }
    unsafe {
        let handle = windows_sys::Win32::System::Threading::GetCurrentProcess();
        let _ = SetProcessWorkingSetSize(handle, usize::MAX, usize::MAX);
    }
}

#[cfg(target_os = "linux")]
pub fn trim_process_memory() {
    extern "C" {
        fn malloc_trim(pad: usize) -> i32;
    }
    unsafe {
        let _ = malloc_trim(0);
    }
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub fn trim_process_memory() {}

#[must_use]
pub fn process_memory_mb() -> u64 {
    use sysinfo::{Pid, ProcessesToUpdate, System};
    let mut system = System::new_with_specifics(
        sysinfo::RefreshKind::nothing().with_memory(sysinfo::MemoryRefreshKind::everything()),
    );
    let pid = Pid::from_u32(std::process::id());
    system.refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
    system
        .process(pid)
        .map(|process| process.memory() / 1024 / 1024)
        .unwrap_or(0)
}

#[must_use]
pub fn total_memory_mb() -> u64 {
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
        let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        status.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        if unsafe { GlobalMemoryStatusEx(&mut status) } != 0 {
            return status.ullTotalPhys / 1024 / 1024;
        }
    }
    let mut sys = sysinfo::System::new_with_specifics(
        sysinfo::RefreshKind::nothing().with_memory(sysinfo::MemoryRefreshKind::everything()),
    );
    sys.refresh_memory();
    sys.total_memory() / 1024 / 1024
}

#[must_use]
pub fn default_max_memory_mb() -> u64 {
    let total = total_memory_mb();
    if total == 0 {
        return 2048;
    }

    (total / 4).clamp(1024, 3072)
}

#[must_use]
pub fn default_boost_max_memory_mb() -> u64 {
    let total = total_memory_mb();
    if total == 0 {
        return 2048;
    }

    (total / 5).clamp(1024, 2560)
}

#[must_use]
pub fn game_memory_limit_mb(configured: u64, eco: bool, standard: u64, eco_limit: u64) -> u64 {
    let _ = standard;
    if eco {
        configured.min(eco_limit)
    } else {
        configured
    }
}

#[must_use]
pub fn eco_memory_limited(configured: u64, eco: bool, eco_limit: u64) -> bool {
    eco && configured > eco_limit
}
#[must_use]
pub const fn default_min_memory_mb() -> u64 {
    512
}

pub fn validate_memory(min_mb: u64, max_mb: u64) -> Result<Option<String>, String> {
    if min_mb < 256 {
        return Err("Minimum memory must be at least 256 MB.".to_string());
    }
    if max_mb < 512 {
        return Err("Maximum memory must be at least 512 MB.".to_string());
    }
    if max_mb < min_mb {
        return Err("Maximum memory must be >= minimum memory.".to_string());
    }
    let total = total_memory_mb();
    if total > 0 && max_mb > total {
        return Ok(Some(format!(
            "Maximum ({max_mb} MB) exceeds total system memory ({total} MB)."
        )));
    }
    if total > 0 && max_mb * 2 > total * 3 / 2 {
        return Ok(Some(
            "Allocating most of your system RAM can cause instability.".to_string(),
        ));
    }
    Ok(None)
}

#[must_use]
pub fn mojang_os() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "osx"
    } else {
        "linux"
    }
}

#[must_use]
pub fn mojang_arch() -> &'static str {
    if cfg!(target_arch = "x86_64") {
        "x64"
    } else if cfg!(target_arch = "x86") {
        "x86"
    } else if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "x64"
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GpuInfo {
    pub name: String,
    pub dedicated: bool,
}

#[must_use]
pub fn is_dedicated_gpu_name(name: &str) -> bool {
    let n = name.to_lowercase();
    if n.contains("basic display")
        || n.contains("basicdisplay")
        || n.contains("vmware")
        || n.contains("virtualbox")
        || n.contains("hyper-v")
        || n.contains("parallels")
        || n.contains("virtio")
        || n.contains("remote")
    {
        return false;
    }
    if n.contains("nvidia") || n.contains("arc") {
        return true;
    }
    if n.contains("radeon") {
        return n.contains(" rx")
            || n.contains("rx ")
            || n.contains("rx-")
            || n.contains(" pro")
            || n.contains("vii")
            || n.contains("w6")
            || n.contains("w7");
    }
    false
}

static GPU_CACHE: std::sync::RwLock<Option<Vec<GpuInfo>>> = std::sync::RwLock::new(None);

pub async fn detect_gpus() -> Vec<GpuInfo> {
    if let Ok(guard) = GPU_CACHE.read() {
        if let Some(list) = guard.as_ref() {
            return list.clone();
        }
    }
    detect_gpus_force().await
}

pub async fn detect_gpus_force() -> Vec<GpuInfo> {
    #[cfg(target_os = "windows")]
    {
        let list = match query_windows_gpus().await {
            Ok(names) => names
                .into_iter()
                .map(|name| {
                    let dedicated = is_dedicated_gpu_name(&name);
                    GpuInfo { name, dedicated }
                })
                .collect(),
            Err(_) => Vec::new(),
        };
        if let Ok(mut guard) = GPU_CACHE.write() {
            *guard = Some(list.clone());
        }
        list
    }
    #[cfg(not(target_os = "windows"))]
    {
        Vec::new()
    }
}

#[cfg(not(target_os = "windows"))]
pub const SINGLE_INSTANCE_PORT: u16 = 41928;
#[cfg(not(target_os = "windows"))]
pub const SINGLE_INSTANCE_PORT_FALLBACK: u16 = 41929;

#[cfg(target_os = "windows")]
fn version_instance_ports(version: &str) -> [u16; 2] {
    let hash = version.bytes().fold(0_u32, |hash, byte| {
        hash.wrapping_mul(31).wrapping_add(u32::from(byte))
    });
    let first = 45000 + (hash % 9000) as u16 * 2;
    [first, first + 1]
}

#[cfg(target_os = "windows")]
fn is_current_launcher_title(title: &str) -> bool {
    title == format!("MONORYX v{}", env!("CARGO_PKG_VERSION"))
}

pub enum SingleInstanceStatus {
    Primary(std::net::TcpListener),
    AlreadyRunning,
    Standalone,
}

#[cfg(target_os = "windows")]
pub fn try_acquire_single_instance(packs: &[std::path::PathBuf]) -> SingleInstanceStatus {
    let ports = version_instance_ports(env!("CARGO_PKG_VERSION"));
    for port in ports {
        if crate::startup::forward_request(port, packs) {
            return SingleInstanceStatus::AlreadyRunning;
        }
    }
    if packs.is_empty() && !find_monoryx_windows(None).is_empty() {
        restore_any_running_monoryx_window();
        return SingleInstanceStatus::AlreadyRunning;
    }
    for port in ports {
        if let Ok(listener) = std::net::TcpListener::bind(("127.0.0.1", port)) {
            let _ = listener.set_nonblocking(true);
            return SingleInstanceStatus::Primary(listener);
        }
        if crate::startup::forward_request(port, packs) {
            return SingleInstanceStatus::AlreadyRunning;
        }
    }
    SingleInstanceStatus::Standalone
}

#[cfg(not(target_os = "windows"))]
pub fn try_acquire_single_instance(packs: &[std::path::PathBuf]) -> SingleInstanceStatus {
    let ports = [SINGLE_INSTANCE_PORT, SINGLE_INSTANCE_PORT_FALLBACK];
    for port in ports {
        if crate::startup::forward_request(port, packs) {
            return SingleInstanceStatus::AlreadyRunning;
        }
    }
    for port in ports {
        if let Ok(listener) = std::net::TcpListener::bind(("127.0.0.1", port)) {
            let _ = listener.set_nonblocking(true);
            return SingleInstanceStatus::Primary(listener);
        }
        if crate::startup::forward_request(port, packs) {
            return SingleInstanceStatus::AlreadyRunning;
        }
    }
    SingleInstanceStatus::Standalone
}

#[cfg(target_os = "windows")]
pub fn find_monoryx_windows(target_pid: Option<u32>) -> Vec<windows_sys::Win32::Foundation::HWND> {
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindow, GetWindowLongW, GetWindowTextW, GetWindowThreadProcessId,
        GWL_STYLE, GW_OWNER, WS_CAPTION,
    };

    struct SearchCtx {
        target_pid: Option<u32>,
        found: Vec<HWND>,
    }

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &mut *(lparam as *mut SearchCtx);
        let mut proc_id = 0u32;
        GetWindowThreadProcessId(hwnd, &mut proc_id);
        if let Some(target) = ctx.target_pid {
            if proc_id != target {
                return 1;
            }
        }
        let owner = GetWindow(hwnd, GW_OWNER);
        if owner.is_null() {
            let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
            if (style & WS_CAPTION) == WS_CAPTION {
                let mut title = [0u16; 64];
                let len = GetWindowTextW(hwnd, title.as_mut_ptr(), 64);
                if len > 0 {
                    let title_str = String::from_utf16_lossy(&title[..len as usize]);
                    if is_current_launcher_title(&title_str) {
                        ctx.found.push(hwnd);
                    }
                }
            }
        }
        1
    }

    let mut ctx = SearchCtx {
        target_pid,
        found: Vec::new(),
    };
    unsafe {
        EnumWindows(Some(enum_proc), &mut ctx as *mut _ as LPARAM);
    }
    ctx.found
}

#[cfg(target_os = "windows")]
pub fn show_window_for_current_process(show: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IsIconic, IsZoomed, SetForegroundWindow, ShowWindow, SW_HIDE, SW_MAXIMIZE, SW_RESTORE,
        SW_SHOW,
    };
    let hwnds = find_monoryx_windows(Some(std::process::id()));
    for hwnd in hwnds {
        unsafe {
            if show {
                if IsIconic(hwnd) != 0 {
                    ShowWindow(hwnd, SW_RESTORE);
                } else if IsZoomed(hwnd) != 0 {
                    ShowWindow(hwnd, SW_SHOW);
                    ShowWindow(hwnd, SW_MAXIMIZE);
                } else {
                    ShowWindow(hwnd, SW_SHOW);
                }
                SetForegroundWindow(hwnd);
                crate::ui::icon::reapply_windows_window_icon();
            } else {
                ShowWindow(hwnd, SW_HIDE);
            }
        }
    }
}

#[cfg(target_os = "windows")]
pub fn restore_any_running_monoryx_window() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IsIconic, IsZoomed, SetForegroundWindow, ShowWindow, SW_MAXIMIZE, SW_RESTORE, SW_SHOW,
    };
    let hwnds = find_monoryx_windows(None);
    for hwnd in hwnds {
        unsafe {
            if IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            } else if IsZoomed(hwnd) != 0 {
                ShowWindow(hwnd, SW_SHOW);
                ShowWindow(hwnd, SW_MAXIMIZE);
            } else {
                ShowWindow(hwnd, SW_SHOW);
            }
            SetForegroundWindow(hwnd);
        }
    }
}

#[cfg(target_os = "windows")]
pub fn ensure_window_positioned(start_maximized: bool, force_center: bool) {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, GetWindowRect, IsIconic, IsZoomed, SetForegroundWindow, SetWindowPos,
        ShowWindow, SystemParametersInfoW, SM_CXSCREEN, SM_CYSCREEN, SPI_GETWORKAREA,
        SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SW_MAXIMIZE, SW_RESTORE, SW_SHOW,
    };

    let hwnds = find_monoryx_windows(Some(std::process::id()));
    for hwnd in hwnds {
        unsafe {
            if start_maximized {
                if IsIconic(hwnd) != 0 {
                    ShowWindow(hwnd, SW_RESTORE);
                }
                if IsZoomed(hwnd) == 0 {
                    ShowWindow(hwnd, SW_MAXIMIZE);
                }
                SetForegroundWindow(hwnd);
                crate::ui::icon::reapply_windows_window_icon();
            } else {
                if IsZoomed(hwnd) != 0 || IsIconic(hwnd) != 0 {
                    ShowWindow(hwnd, SW_RESTORE);
                } else {
                    ShowWindow(hwnd, SW_SHOW);
                }

                let mut work_area = RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                };
                let has_work_area = SystemParametersInfoW(
                    SPI_GETWORKAREA,
                    0,
                    &mut work_area as *mut _ as *mut core::ffi::c_void,
                    0,
                ) != 0;

                let (wa_left, wa_top, wa_width, wa_height) = if has_work_area
                    && work_area.right > work_area.left
                    && work_area.bottom > work_area.top
                {
                    (
                        work_area.left,
                        work_area.top,
                        work_area.right - work_area.left,
                        work_area.bottom - work_area.top,
                    )
                } else {
                    let cx = GetSystemMetrics(SM_CXSCREEN);
                    let cy = GetSystemMetrics(SM_CYSCREEN);
                    (0, 0, cx.max(800), cy.max(600))
                };

                let mut win_rect = RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                };
                GetWindowRect(hwnd, &mut win_rect);
                let cur_w = (win_rect.right - win_rect.left).max(850);
                let cur_h = (win_rect.bottom - win_rect.top).max(560);

                let is_badly_positioned = force_center
                    || win_rect.left < wa_left
                    || win_rect.top < wa_top
                    || win_rect.left + 100 > wa_left + wa_width
                    || win_rect.top + 50 > wa_top + wa_height;

                if is_badly_positioned {
                    let new_x = (wa_left + (wa_width - cur_w) / 2).max(wa_left);
                    let new_y = (wa_top + (wa_height - cur_h) / 2).max(wa_top);
                    SetWindowPos(
                        hwnd,
                        0 as _,
                        new_x,
                        new_y,
                        0,
                        0,
                        SWP_NOZORDER | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                    );
                }
                SetForegroundWindow(hwnd);
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn show_window_for_current_process(_show: bool) {}

#[cfg(not(target_os = "windows"))]
pub fn restore_any_running_monoryx_window() {}

#[cfg(not(target_os = "windows"))]
pub fn ensure_window_positioned(_start_maximized: bool, _force_center: bool) {}

#[cfg(target_os = "windows")]
async fn query_windows_gpus() -> Result<Vec<String>, String> {
    let mut cmd = tokio::process::Command::new("powershell");
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        "Get-CimInstance Win32_VideoController | Select-Object -ExpandProperty Name",
    ])
    .stdin(std::process::Stdio::null())
    .stdout(std::process::Stdio::piped())
    .stderr(std::process::Stdio::null())
    .kill_on_drop(true);
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW);
    let child = cmd.spawn().map_err(|e| e.to_string())?;
    let output = tokio::time::timeout(std::time::Duration::from_secs(15), child.wait_with_output())
        .await
        .map_err(|_| "GPU detection timed out".to_string())?
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err("GPU detection failed".to_string());
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "windows")]
    #[test]
    fn startup_does_not_match_installed_older_version_or_explorer() {
        assert!(is_current_launcher_title(&format!(
            "MONORYX v{}",
            env!("CARGO_PKG_VERSION")
        )));
        assert!(!is_current_launcher_title("MONORYX v1.1.0 Beta"));
        assert!(!is_current_launcher_title(
            "MONORYX-v1.2.0-windows-x64 - File Explorer"
        ));
        let ports = version_instance_ports(env!("CARGO_PKG_VERSION"));
        assert!(!ports.contains(&41928));
        assert!(!ports.contains(&41929));
        assert_ne!(ports, version_instance_ports("1.1.0"));
    }

    #[test]
    fn dedicated_gpu_names() {
        assert!(is_dedicated_gpu_name("NVIDIA GeForce RTX 4060"));
        assert!(is_dedicated_gpu_name("NVIDIA Quadro P1000"));
        assert!(is_dedicated_gpu_name("Intel Arc A770 Graphics"));
        assert!(is_dedicated_gpu_name("AMD Radeon RX 7600"));
        assert!(is_dedicated_gpu_name("AMD Radeon Pro W6800"));
    }

    #[test]
    fn integrated_gpu_names() {
        assert!(!is_dedicated_gpu_name("Intel(R) UHD Graphics 630"));
        assert!(!is_dedicated_gpu_name("Intel(R) Iris(R) Xe Graphics"));
        assert!(!is_dedicated_gpu_name("AMD Radeon(TM) Graphics"));
        assert!(!is_dedicated_gpu_name("AMD Radeon Vega 8 Graphics"));
        assert!(!is_dedicated_gpu_name("Microsoft Basic Display Adapter"));
    }

    #[test]
    fn memory_validation() {
        assert!(validate_memory(512, 2048).is_ok());
        assert!(validate_memory(4096, 512).is_err());
        assert!(validate_memory(64, 512).is_err());
    }

    #[test]
    fn eco_mode_caps_a_custom_value_too() {
        assert_eq!(game_memory_limit_mb(3072, true, 3072, 2560), 2560);
        assert_eq!(game_memory_limit_mb(3072, false, 3072, 2560), 3072);
        assert_eq!(game_memory_limit_mb(4096, true, 3072, 2560), 2560);
        assert_eq!(game_memory_limit_mb(2048, true, 3072, 2560), 2048);
    }

    #[test]
    fn eco_mode_reports_when_it_is_the_limiting_factor() {
        assert!(eco_memory_limited(4096, true, 2560));
        assert!(!eco_memory_limited(2048, true, 2560));
        assert!(!eco_memory_limited(4096, false, 2560));
    }

    #[test]
    fn default_max_in_range() {
        let v = default_max_memory_mb();
        assert!((1024..=8192).contains(&v) || v == 2048);
    }

    #[test]
    fn default_boost_max_in_range() {
        let v = default_boost_max_memory_mb();
        assert!((1024..=2560).contains(&v) || v == 2048);
    }
}
