use crate::config::ThemeKind;
use crate::ui::theme::{apply_custom_accent, palette_for, Palette};
use std::path::Path;
use std::sync::Arc;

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
            if in_monogram_m(nx, ny) {
                let m_t = ((ny + 1.0) * 0.5).clamp(0.0, 1.0);
                r = accent_hi.r() as f32 * (1.0 - m_t) + accent.r() as f32 * m_t;
                g = accent_hi.g() as f32 * (1.0 - m_t) + accent.g() as f32 * m_t;
                b = accent_hi.b() as f32 * (1.0 - m_t) + accent.b() as f32 * m_t;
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

fn in_monogram_m(nx: f32, ny: f32) -> bool {
    if !(-0.92..=0.92).contains(&nx) || !(-0.88..=0.88).contains(&ny) {
        return false;
    }
    let left_bar = (-0.92..=-0.52).contains(&nx);
    let right_bar = (0.52..=0.92).contains(&nx);
    let diag_l = (-0.64..=0.12).contains(&nx) && {
        let center_y = -0.78 + (nx + 0.64) * 1.48;
        (ny - center_y).abs() <= 0.24 && ny <= 0.26
    };
    let diag_r = (-0.12..=0.64).contains(&nx) && {
        let center_y = -0.78 + (0.64 - nx) * 1.48;
        (ny - center_y).abs() <= 0.24 && ny <= 0.26
    };
    left_bar || right_bar || diag_l || diag_r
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
    ctx.data_mut(|data| data.insert_temp(id, key));

    let window_icon = render_window_icon(theme, custom_accent);
    ctx.send_viewport_cmd(egui::ViewportCommand::Icon(Some(Arc::new(window_icon))));

    #[cfg(target_os = "windows")]
    {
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
        let _ = data_root;
    }
}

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
}
