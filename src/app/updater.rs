use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowsUpdateKind {
    Binary,
    Installer,
}

pub fn windows_update_kind(filename: &str) -> Option<WindowsUpdateKind> {
    let name = filename.to_ascii_lowercase();
    if name == "monoryx-update.exe" || name == "monoryx.exe" {
        Some(WindowsUpdateKind::Binary)
    } else if name
        .strip_prefix("monoryx-setup-")
        .and_then(|suffix| suffix.strip_suffix(".exe"))
        .is_some_and(|version| semver::Version::parse(version).is_ok())
    {
        Some(WindowsUpdateKind::Installer)
    } else {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinuxAssetKind {
    Deb,
    Rpm,
    Pkg,
    TarGz,
    Binary,
}

#[must_use]
pub fn detect_linux_arch() -> &'static str {
    match std::env::consts::ARCH {
        "aarch64" => "arm64",
        _ => "x64",
    }
}

#[cfg(target_os = "linux")]
#[must_use]
pub fn detect_linux_distro() -> Option<String> {
    let raw = std::fs::read_to_string("/etc/os-release").ok()?;
    for line in raw.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("ID=") {
            let id = rest
                .trim()
                .trim_matches('"')
                .trim_matches('\'')
                .to_ascii_lowercase();
            if !id.is_empty() {
                return Some(id);
            }
        }
    }
    None
}

#[cfg(not(target_os = "linux"))]
#[must_use]
pub fn detect_linux_distro() -> Option<String> {
    None
}

pub fn linux_update_kind(filename: &str, version: &str) -> Option<LinuxAssetKind> {
    let name = filename.to_ascii_lowercase();
    if name == "monoryx" || name == "monoryx-update" {
        return Some(LinuxAssetKind::Binary);
    }
    for arch in ["x64", "arm64"] {
        let deb = format!("monoryx-v{version}-linux-{arch}.deb");
        let rpm = format!("monoryx-v{version}-linux-{arch}.rpm");
        let pkg = format!("monoryx-v{version}-linux-{arch}.pkg.tar.zst");
        let targz = format!("monoryx-v{version}-linux-{arch}.tar.gz");
        if name == deb {
            return Some(LinuxAssetKind::Deb);
        }
        if name == rpm {
            return Some(LinuxAssetKind::Rpm);
        }
        if name == pkg {
            return Some(LinuxAssetKind::Pkg);
        }
        if name == targz {
            return Some(LinuxAssetKind::TarGz);
        }
    }
    None
}

#[cfg(any(target_os = "linux", test))]
fn linux_update_kind_any(filename: &str) -> Option<LinuxAssetKind> {
    let name = filename.to_ascii_lowercase();
    if name == "monoryx" || name == "monoryx-update" {
        return Some(LinuxAssetKind::Binary);
    }
    let rest = name.strip_prefix("monoryx-v")?;
    for (suffix, kind) in [
        ("-linux-x64.deb", LinuxAssetKind::Deb),
        ("-linux-arm64.deb", LinuxAssetKind::Deb),
        ("-linux-x64.rpm", LinuxAssetKind::Rpm),
        ("-linux-arm64.rpm", LinuxAssetKind::Rpm),
        ("-linux-x64.pkg.tar.zst", LinuxAssetKind::Pkg),
        ("-linux-arm64.pkg.tar.zst", LinuxAssetKind::Pkg),
        ("-linux-x64.tar.gz", LinuxAssetKind::TarGz),
        ("-linux-arm64.tar.gz", LinuxAssetKind::TarGz),
    ] {
        if let Some(ver) = rest.strip_suffix(suffix) {
            if semver::Version::parse(ver).is_ok() {
                return Some(kind);
            }
        }
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinuxInstallMethod {
    Deb,
    Rpm,
    Pacman,
    AppImage,
    Portable,
}

#[must_use]
pub const fn linux_method_from_probes(
    appimage: bool,
    deb: bool,
    rpm: bool,
    pacman: bool,
) -> LinuxInstallMethod {
    if appimage {
        LinuxInstallMethod::AppImage
    } else if deb {
        LinuxInstallMethod::Deb
    } else if rpm {
        LinuxInstallMethod::Rpm
    } else if pacman {
        LinuxInstallMethod::Pacman
    } else {
        LinuxInstallMethod::Portable
    }
}

#[must_use]
pub const fn linux_format_for_method(method: LinuxInstallMethod) -> &'static str {
    match method {
        LinuxInstallMethod::Deb => "deb",
        LinuxInstallMethod::Rpm => "rpm",
        LinuxInstallMethod::Pacman => "pkg",
        LinuxInstallMethod::AppImage => "appimage",
        LinuxInstallMethod::Portable => "tar.gz",
    }
}

#[must_use]
pub const fn linux_kind_for_method(method: LinuxInstallMethod) -> Option<LinuxAssetKind> {
    match method {
        LinuxInstallMethod::Deb => Some(LinuxAssetKind::Deb),
        LinuxInstallMethod::Rpm => Some(LinuxAssetKind::Rpm),
        LinuxInstallMethod::Pacman => Some(LinuxAssetKind::Pkg),
        LinuxInstallMethod::Portable => Some(LinuxAssetKind::TarGz),
        LinuxInstallMethod::AppImage => None,
    }
}

#[cfg(target_os = "linux")]
fn linux_package_probe(program: &str, args: &[&str]) -> bool {
    std::process::Command::new(program)
        .args(args)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

#[must_use]
#[cfg(target_os = "linux")]
pub fn detect_linux_install_method() -> LinuxInstallMethod {
    let appimage = std::env::var_os("APPIMAGE").is_some_and(|v| !v.is_empty());
    let deb = linux_package_probe("dpkg-query", &["-s", "monoryx"]);
    let rpm = linux_package_probe("rpm", &["-q", "monoryx"]);
    let pacman = linux_package_probe("pacman", &["-Q", "monoryx"]);
    linux_method_from_probes(appimage, deb, rpm, pacman)
}

#[must_use]
#[cfg(not(target_os = "linux"))]
pub fn detect_linux_install_method() -> LinuxInstallMethod {
    LinuxInstallMethod::Portable
}

#[must_use]
pub fn update_header_matches(filename: &str, header: &[u8]) -> bool {
    let name = filename.to_ascii_lowercase();
    if name.ends_with(".exe") {
        return header.starts_with(b"MZ");
    }
    if name.ends_with(".deb") {
        return header.starts_with(b"!<arch>");
    }
    if name.ends_with(".rpm") {
        return header.starts_with(&[0xed, 0xab, 0xee, 0xdb]);
    }
    if name.ends_with(".pkg.tar.zst") {
        return header.starts_with(&[0x28, 0xb5, 0x2f, 0xfd]);
    }
    if name.ends_with(".tar.gz") {
        return header.starts_with(&[0x1f, 0x8b]);
    }
    if name.ends_with(".dmg") {
        return header.len() >= 4;
    }
    header.starts_with(&[0x7f, b'E', b'L', b'F'])
        || header.starts_with(&[0xfe, 0xed, 0xfa, 0xcf])
        || header.starts_with(&[0xcf, 0xfa, 0xed, 0xfe])
        || header.starts_with(&[0xca, 0xfe, 0xba, 0xbe])
}

pub fn validated_platform_filename(
    url: &str,
    version: &str,
    platform: &str,
) -> Result<String, String> {
    validated_update_filename_inner(url, version, platform)
}

pub fn validated_update_filename(url: &str, version: &str) -> Result<String, String> {
    validated_update_filename_inner(url, version, "windows")
}

fn validated_update_filename_inner(
    url: &str,
    version: &str,
    platform: &str,
) -> Result<String, String> {
    let parsed = url::Url::parse(url).map_err(|_| "Invalid update URL.".to_string())?;
    let segments: Vec<_> = parsed
        .path_segments()
        .ok_or("Invalid update URL.")?
        .collect();
    let expected_version =
        semver::Version::parse(version).map_err(|_| "Invalid update version.".to_string())?;
    if parsed.scheme() != "https"
        || parsed.port().is_some()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.query().is_some()
        || parsed.fragment().is_some()
    {
        return Err("Invalid update asset URL.".into());
    }
    let filename = match parsed.host_str() {
        Some("demonz.org") if segments.len() == 3 && segments[..2] == ["api", "downloads"] => {
            segments[2]
        }
        Some("github.com")
            if segments.len() == 6
                && segments[0].eq_ignore_ascii_case("DemonZ-Development")
                && segments[1].eq_ignore_ascii_case("Monoryx")
                && segments[2..4] == ["releases", "download"]
                && semver::Version::parse(segments[4].strip_prefix('v').unwrap_or(segments[4]))
                    .ok()
                    .as_ref()
                    == Some(&expected_version) =>
        {
            segments[5]
        }
        _ => return Err("Update asset URL does not match an official MONORYX release.".into()),
    };
    crate::utils::fs::safe_file_name(filename).map_err(|e| e.user_message())?;
    #[cfg(target_os = "linux")]
    let target_arch = detect_linux_arch();
    #[cfg(not(target_os = "linux"))]
    let target_arch = "x64";
    match platform {
        "windows" => {
            let kind = windows_update_kind(filename).ok_or("Unsupported update asset.")?;
            if kind == WindowsUpdateKind::Installer
                && !filename.eq_ignore_ascii_case(&format!("MONORYX-Setup-{expected_version}.exe"))
            {
                return Err("Update installer version does not match the release.".into());
            }
        }
        "linux" => {
            let kind = linux_update_kind(filename, &expected_version.to_string())
                .ok_or("Unsupported update asset.")?;
            if matches!(
                kind,
                LinuxAssetKind::Deb
                    | LinuxAssetKind::Rpm
                    | LinuxAssetKind::Pkg
                    | LinuxAssetKind::TarGz
            ) {
                let lower = filename.to_ascii_lowercase();
                let expected_arch_tag = format!("-linux-{target_arch}.");
                if !lower.contains(&expected_arch_tag) {
                    return Err("Update package architecture does not match this system.".into());
                }
            }
        }
        "mac" => {
            let lower = filename.to_ascii_lowercase();
            let dmg = format!("monoryx-v{expected_version}-macos-arm64.dmg");
            let dmg_x64 = format!("monoryx-v{expected_version}-macos-x64.dmg");
            if lower != "monoryx" && lower != dmg && lower != dmg_x64 && lower != "monoryx-update" {
                return Err("Unsupported update asset.".into());
            }
        }
        _ => return Err("Unsupported update platform.".into()),
    }
    Ok(filename.to_string())
}

pub fn parse_sha256(text: &str, filename: &str, allow_bare: bool) -> Option<String> {
    let mut matching = None;
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let mut fields = line.split_whitespace();
        let hash = fields.next()?;
        let name = fields.next();
        if fields.next().is_some() {
            continue;
        }
        if name
            .map(|name| name.trim_start_matches('*') == filename)
            .unwrap_or(allow_bare)
            && hash.len() == 64
            && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            if matching.is_some() {
                return None;
            }
            matching = Some(hash.to_ascii_lowercase());
        }
    }
    matching
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LauncherUpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub release_notes: String,
    pub html_url: String,
    pub download_url: Option<String>,
    pub download_asset: Option<LauncherUpdateAsset>,
    pub published_at: Option<String>,
    pub has_update: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LauncherUpdateAsset {
    pub direct_url: String,
    pub file_name: String,
    pub file_size: Option<u64>,
    pub sha256: Option<String>,
}

#[derive(Debug, Deserialize)]
struct UpdateResponse {
    project: UpdateProject,
    latest_version: String,
    platform: Option<String>,
    release: Option<UpdateRelease>,
    download: Option<UpdateDownload>,
    changelog: Option<UpdateChangelog>,
}

#[derive(Debug, Deserialize)]
struct UpdateProject {
    slug: String,
}

#[derive(Debug, Deserialize)]
struct UpdateRelease {
    version: String,
    released_at: Option<String>,
}

#[derive(Debug, Deserialize)]
struct UpdateDownload {
    direct_url: Option<String>,
    file_name: Option<String>,
    file_size: Option<u64>,
    checksum: Option<String>,
    hash_algorithm: Option<String>,
}

#[derive(Debug, Deserialize)]
struct UpdateChangelog {
    latest: Option<UpdateNotes>,
}

#[derive(Debug, Deserialize)]
struct UpdateNotes {
    version: String,
    notes: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FilesResponse {
    slug: String,
    files: Vec<ReleaseFile>,
}

#[derive(Debug, Deserialize)]
struct ReleaseFile {
    platform: String,
    version: String,
    download_url: String,
    file_name: Option<String>,
    file_size: Option<u64>,
    checksum: Option<String>,
    hash_algorithm: Option<String>,
}

fn release_version(value: &str) -> Result<semver::Version, String> {
    semver::Version::parse(value.trim().strip_prefix('v').unwrap_or(value.trim()))
        .map_err(|_| format!("Invalid update version '{value}'."))
}

fn api_sha256(value: Option<&str>, algorithm: Option<&str>) -> Result<Option<String>, String> {
    let Some(value) = value.filter(|value| !value.trim().is_empty()) else {
        return Ok(None);
    };
    if algorithm.is_some_and(|algorithm| {
        !algorithm.eq_ignore_ascii_case("sha256") && !algorithm.eq_ignore_ascii_case("sha-256")
    }) {
        return Err("The update server published an unsupported checksum algorithm.".into());
    }
    parse_sha256(value.trim(), "", true)
        .filter(|_| !value.trim().contains(char::is_whitespace))
        .map(Some)
        .ok_or_else(|| "The update server published an invalid SHA-256 checksum.".into())
}

pub fn expected_download_url(platform: &str, version: &semver::Version) -> String {
    if platform == "linux" {
        download_url_for(
            platform,
            version,
            Some(linux_format_for_method(detect_linux_install_method())),
        )
    } else {
        download_url_for(platform, version, None)
    }
}

fn download_url_for(platform: &str, version: &semver::Version, format: Option<&str>) -> String {
    let mut url = url::Url::parse(crate::utils::links::DOWNLOAD_API_URL).unwrap();
    {
        let mut pairs = url.query_pairs_mut();
        pairs
            .append_pair("platform", platform)
            .append_pair("version", &version.to_string());
        if let Some(format) = format {
            pairs.append_pair("format", format);
        }
    }
    url.into()
}

fn is_linux_installer_script(filename: &str) -> bool {
    filename.eq_ignore_ascii_case("monoryx-installer-linux.sh")
}

fn validated_official_release_filename(url: &str, version: &str) -> Result<String, String> {
    let parsed = url::Url::parse(url).map_err(|_| "Invalid update URL.".to_string())?;
    let segments: Vec<_> = parsed
        .path_segments()
        .ok_or("Invalid update URL.")?
        .collect();
    let expected_version =
        semver::Version::parse(version).map_err(|_| "Invalid update version.".to_string())?;
    if parsed.scheme() != "https"
        || parsed.port().is_some()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.query().is_some()
        || parsed.fragment().is_some()
    {
        return Err("Invalid update asset URL.".into());
    }
    let filename = match parsed.host_str() {
        Some("demonz.org") if segments.len() == 3 && segments[..2] == ["api", "downloads"] => {
            segments[2]
        }
        Some("github.com")
            if segments.len() == 6
                && segments[0].eq_ignore_ascii_case("DemonZ-Development")
                && segments[1].eq_ignore_ascii_case("Monoryx")
                && segments[2..4] == ["releases", "download"]
                && semver::Version::parse(segments[4].strip_prefix('v').unwrap_or(segments[4]))
                    .ok()
                    .as_ref()
                    == Some(&expected_version) =>
        {
            segments[5]
        }
        _ => return Err("Update asset URL does not match an official MONORYX release.".into()),
    };
    crate::utils::fs::safe_file_name(filename).map_err(|e| e.user_message())?;
    Ok(filename.to_string())
}

#[cfg(test)]
fn update_info(
    response: UpdateResponse,
    current: &str,
    platform: &str,
) -> Result<LauncherUpdateInfo, String> {
    update_info_with_method(response, current, platform, detect_linux_install_method())
}

fn update_info_with_method(
    response: UpdateResponse,
    current: &str,
    platform: &str,
    linux_method: LinuxInstallMethod,
) -> Result<LauncherUpdateInfo, String> {
    if response.project.slug != "monoryx" {
        return Err("The update server returned a different project's metadata.".into());
    }
    if response
        .platform
        .as_deref()
        .is_some_and(|returned| returned != platform)
    {
        return Err("The update server returned metadata for a different platform.".into());
    }
    let current_version = release_version(current)?;
    let latest_version = release_version(&response.latest_version)?;
    let has_update = latest_version.cmp_precedence(&current_version).is_gt()
        && (!current_version.pre.is_empty() || latest_version.pre.is_empty());
    let mut info = LauncherUpdateInfo {
        current_version: current_version.to_string(),
        latest_version: current_version.to_string(),
        release_notes: "You are running the latest version of MONORYX.".into(),
        html_url: crate::utils::links::PROJECT_URL.into(),
        download_url: None,
        download_asset: None,
        published_at: None,
        has_update,
    };
    if !has_update {
        return Ok(info);
    }
    if let Some(release) = response.release {
        if release_version(&release.version)? != latest_version {
            return Err("Update release metadata does not match the advertised version.".into());
        }
        info.published_at = release.released_at;
    }
    info.latest_version = latest_version.to_string();
    info.release_notes = response
        .changelog
        .and_then(|changelog| changelog.latest)
        .filter(|notes| release_version(&notes.version).ok().as_ref() == Some(&latest_version))
        .and_then(|notes| notes.notes)
        .unwrap_or_else(|| "No release notes provided for this update.".into());
    if platform == "mac" {
        info.download_url = Some(crate::utils::links::PROJECT_URL.into());
    } else if let Some(download) = response.download {
        if let (Some(direct_url), Some(file_name)) = (download.direct_url, download.file_name) {
            if platform == "linux" && is_linux_installer_script(&file_name) {
                if validated_official_release_filename(&direct_url, &info.latest_version)?
                    != file_name
                {
                    return Err("Update filename does not match its release asset URL.".into());
                }
                info.download_url = Some(crate::utils::links::PROJECT_URL.into());
            } else {
                if validated_platform_filename(&direct_url, &info.latest_version, platform)?
                    != file_name
                {
                    return Err("Update filename does not match its release asset URL.".into());
                }
                let sha256 = api_sha256(
                    download.checksum.as_deref(),
                    download.hash_algorithm.as_deref(),
                )?;
                let matches_method = platform != "linux"
                    || linux_update_kind(&file_name, &info.latest_version)
                        == linux_kind_for_method(linux_method);
                if matches_method {
                    let format = if platform == "linux" {
                        Some(linux_format_for_method(linux_method))
                    } else {
                        None
                    };
                    info.download_url = Some(download_url_for(platform, &latest_version, format));
                    info.download_asset = Some(LauncherUpdateAsset {
                        direct_url,
                        file_name,
                        file_size: download.file_size,
                        sha256,
                    });
                } else {
                    info.download_url = Some(crate::utils::links::PROJECT_URL.into());
                }
            }
        }
    } else if platform == "linux" {
        info.download_url = Some(crate::utils::links::PROJECT_URL.into());
    }
    Ok(info)
}

async fn api_json<T: serde::de::DeserializeOwned>(
    http: &reqwest::Client,
    url: &str,
    query: &[(&str, &str)],
) -> Result<T, String> {
    let response = http
        .get(url)
        .query(query)
        .header("Accept", "application/json")
        .header("User-Agent", crate::utils::net::MONORYX_USER_AGENT)
        .timeout(std::time::Duration::from_secs(30))
        .send()
        .await
        .map_err(|e| format!("Failed to reach the official update server: {e}"))?;
    if response.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
        return Err("The official update server is busy. Try again in a few minutes.".into());
    }
    if !response.status().is_success() {
        return Err(format!(
            "Official update server returned HTTP {}.",
            response.status()
        ));
    }
    response
        .json()
        .await
        .map_err(|e| format!("Invalid update metadata: {e}"))
}

#[cfg(test)]
fn file_checksum(
    response: FilesResponse,
    asset: &LauncherUpdateAsset,
    version: &str,
) -> Result<Option<String>, String> {
    file_checksum_for_platform(response, asset, version, "windows")
}

fn file_checksum_for_platform(
    response: FilesResponse,
    asset: &LauncherUpdateAsset,
    version: &str,
    platform: &str,
) -> Result<Option<String>, String> {
    if response.slug != "monoryx" {
        return Err("The update server returned a different project's files.".into());
    }
    let version = release_version(version)?;
    let matching = response.files.into_iter().filter(|file| {
        file.platform == platform
            && release_version(&file.version).ok().as_ref() == Some(&version)
            && file.download_url == asset.direct_url
            && file.file_name.as_deref() == Some(asset.file_name.as_str())
    });
    let mut checksum = None;
    for file in matching {
        if let Some(hash) = api_sha256(file.checksum.as_deref(), file.hash_algorithm.as_deref())? {
            if checksum.as_ref().is_some_and(|previous| previous != &hash) {
                return Err("The update server returned conflicting release checksums.".into());
            }
            checksum = Some(hash);
        }
    }
    Ok(checksum)
}

pub(super) fn api_platform(os: &str) -> &str {
    match os {
        "macos" => "mac",
        os => os,
    }
}

fn check_linux_query<'a>(
    current: &'a str,
    arch: &'a str,
    format: &'a str,
    distro: Option<&'a str>,
) -> Vec<(&'a str, &'a str)> {
    let mut query = vec![
        ("current_version", current),
        ("platform", "linux"),
        ("arch", arch),
        ("format", format),
    ];
    if let Some(distro) = distro.filter(|d| !d.trim().is_empty()) {
        query.push(("distro", distro));
    }
    query
}

fn find_linux_file_for_method(
    response: &FilesResponse,
    version: &str,
    method: LinuxInstallMethod,
    arch: &str,
) -> Result<Option<LauncherUpdateAsset>, String> {
    if response.slug != "monoryx" {
        return Err("The update server returned a different project's files.".into());
    }
    let Some(target_kind) = linux_kind_for_method(method) else {
        return Ok(None);
    };
    let expected_version = release_version(version)?;
    let arch_tag = format!("-linux-{arch}.");
    for file in &response.files {
        if file.platform != "linux"
            || release_version(&file.version).ok().as_ref() != Some(&expected_version)
        {
            continue;
        }
        let Some(file_name) = file.file_name.as_deref() else {
            continue;
        };
        if !file_name.to_ascii_lowercase().contains(&arch_tag) {
            continue;
        }
        if linux_update_kind(file_name, &expected_version.to_string()) != Some(target_kind) {
            continue;
        }
        if validated_platform_filename(&file.download_url, &expected_version.to_string(), "linux")
            .ok()
            .as_deref()
            != Some(file_name)
        {
            continue;
        }
        let sha256 = api_sha256(file.checksum.as_deref(), file.hash_algorithm.as_deref())?;
        return Ok(Some(LauncherUpdateAsset {
            direct_url: file.download_url.clone(),
            file_name: file_name.to_string(),
            file_size: file.file_size,
            sha256,
        }));
    }
    Ok(None)
}

pub async fn check_launcher_update(http: &reqwest::Client) -> Result<LauncherUpdateInfo, String> {
    let platform = api_platform(std::env::consts::OS);
    let linux_method = detect_linux_install_method();
    let linux_arch = detect_linux_arch();
    let linux_distro = detect_linux_distro();
    check_launcher_update_from_with_linux(
        http,
        crate::utils::links::UPDATE_API_URL,
        crate::utils::links::FILES_API_URL,
        env!("CARGO_PKG_VERSION"),
        platform,
        linux_method,
        linux_arch,
        linux_distro.as_deref(),
    )
    .await
}

#[cfg(test)]
async fn check_launcher_update_from(
    http: &reqwest::Client,
    updates_url: &str,
    files_url: &str,
    current: &str,
    platform: &str,
) -> Result<LauncherUpdateInfo, String> {
    check_launcher_update_from_with_linux(
        http,
        updates_url,
        files_url,
        current,
        platform,
        LinuxInstallMethod::Deb,
        "x64",
        None,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn check_launcher_update_from_with_linux(
    http: &reqwest::Client,
    updates_url: &str,
    files_url: &str,
    current: &str,
    platform: &str,
    linux_method: LinuxInstallMethod,
    linux_arch: &str,
    linux_distro: Option<&str>,
) -> Result<LauncherUpdateInfo, String> {
    let format = linux_format_for_method(linux_method);
    let response: UpdateResponse = if platform == "linux" {
        let query = check_linux_query(current, linux_arch, format, linux_distro);
        api_json(http, updates_url, &query).await?
    } else {
        api_json(
            http,
            updates_url,
            &[("current_version", current), ("platform", platform)],
        )
        .await?
    };
    let mut info = update_info_with_method(response, current, platform, linux_method)?;
    if info.has_update && platform == "linux" && info.download_asset.is_none() {
        if let Ok(files) = api_json::<FilesResponse>(http, files_url, &[]).await {
            if let Some(asset) =
                find_linux_file_for_method(&files, &info.latest_version, linux_method, linux_arch)?
            {
                let parsed_latest = release_version(&info.latest_version)?;
                info.download_url = Some(if linux_method == LinuxInstallMethod::Pacman {
                    asset.direct_url.clone()
                } else {
                    download_url_for("linux", &parsed_latest, Some(format))
                });
                info.download_asset = Some(asset);
            }
        }
    } else if let Some(asset) = info
        .download_asset
        .as_mut()
        .filter(|asset| asset.sha256.is_none())
    {
        match api_json(http, files_url, &[]).await {
            Ok(files) => {
                asset.sha256 =
                    file_checksum_for_platform(files, asset, &info.latest_version, platform)?
            }
            Err(error) => tracing::warn!("Could not load release file checksums: {error}"),
        }
    }
    Ok(info)
}

pub(super) async fn fetch_expected_sha256(
    http: &reqwest::Client,
    url: &str,
    filename: &str,
) -> Result<String, String> {
    let direct_url = format!("{url}.sha256");
    if let Ok(resp) = http
        .get(&direct_url)
        .timeout(std::time::Duration::from_secs(15))
        .send()
        .await
    {
        if resp.status().is_success() {
            if let Ok(text) = resp.text().await {
                if let Some(hash) = parse_sha256(&text, filename, true) {
                    return Ok(hash);
                }
            }
        }
    }
    if let Some((base, _)) = url.rsplit_once('/') {
        let sums_url = format!("{base}/SHA256SUMS.txt");
        if let Ok(resp) = http
            .get(&sums_url)
            .timeout(std::time::Duration::from_secs(15))
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(text) = resp.text().await {
                    if let Some(hash) = parse_sha256(&text, filename, false) {
                        return Ok(hash);
                    }
                }
            }
        }
    }
    Err("No valid SHA-256 checksum was published for this update. Download was stopped.".into())
}

#[cfg(target_os = "linux")]
fn apply_linux_package(update_path: &std::path::Path, kind: LinuxAssetKind) -> std::io::Result<()> {
    let (program, args): (&str, Vec<String>) = match kind {
        LinuxAssetKind::Deb => (
            "dpkg",
            vec!["-i".to_string(), update_path.display().to_string()],
        ),
        LinuxAssetKind::Rpm => {
            if std::path::Path::new("/usr/bin/dnf").exists() {
                (
                    "dnf",
                    vec![
                        "install".to_string(),
                        "-y".to_string(),
                        update_path.display().to_string(),
                    ],
                )
            } else {
                (
                    "rpm",
                    vec![
                        "-U".to_string(),
                        "--force".to_string(),
                        update_path.display().to_string(),
                    ],
                )
            }
        }
        LinuxAssetKind::Pkg => (
            "pacman",
            vec![
                "-U".to_string(),
                "--noconfirm".to_string(),
                update_path.display().to_string(),
            ],
        ),
        LinuxAssetKind::Binary | LinuxAssetKind::TarGz => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Binary update handled by the companion swapper",
            ))
        }
    };
    let mut cmd = std::process::Command::new("pkexec");
    cmd.arg(program).args(&args);
    let status = cmd.status().map_err(|e| {
        std::io::Error::new(
            e.kind(),
            "In-app package updates need polkit (pkexec) for the system password prompt. Install the downloaded package manually, or install bubblewrap/polkit and try again.",
        )
    })?;
    if !status.success() {
        return Err(std::io::Error::other(
            "The system package installer did not finish. Nothing was changed; you can retry or install the downloaded package manually.",
        ));
    }
    Ok(())
}

fn apply_binary_swap(update_path: &std::path::Path) -> std::io::Result<()> {
    let current_exe = std::env::current_exe()?;
    let current_dir_owned;
    let current_dir = match current_exe.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => {
            current_dir_owned = std::path::PathBuf::from(".");
            &current_dir_owned
        }
    };
    let pid = std::process::id();
    let companion_name = if cfg!(target_os = "windows") {
        "monoryx-updater.exe"
    } else {
        "monoryx-updater"
    };
    let companion = current_dir.join(companion_name);
    let updater_exe = if companion.exists() {
        companion
    } else {
        let suffix = if cfg!(target_os = "windows") {
            ".exe"
        } else {
            ""
        };
        let temp_updater = std::env::temp_dir().join(format!("monoryx-updater-{pid}{suffix}"));
        std::fs::copy(&current_exe, &temp_updater)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&temp_updater, std::fs::Permissions::from_mode(0o755));
        }
        temp_updater
    };
    let mut cmd = std::process::Command::new(&updater_exe);
    cmd.current_dir(current_dir)
        .arg("--update-source")
        .arg(update_path)
        .arg("--target-dest")
        .arg(&current_exe)
        .arg("--wait-pid")
        .arg(pid.to_string())
        .arg("--relaunch");
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.spawn()?;
    std::process::exit(0);
}

#[cfg(target_os = "linux")]
fn extract_linux_tarball_binaries(
    tarball_path: &std::path::Path,
) -> std::io::Result<(std::path::PathBuf, Option<std::path::PathBuf>)> {
    use std::io::Read as _;
    use std::os::unix::fs::PermissionsExt;

    let parent = tarball_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| std::path::Path::new("."));
    let stage_dir = parent.join("extracted");
    let _ = std::fs::remove_dir_all(&stage_dir);
    std::fs::create_dir_all(&stage_dir)?;

    let file = std::fs::File::open(tarball_path)?;
    let gz = flate2::read::GzDecoder::new(file);
    let mut archive = tar::Archive::new(gz);
    let mut monoryx_bin: Option<std::path::PathBuf> = None;
    let mut updater_bin: Option<std::path::PathBuf> = None;

    for entry in archive.entries()? {
        let mut entry = entry?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let size = entry.header().size()?;
        if size == 0 || size > 256 * 1024 * 1024 {
            continue;
        }
        let binary_name = {
            let path = entry.path()?;
            if path
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir))
            {
                continue;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if name != "monoryx" && name != "monoryx-updater" {
                continue;
            }
            name.to_string()
        };
        let dest = stage_dir.join(&binary_name);
        let mut out = std::fs::File::create(&dest)?;
        std::io::copy(&mut entry, &mut out)?;
        out.sync_all()?;
        drop(out);
        let mut magic = [0u8; 4];
        let mut check_f = std::fs::File::open(&dest)?;
        let n = check_f.read(&mut magic)?;
        if n < 4 || magic != [0x7f, b'E', b'L', b'F'] {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Extracted Linux update binary has an unexpected file format",
            ));
        }
        std::fs::set_permissions(&dest, std::fs::Permissions::from_mode(0o755))?;
        if binary_name == "monoryx" {
            monoryx_bin = Some(dest);
        } else {
            updater_bin = Some(dest);
        }
    }

    let monoryx = monoryx_bin.ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "Linux update archive did not contain the monoryx binary",
        )
    })?;
    Ok((monoryx, updater_bin))
}

#[cfg(target_os = "linux")]
fn relaunch_linux_after_package_update() {
    let candidate = std::env::current_exe()
        .ok()
        .filter(|p| p.is_file())
        .unwrap_or_else(|| std::path::PathBuf::from("/usr/bin/monoryx"));
    let mut cmd = std::process::Command::new(&candidate);
    if let Some(parent) = candidate.parent() {
        cmd.current_dir(parent);
    }
    let _ = cmd.spawn();
}

pub fn apply_update_and_restart(update_path: &std::path::Path) -> std::io::Result<()> {
    let file_name = update_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("");
    let version = env!("CARGO_PKG_VERSION");

    #[cfg(target_os = "windows")]
    {
        if let Some(kind) = windows_update_kind(file_name) {
            if kind == WindowsUpdateKind::Installer {
                let mut cmd = std::process::Command::new(update_path);
                cmd.args([
                    "/VERYSILENT",
                    "/SUPPRESSMSGBOXES",
                    "/NORESTART",
                    "/SP-",
                    "/MERGETASKS=\"\"",
                ]);
                cmd.spawn()?;
                std::process::exit(0);
            }
            return apply_binary_swap(update_path);
        }
    }
    #[cfg(target_os = "linux")]
    {
        let dir_version = update_path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .filter(|v| semver::Version::parse(v).is_ok());
        let kind = dir_version
            .and_then(|v| linux_update_kind(file_name, v))
            .or_else(|| linux_update_kind_any(file_name));
        if let Some(kind) = kind {
            match kind {
                LinuxAssetKind::Binary => return apply_binary_swap(update_path),
                LinuxAssetKind::TarGz => {
                    let (monoryx_bin, updater_bin) = extract_linux_tarball_binaries(update_path)?;
                    if let (Some(new_updater), Some(current_dir)) = (
                        updater_bin,
                        std::env::current_exe()
                            .ok()
                            .and_then(|p| p.parent().map(std::path::Path::to_path_buf)),
                    ) {
                        let dest_updater = current_dir.join("monoryx-updater");
                        let _ = std::fs::copy(&new_updater, &dest_updater);
                        use std::os::unix::fs::PermissionsExt;
                        let _ = std::fs::set_permissions(
                            &dest_updater,
                            std::fs::Permissions::from_mode(0o755),
                        );
                    }
                    let _ = std::fs::remove_file(update_path);
                    return apply_binary_swap(&monoryx_bin);
                }
                _ => {
                    apply_linux_package(update_path, kind)?;
                    let _ = std::fs::remove_file(update_path);
                    relaunch_linux_after_package_update();
                    std::process::exit(0);
                }
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        let lower = file_name.to_ascii_lowercase();
        if lower == "monoryx" || lower == "monoryx-update" {
            return apply_binary_swap(update_path);
        }
    }
    let _ = version;
    Err(std::io::Error::new(
        std::io::ErrorKind::InvalidInput,
        "Unsupported update asset for this platform",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_assets_keep_their_type_and_validate_release_url() {
        let base = "https://github.com/DemonZ-Development/Monoryx/releases/download/v1.6.0";
        assert_eq!(
            validated_update_filename(&format!("{base}/monoryx-update.exe"), "1.6.0").unwrap(),
            "monoryx-update.exe"
        );
        assert_eq!(
            windows_update_kind("monoryx-update.exe"),
            Some(WindowsUpdateKind::Binary)
        );
        assert_eq!(
            windows_update_kind("MONORYX-Setup-1.6.0.exe"),
            Some(WindowsUpdateKind::Installer)
        );
        for url in [
            format!("{base}/MONORYX-Setup-1.5.0.exe"),
            format!("{base}/monoryx-updater.exe"),
            format!("{base}/monoryx-update.exe?other=1"),
            base.replace("github.com", "github.com.evil.test") + "/monoryx-update.exe",
        ] {
            assert!(validated_update_filename(&url, "1.6.0").is_err());
        }
        assert!(validated_update_filename(&format!("{base}/monoryx-update.exe"), "1.5.0").is_err());
    }

    #[test]
    fn checksum_manifest_requires_exact_unambiguous_filename() {
        let hash = "a".repeat(64);
        assert_eq!(
            parse_sha256(
                &format!("{hash}  monoryx-update.exe\n"),
                "monoryx-update.exe",
                false
            ),
            Some(hash.clone())
        );
        assert_eq!(
            parse_sha256(&hash, "monoryx-update.exe", true),
            Some(hash.clone())
        );
        assert!(parse_sha256(&hash, "monoryx-update.exe", false).is_none());
        assert!(parse_sha256(
            &format!("{hash}  other-monoryx-update.exe\n"),
            "monoryx-update.exe",
            false
        )
        .is_none());
        assert!(parse_sha256(
            &format!("{hash}  monoryx-update.exe\n{hash}  monoryx-update.exe\n"),
            "monoryx-update.exe",
            false
        )
        .is_none());
        assert!(parse_sha256("broken monoryx-update.exe", "monoryx-update.exe", false).is_none());
    }

    #[test]
    fn official_hosted_assets_validate_host_path_type_and_installer_version() {
        for filename in ["MONORYX-Setup-1.6.0.exe", "monoryx-update.exe"] {
            assert_eq!(
                validated_update_filename(
                    &format!("https://demonz.org/api/downloads/{filename}"),
                    "1.6.0"
                )
                .unwrap(),
                filename
            );
        }
        for url in [
            "https://demonz.org/api/downloads/MONORYX-Setup-1.5.0.exe",
            "https://demonz.org/api/downloads/monoryx-updater.exe",
            "https://demonz.org/api/downloads/MONORYX-Setup-1.6.0.exe?version=other",
            "http://demonz.org/api/downloads/MONORYX-Setup-1.6.0.exe",
            "https://demonz.org.evil.test/api/downloads/MONORYX-Setup-1.6.0.exe",
            "https://demonz.org/other/MONORYX-Setup-1.6.0.exe",
            "https://demonz.org/api/downloads/nested/MONORYX-Setup-1.6.0.exe",
            "https://user@demonz.org/api/downloads/MONORYX-Setup-1.6.0.exe",
        ] {
            assert!(validated_update_filename(url, "1.6.0").is_err(), "{url}");
        }
        let mut value = response("1.6.0");
        value["download"]["direct_url"] =
            serde_json::json!("https://demonz.org/api/downloads/MONORYX-Setup-1.6.0.exe");
        assert_eq!(
            info(value, "1.5.0")
                .unwrap()
                .download_asset
                .unwrap()
                .direct_url,
            "https://demonz.org/api/downloads/MONORYX-Setup-1.6.0.exe"
        );
    }

    fn response(version: &str) -> serde_json::Value {
        serde_json::json!({
            "project": {"slug": "monoryx"},
            "latest_version": version,
            "has_update": true,
            "release": {"version": version, "released_at": "2026-10-05T00:00:00Z"},
            "download": {
                "url": "https://demonz.org/api/projects/download/monoryx?platform=windows",
                "direct_url": format!("https://github.com/DemonZ-Development/Monoryx/releases/download/v{version}/MONORYX-Setup-{version}.exe"),
                "file_name": format!("MONORYX-Setup-{version}.exe"),
                "file_size": 7684896,
                "checksum": null,
                "hash_algorithm": null
            },
            "changelog": {"latest": {"version": version, "notes": "Release notes from the official API."}}
        })
    }

    fn info(value: serde_json::Value, current: &str) -> Result<LauncherUpdateInfo, String> {
        update_info(serde_json::from_value(value).unwrap(), current, "windows")
    }

    #[test]
    fn api_cannot_offer_an_older_or_equal_version_as_an_update() {
        for version in ["1.4.0", "1.5.0", "1.5.0+build.1"] {
            let result = info(response(version), "1.5.0").unwrap();
            assert!(!result.has_update);
            assert_eq!(result.latest_version, "1.5.0");
            assert!(result.download_url.is_none());
            assert!(result.download_asset.is_none());
            assert_eq!(result.html_url, crate::utils::links::PROJECT_URL);
        }
    }

    #[test]
    fn api_update_keeps_release_metadata_and_pins_official_download_version() {
        let mut value = response("1.6.0");
        value["has_update"] = serde_json::json!(false);
        let result = info(value, "1.5.0").unwrap();
        assert!(result.has_update);
        assert_eq!(result.latest_version, "1.6.0");
        assert_eq!(result.release_notes, "Release notes from the official API.");
        assert_eq!(result.published_at.as_deref(), Some("2026-10-05T00:00:00Z"));
        assert_eq!(
            result.download_url.as_deref(),
            Some("https://demonz.org/api/projects/download/monoryx?platform=windows&version=1.6.0")
        );
        assert_eq!(
            result.download_asset.unwrap().file_name,
            "MONORYX-Setup-1.6.0.exe"
        );
    }

    #[test]
    fn stable_users_only_receive_stable_updates() {
        assert!(!info(response("1.6.0-beta"), "1.5.0").unwrap().has_update);
        assert!(
            info(response("1.6.0-beta"), "1.5.0-beta")
                .unwrap()
                .has_update
        );
        assert!(info(response("1.5.0"), "1.5.0-beta").unwrap().has_update);
        let mut value = response("1.6.0");
        value["latest_version"] = serde_json::json!("v1.6.0");
        assert_eq!(info(value, "1.5.0").unwrap().latest_version, "1.6.0");
    }

    #[test]
    fn malformed_or_mismatched_release_metadata_is_rejected() {
        for (pointer, replacement) in [
            ("/project/slug", "different-project"),
            ("/latest_version", "latest"),
            ("/release/version", "1.7.0"),
            ("/download/file_name", "monoryx-update.exe"),
            (
                "/download/direct_url",
                "https://evil.test/MONORYX-Setup-1.6.0.exe",
            ),
        ] {
            let mut value = response("1.6.0");
            *value.pointer_mut(pointer).unwrap() = serde_json::json!(replacement);
            assert!(info(value, "1.5.0").is_err(), "{pointer}");
        }
    }

    #[test]
    fn api_checksums_are_validated_before_download() {
        let mut value = response("1.6.0");
        value["download"]["checksum"] = serde_json::json!("A".repeat(64));
        value["download"]["hash_algorithm"] = serde_json::json!("SHA-256");
        assert_eq!(
            info(value.clone(), "1.5.0")
                .unwrap()
                .download_asset
                .unwrap()
                .sha256,
            Some("a".repeat(64))
        );
        value["download"]["hash_algorithm"] = serde_json::json!("md5");
        assert!(info(value.clone(), "1.5.0").is_err());
        value["download"]["hash_algorithm"] = serde_json::Value::Null;
        for invalid in ["invalid".into(), format!("{}  file.exe", "a".repeat(64))] {
            value["download"]["checksum"] = serde_json::json!(invalid);
            assert!(info(value.clone(), "1.5.0").is_err());
        }
    }

    #[test]
    fn mismatched_platform_metadata_is_rejected() {
        let mut value = response("1.6.0");
        value["platform"] = serde_json::json!("linux");
        assert!(info(value, "1.5.0").is_err());
    }

    #[test]
    fn missing_assets_and_stale_notes_do_not_create_invalid_downloads() {
        let mut value = response("1.6.0");
        value["download"] = serde_json::Value::Null;
        value["changelog"]["latest"]["version"] = serde_json::json!("1.4.0");
        let result = info(value, "1.5.0").unwrap();
        assert!(result.has_update);
        assert!(result.download_url.is_none());
        assert!(result.download_asset.is_none());
        assert_eq!(
            result.release_notes,
            "No release notes provided for this update."
        );
    }

    #[test]
    fn mac_downloads_open_the_official_platform_picker() {
        let result = update_info(
            serde_json::from_value(response("1.6.0")).unwrap(),
            "1.5.0",
            "mac",
        )
        .unwrap();
        assert_eq!(
            result.download_url.as_deref(),
            Some(crate::utils::links::PROJECT_URL)
        );
        assert!(result.download_asset.is_none());
    }

    #[test]
    fn linux_downloads_carry_a_validated_package_asset() {
        let mut value = response("1.6.0");
        value["platform"] = serde_json::json!("linux");
        value["download"]["direct_url"] =
            serde_json::json!("https://github.com/DemonZ-Development/Monoryx/releases/download/v1.6.0/monoryx-v1.6.0-linux-x64.deb");
        value["download"]["file_name"] = serde_json::json!("monoryx-v1.6.0-linux-x64.deb");
        value["download"]["checksum"] = serde_json::json!("a".repeat(64));
        let result = update_info_with_method(
            serde_json::from_value(value).unwrap(),
            "1.5.0",
            "linux",
            LinuxInstallMethod::Deb,
        )
        .unwrap();
        assert!(result.has_update);
        let asset = result.download_asset.expect("linux asset");
        assert_eq!(asset.file_name, "monoryx-v1.6.0-linux-x64.deb");
        assert_eq!(asset.sha256.as_deref(), Some("a".repeat(64).as_str()));
        assert!(result.download_url.unwrap().contains("platform=linux"));
        assert!(validated_platform_filename(
            "https://demonz.org/api/downloads/monoryx-v1.6.0-linux-x64.rpm",
            "1.6.0",
            "linux",
        )
        .is_ok());
        assert!(validated_platform_filename(
            "https://demonz.org/api/downloads/monoryx-v1.6.0-linux-x64.tar.gz",
            "1.6.0",
            "linux",
        )
        .is_ok());
        assert!(validated_platform_filename(
            "https://github.com/DemonZ-Development/Monoryx/releases/download/v1.6.0/monoryx-v1.5.0-linux-x64.deb",
            "1.6.0",
            "linux",
        )
        .is_err());
        assert!(update_header_matches("x.deb", b"!<arch>\n"));
        assert!(update_header_matches("x.rpm", &[0xed, 0xab, 0xee, 0xdb]));
        assert!(update_header_matches(
            "x.pkg.tar.zst",
            &[0x28, 0xb5, 0x2f, 0xfd]
        ));
        assert!(update_header_matches("x.tar.gz", &[0x1f, 0x8b, 0x08, 0x00]));
        assert!(update_header_matches("monoryx", &[0x7f, b'E', b'L', b'F']));
        assert!(!update_header_matches("x.deb", b"MZxxxx"));
        assert_eq!(
            linux_update_kind_any("monoryx-v1.9.0-linux-x64.deb"),
            Some(LinuxAssetKind::Deb)
        );
        assert_eq!(
            linux_update_kind_any("monoryx-v1.9.0-linux-x64.tar.gz"),
            Some(LinuxAssetKind::TarGz)
        );
        assert_eq!(
            linux_method_from_probes(true, true, false, false),
            LinuxInstallMethod::AppImage
        );
        assert_eq!(
            linux_method_from_probes(false, false, true, true),
            LinuxInstallMethod::Rpm
        );

        let mut sh_fallback = response("1.6.0");
        sh_fallback["platform"] = serde_json::json!("linux");
        sh_fallback["download"]["direct_url"] = serde_json::json!(
            "https://github.com/DemonZ-Development/Monoryx/releases/download/v1.6.0/monoryx-installer-linux.sh"
        );
        sh_fallback["download"]["file_name"] = serde_json::json!("monoryx-installer-linux.sh");
        let fallback_res = update_info_with_method(
            serde_json::from_value(sh_fallback).unwrap(),
            "1.5.0",
            "linux",
            LinuxInstallMethod::Pacman,
        )
        .unwrap();
        assert!(fallback_res.has_update);
        assert!(fallback_res.download_asset.is_none());
        assert_eq!(
            fallback_res.download_url.as_deref(),
            Some(crate::utils::links::PROJECT_URL)
        );
    }

    fn files(asset: &LauncherUpdateAsset) -> serde_json::Value {
        serde_json::json!({
            "slug": "monoryx",
            "files": [{
                "platform": "windows", "version": "1.6.0",
                "download_url": asset.direct_url, "file_name": asset.file_name,
                "checksum": "b".repeat(64)
            }]
        })
    }

    #[test]
    fn file_checksum_is_bound_to_the_exact_project_version_and_asset() {
        let asset = info(response("1.6.0"), "1.5.0")
            .unwrap()
            .download_asset
            .unwrap();
        let value = files(&asset);
        assert_eq!(
            file_checksum(
                serde_json::from_value(value.clone()).unwrap(),
                &asset,
                "1.6.0"
            )
            .unwrap(),
            Some("b".repeat(64))
        );
        for (field, replacement) in [
            ("platform", "mac"),
            ("version", "1.5.0"),
            ("download_url", "https://evil.test/asset.exe"),
            ("file_name", "other.exe"),
        ] {
            let mut value = value.clone();
            value["files"][0][field] = serde_json::json!(replacement);
            assert_eq!(
                file_checksum(serde_json::from_value(value).unwrap(), &asset, "1.6.0").unwrap(),
                None
            );
        }
        let mut duplicate = value.clone();
        duplicate["files"]
            .as_array_mut()
            .unwrap()
            .push(value["files"][0].clone());
        assert_eq!(
            file_checksum(serde_json::from_value(duplicate).unwrap(), &asset, "1.6.0").unwrap(),
            Some("b".repeat(64))
        );
        let mut conflicting = value.clone();
        let mut other = value["files"][0].clone();
        other["checksum"] = serde_json::json!("c".repeat(64));
        conflicting["files"].as_array_mut().unwrap().push(other);
        assert!(file_checksum(
            serde_json::from_value(conflicting).unwrap(),
            &asset,
            "1.6.0"
        )
        .is_err());
        let mut missing_hash = value.clone();
        missing_hash["files"][0]["checksum"] = serde_json::Value::Null;
        let repeated = missing_hash["files"][0].clone();
        missing_hash["files"].as_array_mut().unwrap().push(repeated);
        assert_eq!(
            file_checksum(
                serde_json::from_value(missing_hash).unwrap(),
                &asset,
                "1.6.0"
            )
            .unwrap(),
            None
        );
        let mut wrong_project = value;
        wrong_project["slug"] = serde_json::json!("other");
        assert!(file_checksum(
            serde_json::from_value(wrong_project).unwrap(),
            &asset,
            "1.6.0"
        )
        .is_err());
    }

    async fn serve(
        responses: Vec<(&'static str, &'static str, String)>,
    ) -> (String, tokio::task::JoinHandle<()>) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let task = tokio::spawn(async move {
            for (path, status, body) in responses {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut buffer = [0; 4096];
                let mut length = 0;
                loop {
                    assert!(length < buffer.len());
                    let count = stream.read(&mut buffer[length..]).await.unwrap();
                    assert!(count > 0);
                    length += count;
                    if buffer[..length].windows(4).any(|part| part == b"\r\n\r\n") {
                        break;
                    }
                }
                let request = std::str::from_utf8(&buffer[..length]).unwrap();
                assert!(
                    request.starts_with(&format!("GET {path} HTTP/1.1\r\n")),
                    "{request}"
                );
                let response = format!("HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                stream.write_all(response.as_bytes()).await.unwrap();
            }
        });
        (base, task)
    }

    #[tokio::test]
    async fn official_api_request_sends_version_and_platform_and_loads_file_checksum() {
        let value = response("1.6.0");
        let asset = info(value.clone(), "1.5.0")
            .unwrap()
            .download_asset
            .unwrap();
        let (base, task) = serve(vec![
            (
                "/updates?current_version=1.5.0&platform=windows",
                "200 OK",
                value.to_string(),
            ),
            ("/files", "200 OK", files(&asset).to_string()),
        ])
        .await;
        let client = reqwest::Client::builder().no_proxy().build().unwrap();
        let result = check_launcher_update_from(
            &client,
            &format!("{base}/updates"),
            &format!("{base}/files"),
            "1.5.0",
            "windows",
        )
        .await
        .unwrap();
        assert!(result.has_update);
        assert_eq!(result.download_asset.unwrap().sha256, Some("b".repeat(64)));
        task.await.unwrap();
    }

    #[tokio::test]
    async fn platform_requests_use_the_api_keys_for_every_supported_os() {
        for (os, path, returned) in [
            (
                "windows",
                "/updates?current_version=1.5.0&platform=windows",
                "windows",
            ),
            (
                "macos",
                "/updates?current_version=1.5.0&platform=mac",
                "mac",
            ),
            (
                "linux",
                "/updates?current_version=1.5.0&platform=linux&arch=x64&format=deb",
                "linux",
            ),
        ] {
            let mut value = response("1.6.0");
            value["platform"] = serde_json::json!(returned);
            value["download"]["checksum"] = serde_json::json!("a".repeat(64));
            if returned == "linux" {
                value["download"]["file_name"] = serde_json::json!("monoryx-v1.6.0-linux-x64.deb");
                value["download"]["direct_url"] = serde_json::json!(
                    "https://github.com/DemonZ-Development/Monoryx/releases/download/v1.6.0/monoryx-v1.6.0-linux-x64.deb"
                );
            }
            let (base, task) = serve(vec![(path, "200 OK", value.to_string())]).await;
            let client = reqwest::Client::builder().no_proxy().build().unwrap();
            let result = check_launcher_update_from_with_linux(
                &client,
                &format!("{base}/updates"),
                "http://127.0.0.1:1/files",
                "1.5.0",
                api_platform(os),
                LinuxInstallMethod::Deb,
                "x64",
                None,
            )
            .await
            .unwrap();
            assert!(result.has_update);
            if os == "windows" || os == "linux" {
                assert!(result.download_asset.is_some());
            } else {
                assert_eq!(
                    result.download_url.as_deref(),
                    Some(crate::utils::links::PROJECT_URL)
                );
            }
            task.await.unwrap();
        }

        let mut sh_value = response("1.6.0");
        sh_value["platform"] = serde_json::json!("linux");
        sh_value["download"]["file_name"] = serde_json::json!("monoryx-installer-linux.sh");
        sh_value["download"]["direct_url"] = serde_json::json!(
            "https://github.com/DemonZ-Development/Monoryx/releases/download/v1.6.0/monoryx-installer-linux.sh"
        );
        let files_value = serde_json::json!({
            "slug": "monoryx",
            "files": [{
                "platform": "linux",
                "version": "1.6.0",
                "download_url": "https://github.com/DemonZ-Development/Monoryx/releases/download/v1.6.0/monoryx-v1.6.0-linux-x64.pkg.tar.zst",
                "file_name": "monoryx-v1.6.0-linux-x64.pkg.tar.zst",
                "file_size": 123456,
                "checksum": "d".repeat(64),
                "hash_algorithm": "SHA-256"
            }]
        });
        let (base, task) = serve(vec![
            (
                "/updates?current_version=1.5.0&platform=linux&arch=x64&format=pkg",
                "200 OK",
                sh_value.to_string(),
            ),
            ("/files", "200 OK", files_value.to_string()),
        ])
        .await;
        let client = reqwest::Client::builder().no_proxy().build().unwrap();
        let pkg_result = check_launcher_update_from_with_linux(
            &client,
            &format!("{base}/updates"),
            &format!("{base}/files"),
            "1.5.0",
            "linux",
            LinuxInstallMethod::Pacman,
            "x64",
            None,
        )
        .await
        .unwrap();
        let pkg_asset = pkg_result.download_asset.expect("pacman pkg asset");
        assert_eq!(pkg_asset.file_name, "monoryx-v1.6.0-linux-x64.pkg.tar.zst");
        assert_eq!(pkg_asset.sha256.as_deref(), Some("d".repeat(64).as_str()));
        task.await.unwrap();
    }

    #[tokio::test]
    async fn update_http_errors_and_html_are_not_reported_as_up_to_date() {
        for (status, body, expected) in [
            ("404 Not Found", "{}", "404"),
            ("429 Too Many Requests", "{}", "busy"),
            ("200 OK", "<html>site</html>", "Invalid update metadata"),
        ] {
            let (base, task) = serve(vec![(
                "/updates?current_version=1.5.0&platform=windows",
                status,
                body.into(),
            )])
            .await;
            let client = reqwest::Client::builder().no_proxy().build().unwrap();
            let error = check_launcher_update_from(
                &client,
                &format!("{base}/updates"),
                &format!("{base}/files"),
                "1.5.0",
                "windows",
            )
            .await
            .unwrap_err();
            assert!(error.contains(expected), "{error}");
            task.await.unwrap();
        }
    }

    #[tokio::test]
    async fn current_release_and_embedded_checksum_skip_the_files_request() {
        let mut checked = response("1.6.0");
        checked["download"]["checksum"] = serde_json::json!("a".repeat(64));
        for value in [response("1.4.0"), checked] {
            let (base, task) = serve(vec![(
                "/updates?current_version=1.5.0&platform=windows",
                "200 OK",
                value.to_string(),
            )])
            .await;
            let client = reqwest::Client::builder().no_proxy().build().unwrap();
            check_launcher_update_from(
                &client,
                &format!("{base}/updates"),
                "http://127.0.0.1:1/files",
                "1.5.0",
                "windows",
            )
            .await
            .unwrap();
            task.await.unwrap();
        }
    }

    #[tokio::test]
    async fn missing_file_metadata_keeps_checksum_sidecar_fallback_available() {
        let (base, task) = serve(vec![
            (
                "/updates?current_version=1.5.0&platform=windows",
                "200 OK",
                response("1.6.0").to_string(),
            ),
            ("/files", "503 Service Unavailable", "{}".into()),
        ])
        .await;
        let client = reqwest::Client::builder().no_proxy().build().unwrap();
        let result = check_launcher_update_from(
            &client,
            &format!("{base}/updates"),
            &format!("{base}/files"),
            "1.5.0",
            "windows",
        )
        .await
        .unwrap();
        assert!(result.has_update);
        assert!(result.download_asset.unwrap().sha256.is_none());
        task.await.unwrap();
    }

    #[tokio::test]
    async fn checksum_sidecar_and_manifest_fallback_require_the_selected_asset() {
        let hash = "c".repeat(64);
        for (sidecar, manifest, expected) in [
            (hash.clone(), None, true),
            (
                "missing".into(),
                Some(format!("{hash}  monoryx-update.exe\n")),
                true,
            ),
            (
                "missing".into(),
                Some(format!("{hash}  other.exe\n")),
                false,
            ),
        ] {
            let mut responses = vec![("/monoryx-update.exe.sha256", "200 OK", sidecar)];
            if let Some(manifest) = manifest {
                responses.push(("/SHA256SUMS.txt", "200 OK", manifest));
            }
            let (base, task) = serve(responses).await;
            let client = reqwest::Client::builder().no_proxy().build().unwrap();
            let result = fetch_expected_sha256(
                &client,
                &format!("{base}/monoryx-update.exe"),
                "monoryx-update.exe",
            )
            .await;
            if expected {
                assert_eq!(result.unwrap(), hash);
            } else {
                assert!(result.unwrap_err().contains("No valid SHA-256"));
            }
            task.await.unwrap();
        }
    }
}
