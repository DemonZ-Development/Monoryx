use crate::config::ThemeKind;
use crate::ui::theme::{apply_custom_accent, palette_for, Palette};
use std::path::Path;

#[must_use]
pub fn render_rgba(p: Palette, size: u32) -> Vec<u8> {
    let mut pixels = vec![0u8; (size * size * 4) as usize];
    let s = size as f32;
    let half = s * 0.5;
    let outer_r = s * 0.46;
    let corner_r = s * 0.22;
    let border_w = (s * 0.055).max(1.5);

    let bg_top = p.elevated;
    let bg_bot = p.bg;
    let accent = p.accent;
    let accent_hi = p.accent_hover;

    let mut flake_segments: Vec<((f32, f32), (f32, f32))> = Vec::new();
    for k in 0..6 {
        let ang = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::PI / 3.0;
        let dir = (ang.cos(), ang.sin());
        flake_segments.push(((0.0, 0.0), (dir.0 * 0.95, dir.1 * 0.95)));
        for (t, blen) in [(0.34_f32, 0.34_f32), (0.55, 0.27), (0.74, 0.18)] {
            let base = (dir.0 * 0.95 * t, dir.1 * 0.95 * t);
            for side in [-1.0_f32, 1.0] {
                let bang = ang + side * 0.73;
                flake_segments.push((
                    base,
                    (
                        base.0 + blen * 0.95 * bang.cos(),
                        base.1 + blen * 0.95 * bang.sin(),
                    ),
                ));
            }
        }
    }

    for y in 0..size {
        for x in 0..size {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let dx = (px - half).abs();
            let dy = (py - half).abs();

            let qx = (dx - (outer_r - corner_r)).max(0.0);
            let qy = (dy - (outer_r - corner_r)).max(0.0);
            let sdf = (qx * qx + qy * qy).sqrt()
                + (dx - (outer_r - corner_r))
                    .max(dy - (outer_r - corner_r))
                    .min(0.0)
                - corner_r;

            let alpha_cov = (0.7 - sdf).clamp(0.0, 1.0);
            if alpha_cov <= 0.0 {
                continue;
            }

            let t_y = (py / s).clamp(0.0, 1.0);
            let mut r = bg_top.r() as f32 * (1.0 - t_y) + bg_bot.r() as f32 * t_y;
            let mut g = bg_top.g() as f32 * (1.0 - t_y) + bg_bot.g() as f32 * t_y;
            let mut b = bg_top.b() as f32 * (1.0 - t_y) + bg_bot.b() as f32 * t_y;

            let gx = (px - s * 0.30) / s;
            let gy = (py - s * 0.24) / s;
            let glow = (1.0 - (gx * gx + gy * gy).sqrt() * 1.65).clamp(0.0, 1.0) * 0.24;
            r = r * (1.0 - glow) + accent.r() as f32 * glow;
            g = g * (1.0 - glow) + accent.g() as f32 * glow;
            b = b * (1.0 - glow) + accent.b() as f32 * glow;

            if sdf > -border_w {
                let edge_t = ((sdf + border_w) / border_w).clamp(0.0, 1.0);
                let rim = 0.85 * edge_t;
                r = r * (1.0 - rim) + accent.r() as f32 * rim;
                g = g * (1.0 - rim) + accent.g() as f32 * rim;
                b = b * (1.0 - rim) + accent.b() as f32 * rim;
            }

            let nx = (px - half) / (s * 0.32);
            let ny = (py - half) / (s * 0.32);
            let mut flake_d = f32::INFINITY;
            for &((ax, ay), (bx, by)) in &flake_segments {
                let vx = bx - ax;
                let vy = by - ay;
                let seg_len2 = (vx * vx + vy * vy).max(1e-6);
                let t = (((nx - ax) * vx + (ny - ay) * vy) / seg_len2).clamp(0.0, 1.0);
                let dx = ax + vx * t - nx;
                let dy = ay + vy * t - ny;
                flake_d = flake_d.min((dx * dx + dy * dy).sqrt());
            }
            let smooth = |edge0: f32, edge1: f32, x: f32| {
                let t = ((edge0 - x) / (edge0 - edge1)).clamp(0.0, 1.0);
                t * t * (3.0 - 2.0 * t)
            };
            let deep_mask = smooth(0.115, 0.055, flake_d);
            if deep_mask > 0.001 {
                r = r * (1.0 - deep_mask) + accent.r() as f32 * deep_mask;
                g = g * (1.0 - deep_mask) + accent.g() as f32 * deep_mask;
                b = b * (1.0 - deep_mask) + accent.b() as f32 * deep_mask;
            }
            let center_d = (nx * nx + ny * ny).sqrt();
            let core_mask = smooth(0.075, 0.028, flake_d).max(smooth(0.20, 0.15, center_d));
            if core_mask > 0.001 {
                r = r * (1.0 - core_mask) + accent_hi.r() as f32 * core_mask;
                g = g * (1.0 - core_mask) + accent_hi.g() as f32 * core_mask;
                b = b * (1.0 - core_mask) + accent_hi.b() as f32 * core_mask;
            }

            let idx = ((y * size + x) * 4) as usize;
            pixels[idx] = r.round().clamp(0.0, 255.0) as u8;
            pixels[idx + 1] = g.round().clamp(0.0, 255.0) as u8;
            pixels[idx + 2] = b.round().clamp(0.0, 255.0) as u8;
            pixels[idx + 3] = (alpha_cov * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }
    pixels
}

#[must_use]
pub fn render_window_icon(theme: ThemeKind, custom_accent: Option<[u8; 3]>) -> egui::IconData {
    let p = apply_custom_accent(palette_for(theme), custom_accent);
    let size = 64u32;
    egui::IconData {
        rgba: render_rgba(p, size),
        width: size,
        height: size,
    }
}

pub fn build_ico_bytes(
    theme: ThemeKind,
    custom_accent: Option<[u8; 3]>,
) -> Result<Vec<u8>, String> {
    let p = apply_custom_accent(palette_for(theme), custom_accent);
    let sizes = [32u32, 64u32, 128u32];
    let mut frames: Vec<(u32, Vec<u8>)> = Vec::with_capacity(sizes.len());
    for size in sizes {
        let rgba = render_rgba(p, size);
        let img = image::RgbaImage::from_raw(size, size, rgba)
            .ok_or_else(|| "Could not create icon frame".to_string())?;
        let mut cursor = std::io::Cursor::new(Vec::new());
        img.write_to(&mut cursor, image::ImageFormat::Png)
            .map_err(|e| e.to_string())?;
        frames.push((size, cursor.into_inner()));
    }

    let count = frames.len() as u16;
    let mut ico = Vec::new();
    ico.extend_from_slice(&0u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&count.to_le_bytes());

    let mut offset = 6u32 + u32::from(count) * 16;
    for (size, png) in &frames {
        let dim = if *size >= 256 { 0u8 } else { *size as u8 };
        ico.push(dim);
        ico.push(dim);
        ico.push(0);
        ico.push(0);
        ico.extend_from_slice(&1u16.to_le_bytes());
        ico.extend_from_slice(&32u16.to_le_bytes());
        ico.extend_from_slice(&(png.len() as u32).to_le_bytes());
        ico.extend_from_slice(&offset.to_le_bytes());
        offset += png.len() as u32;
    }
    for (_, png) in frames {
        ico.extend_from_slice(&png);
    }
    Ok(ico)
}

pub fn sync_theme_icon(
    ctx: &egui::Context,
    theme: ThemeKind,
    custom_accent: Option<[u8; 3]>,
    data_root: &Path,
) {
    let id = egui::Id::new("applied-theme-icon-key");
    let key = (theme, custom_accent);
    let already = ctx.data(|data| data.get_temp::<(ThemeKind, Option<[u8; 3]>)>(id) == Some(key));
    if already {
        return;
    }

    #[cfg(target_os = "windows")]
    {
        if !apply_windows_window_icon(theme, custom_accent) {
            return;
        }
        ctx.data_mut(|data| data.insert_temp(id, key));
        if data_root.as_os_str().is_empty() {
            return;
        }
        let root = data_root.to_path_buf();
        std::thread::Builder::new()
            .name("monoryx-icon-sync".to_string())
            .spawn(move || {
                let _ = write_and_apply_windows_shortcut_icon(theme, custom_accent, &root);
            })
            .ok();
    }
    #[cfg(not(target_os = "windows"))]
    {
        ctx.data_mut(|data| data.insert_temp(id, key));
        let window_icon = render_window_icon(theme, custom_accent);
        ctx.send_viewport_cmd(egui::ViewportCommand::Icon(Some(std::sync::Arc::new(
            window_icon,
        ))));
        let _ = data_root;
    }
}

#[cfg(target_os = "windows")]
static ACTIVE_WINDOWS_ICONS: std::sync::Mutex<Option<(isize, isize)>> = std::sync::Mutex::new(None);

#[cfg(target_os = "windows")]
fn create_windows_hicon(
    theme: ThemeKind,
    custom_accent: Option<[u8; 3]>,
    size: u32,
) -> Option<windows_sys::Win32::UI::WindowsAndMessaging::HICON> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{CreateIconFromResourceEx, LR_DEFAULTCOLOR};
    let p = apply_custom_accent(palette_for(theme), custom_accent);
    let rgba = render_rgba(p, size);
    let img = image::RgbaImage::from_raw(size, size, rgba)?;
    let mut png_bytes = Vec::new();
    img.write_to(
        &mut std::io::Cursor::new(&mut png_bytes),
        image::ImageFormat::Png,
    )
    .ok()?;
    let handle = unsafe {
        CreateIconFromResourceEx(
            png_bytes.as_ptr(),
            png_bytes.len() as u32,
            1,
            0x0003_0000,
            size as i32,
            size as i32,
            LR_DEFAULTCOLOR,
        )
    };
    if handle.is_null() {
        None
    } else {
        Some(handle)
    }
}

#[cfg(target_os = "windows")]
fn apply_hicons_to_hwnds(hwnds: &[windows_sys::Win32::Foundation::HWND], big: isize, small: isize) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SendMessageW, ICON_BIG, ICON_SMALL, WM_SETICON,
    };
    for &hwnd in hwnds {
        unsafe {
            SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, big);
            SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, small);
            #[cfg(target_pointer_width = "64")]
            {
                use windows_sys::Win32::UI::WindowsAndMessaging::{
                    SetClassLongPtrW, GCLP_HICON, GCLP_HICONSM,
                };
                SetClassLongPtrW(hwnd, GCLP_HICON, big);
                SetClassLongPtrW(hwnd, GCLP_HICONSM, small);
            }
        }
    }
}

#[cfg(target_os = "windows")]
pub fn apply_windows_window_icon(theme: ThemeKind, custom_accent: Option<[u8; 3]>) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DestroyIcon, GetSystemMetrics, HICON, SM_CXICON, SM_CXSMICON,
    };
    let hwnds = crate::utils::system::find_monoryx_windows(Some(std::process::id()));
    if hwnds.is_empty() {
        return false;
    }
    let big_size = unsafe { GetSystemMetrics(SM_CXICON) }.clamp(32, 128) as u32;
    let small_size = unsafe { GetSystemMetrics(SM_CXSMICON) }.clamp(16, 64) as u32;
    let Some(big_handle) = create_windows_hicon(theme, custom_accent, big_size) else {
        return false;
    };
    let Some(small_handle) = create_windows_hicon(theme, custom_accent, small_size) else {
        unsafe {
            DestroyIcon(big_handle);
        }
        return false;
    };
    let big = big_handle as isize;
    let small = small_handle as isize;
    apply_hicons_to_hwnds(&hwnds, big, small);
    let previous = match ACTIVE_WINDOWS_ICONS.lock() {
        Ok(mut slot) => slot.replace((big, small)),
        Err(_) => None,
    };
    if let Some((old_big, old_small)) = previous {
        unsafe {
            if old_big != 0 {
                DestroyIcon(old_big as HICON);
            }
            if old_small != 0 {
                DestroyIcon(old_small as HICON);
            }
        }
    }
    true
}

#[cfg(target_os = "windows")]
pub fn reapply_windows_window_icon() {
    let icons = match ACTIVE_WINDOWS_ICONS.lock() {
        Ok(slot) => *slot,
        Err(_) => None,
    };
    let Some((big, small)) = icons else {
        return;
    };
    let hwnds = crate::utils::system::find_monoryx_windows(Some(std::process::id()));
    if !hwnds.is_empty() {
        apply_hicons_to_hwnds(&hwnds, big, small);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn reapply_windows_window_icon() {}

#[cfg(target_os = "windows")]
fn write_and_apply_windows_shortcut_icon(
    theme: ThemeKind,
    custom_accent: Option<[u8; 3]>,
    data_root: &Path,
) -> Result<(), String> {
    let ico_bytes = build_ico_bytes(theme, custom_accent)?;
    let _ = std::fs::create_dir_all(data_root);
    let ico_path = data_root.join("theme-icon.ico");
    crate::utils::fs::atomic_write(&ico_path, &ico_bytes).map_err(|e| e.to_string())?;
    let ico_str = ico_path.display().to_string().replace('\'', "''");
    let script = format!(
        "$ico = '{ico_str},0'; \
         $ws = New-Object -ComObject WScript.Shell; \
         $dirs = @(\
             [Environment]::GetFolderPath('Desktop'), \
             (Join-Path $env:APPDATA 'Microsoft\\Windows\\Start Menu\\Programs'), \
             (Join-Path $env:APPDATA 'Microsoft\\Windows\\Start Menu\\Programs\\MONORYX')\
         ); \
         $changed = $false; \
         foreach ($d in $dirs) {{ \
             if (-not (Test-Path $d)) {{ continue }}; \
             foreach ($lnk in Get-ChildItem -Path $d -Filter '*MONORYX*.lnk' -ErrorAction SilentlyContinue) {{ \
                 try {{ \
                     $sc = $ws.CreateShortcut($lnk.FullName); \
                      if ([string]::IsNullOrWhiteSpace($sc.TargetPath)) {{ continue }}; \
                      if (-not (Test-Path $sc.TargetPath)) {{ continue }}; \
                     if ($sc.IconLocation -ne $ico) {{ \
                         $sc.IconLocation = $ico; \
                         $sc.Save(); \
                         $changed = $true; \
                     }} \
                 }} catch {{}} \
             }} \
         }}; \
         if ($changed) {{ \
             Add-Type -Namespace Win32 -Name ShellRefresh -MemberDefinition '[DllImport(\"shell32.dll\")] public static extern void SHChangeNotify(int wEventId, uint uFlags, IntPtr dwItem1, IntPtr dwItem2);'; \
             [Win32.ShellRefresh]::SHChangeNotify(0x08000000, 0x0000, [IntPtr]::Zero, [IntPtr]::Zero); \
         }}"
    );
    use std::os::windows::process::CommandExt as _;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let _ = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &script,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_valid_ico_and_distinct_theme_icons() {
        let aether = build_ico_bytes(ThemeKind::Aether, None).unwrap();
        let paper = build_ico_bytes(ThemeKind::PaperLight, None).unwrap();
        assert_eq!(&aether[0..4], &[0, 0, 1, 0]);
        assert_eq!(u16::from_le_bytes([aether[4], aether[5]]), 3);
        assert_ne!(aether, paper);

        let icon = render_window_icon(ThemeKind::Emerald, None);
        assert_eq!(icon.width, 64);
        assert_eq!(icon.height, 64);
        assert_eq!(icon.rgba.len(), 64 * 64 * 4);
    }

    fn icon_pixel(rgba: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * width + x) * 4) as usize;
        [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
    }

    #[test]
    fn snowflake_arms_render_in_theme_accent() {
        let frosted = render_window_icon(ThemeKind::Christmas, None);
        let arm = icon_pixel(&frosted.rgba, 64, 32, 18);
        assert!(arm[2] > 180 && arm[2] > arm[0] + 40, "{arm:?}");
        let tile = icon_pixel(&frosted.rgba, 64, 8, 32);
        assert!(tile[2] < 140, "{tile:?}");
        let spooky = render_window_icon(ThemeKind::Halloween, None);
        let arm = icon_pixel(&spooky.rgba, 64, 32, 18);
        assert!(arm[0] > 200 && arm[2] < 140, "{arm:?}");
    }
}
