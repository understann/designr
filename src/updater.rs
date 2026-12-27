use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use std::process::Command;

pub const REPO_SLUG: &str = "understann/designr";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub version: String,
    pub html_url: String,
    pub body: String,
    pub asset_url: Option<String>,
    pub asset_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate { checked_version: String },
    NoReleasesYet,
    Available(ReleaseInfo),
    Downloading { version: String },
    ReadyToRestart { version: String, launch_path: PathBuf },
    Error(String),
}

/// Parse a `major.minor.patch` semver string (ignoring leading `v` or `-prerelease` suffix).
pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw.trim().trim_start_matches('v').trim_start_matches('V');
    let core = trimmed.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

/// Returns true if `latest` is strictly newer than `current`.
pub fn is_newer_version(current: &str, latest: &str) -> bool {
    match (parse_semver(current), parse_semver(latest)) {
        (Some(c), Some(l)) => l > c,
        _ => false,
    }
}

/// Parse the GitHub `/releases/latest` JSON response and pick the best macOS `.zip` asset.
pub fn parse_github_release(raw_json: &str, arch: &str) -> Result<ReleaseInfo> {
    let v: serde_json::Value =
        serde_json::from_str(raw_json).context("invalid GitHub release JSON")?;
    let tag_name = v
        .get("tag_name")
        .and_then(|x| x.as_str())
        .context("missing tag_name in GitHub release")?
        .to_string();
    let version = tag_name
        .trim_start_matches('v')
        .trim_start_matches('V')
        .to_string();
    let html_url = v
        .get("html_url")
        .and_then(|x| x.as_str())
        .unwrap_or("https://github.com/understann/designr/releases")
        .to_string();
    let body = v
        .get("body")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    let preferred_arch = if arch == "aarch64" || arch == "arm64" {
        "arm64"
    } else {
        "x86_64"
    };

    let mut best_asset: Option<(i32, String, String)> = None;
    if let Some(assets) = v.get("assets").and_then(|x| x.as_array()) {
        for asset in assets {
            let Some(name) = asset.get("name").and_then(|x| x.as_str()) else {
                continue;
            };
            let Some(url) = asset
                .get("browser_download_url")
                .and_then(|x| x.as_str())
            else {
                continue;
            };
            let lower = name.to_ascii_lowercase();
            if !lower.ends_with(".zip") {
                continue;
            }
            let score = if lower.contains("macos") && lower.contains(preferred_arch) {
                100
            } else if lower.contains("macos") && lower.contains("universal") {
                90
            } else if lower.contains("macos") || lower.contains("darwin") {
                70
            } else {
                10
            };
            if best_asset.as_ref().map(|b| score > b.0).unwrap_or(true) {
                best_asset = Some((score, name.to_string(), url.to_string()));
            }
        }
    }

    let (asset_name, asset_url) = match best_asset {
        Some((_, name, url)) => (Some(name), Some(url)),
        None => (None, None),
    };

    Ok(ReleaseInfo {
        tag_name,
        version,
        html_url,
        body,
        asset_url,
        asset_name,
    })
}

/// Query GitHub Releases for the latest version of `designr`.
pub fn check_for_updates() -> UpdateStatus {
    let url = format!("https://api.github.com/repos/{REPO_SLUG}/releases/latest");
    let ua = format!("designr/{CURRENT_VERSION}");
    let output = match Command::new("curl")
        .args([
            "-sS",
            "-L",
            "--max-time",
            "10",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            &format!("User-Agent: {ua}"),
            "-w",
            "\n%{http_code}",
            &url,
        ])
        .output()
    {
        Ok(o) => o,
        Err(e) => return UpdateStatus::Error(format!("Failed to run curl: {e}")),
    };

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return UpdateStatus::Error(if err.is_empty() {
            "Unable to reach GitHub Releases.".into()
        } else {
            err
        });
    }

    let raw = String::from_utf8_lossy(&output.stdout);
    let (body, code_str) = match raw.rsplit_once('\n') {
        Some((b, c)) => (b, c.trim()),
        None => ("", raw.trim()),
    };

    if code_str == "404" {
        return UpdateStatus::NoReleasesYet;
    }
    if code_str != "200" {
        return UpdateStatus::Error(format!("GitHub API returned HTTP {code_str}."));
    }

    match parse_github_release(body, std::env::consts::ARCH) {
        Ok(rel) => {
            if is_newer_version(CURRENT_VERSION, &rel.version) {
                UpdateStatus::Available(rel)
            } else {
                UpdateStatus::UpToDate {
                    checked_version: rel.version,
                }
            }
        }
        Err(e) => UpdateStatus::Error(e.to_string()),
    }
}

/// Locate the enclosing `.app` bundle if the current executable runs inside `<Name>.app/Contents/MacOS/...`.
fn enclosing_app_bundle(exe: &Path) -> Option<PathBuf> {
    let macos_dir = exe.parent()?;
    if macos_dir.file_name()?.to_str()? != "MacOS" {
        return None;
    }
    let contents_dir = macos_dir.parent()?;
    if contents_dir.file_name()?.to_str()? != "Contents" {
        return None;
    }
    let bundle = contents_dir.parent()?;
    if bundle.extension()?.to_str()? == "app" {
        Some(bundle.to_path_buf())
    } else {
        None
    }
}

fn find_extracted_app_or_bin(dir: &Path) -> (Option<PathBuf>, Option<PathBuf>) {
    let mut found_app = None;
    let mut found_bin = None;

    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() && p.extension().and_then(|s| s.to_str()) == Some("app") {
                let candidate_bin = p.join("Contents/MacOS/designr");
                if candidate_bin.is_file() {
                    found_bin = Some(candidate_bin);
                }
                found_app = Some(p);
                break;
            }
            if p.is_file() && p.file_name().and_then(|s| s.to_str()) == Some("designr") {
                found_bin = Some(p);
            }
        }
    }
    (found_app, found_bin)
}

/// Download the release `.zip` asset, extract it, and atomically replace either the running `.app`
/// bundle or the current `designr` executable. Returns the path to launch on restart.
pub fn download_and_install_update(release: &ReleaseInfo) -> Result<PathBuf> {
    let asset_url = release
        .asset_url
        .as_deref()
        .context("This release does not include a downloadable macOS .zip asset.")?;

    let stage_dir = std::env::temp_dir().join(format!("designr-update-{}", release.version));
    let _ = std::fs::remove_dir_all(&stage_dir);
    std::fs::create_dir_all(&stage_dir)?;

    let zip_path = stage_dir.join("update.zip");
    let extract_dir = stage_dir.join("extracted");
    std::fs::create_dir_all(&extract_dir)?;

    let dl = Command::new("curl")
        .args([
            "-fSL",
            "--max-time",
            "120",
            "-o",
            &zip_path.to_string_lossy(),
            asset_url,
        ])
        .output()
        .context("failed to run curl to download update")?;
    if !dl.status.success() {
        anyhow::bail!(
            "Download failed: {}",
            String::from_utf8_lossy(&dl.stderr).trim()
        );
    }

    let unzip = Command::new("unzip")
        .args([
            "-oq",
            &zip_path.to_string_lossy(),
            "-d",
            &extract_dir.to_string_lossy(),
        ])
        .output()
        .context("failed to extract update archive")?;
    if !unzip.status.success() {
        anyhow::bail!(
            "Failed to unzip update: {}",
            String::from_utf8_lossy(&unzip.stderr).trim()
        );
    }

    let (extracted_app, extracted_bin) = find_extracted_app_or_bin(&extract_dir);
    let current_exe = std::env::current_exe().context("cannot determine current executable")?;

    // Case 1: Running from a macOS `.app` bundle -> swap the bundle atomically.
    if let (Some(target_bundle), Some(new_bundle)) =
        (enclosing_app_bundle(&current_exe), extracted_app.as_ref())
    {
        let backup = target_bundle.with_extension("app.old");
        let _ = std::fs::remove_dir_all(&backup);
        std::fs::rename(&target_bundle, &backup).context("failed to stage current app bundle")?;
        let cp = Command::new("cp")
            .args([
                "-R",
                &new_bundle.to_string_lossy(),
                &target_bundle.to_string_lossy(),
            ])
            .status()
            .context("failed to copy updated app bundle")?;
        if !cp.success() {
            let _ = std::fs::rename(&backup, &target_bundle);
            anyhow::bail!("Failed to install updated designr.app bundle.");
        }
        let _ = std::fs::remove_dir_all(&backup);
        return Ok(target_bundle);
    }

    // Case 2: Running as a standalone binary (e.g. `target/debug/designr` or `/usr/local/bin/designr`).
    let new_bin = extracted_bin.context("Updated archive did not contain a `designr` binary.")?;
    let staged_target = current_exe.with_extension("new");
    std::fs::copy(&new_bin, &staged_target).context("failed to stage updated binary")?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&staged_target, std::fs::Permissions::from_mode(0o755));
    }
    std::fs::rename(&staged_target, &current_exe).context("failed to replace current binary")?;
    Ok(current_exe)
}

/// Spawn the newly installed version of `designr` and exit the current process.
pub fn relaunch_app(launch_path: &Path) {
    if launch_path.extension().and_then(|s| s.to_str()) == Some("app") {
        let _ = Command::new("open").args(["-n", &launch_path.to_string_lossy()]).spawn();
    } else {
        let _ = Command::new(launch_path).spawn();
    }
    std::process::exit(0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_semver_and_compares_versions() {
        assert_eq!(parse_semver("0.1.0"), Some((0, 1, 0)));
        assert_eq!(parse_semver("v1.4.2"), Some((1, 4, 2)));
        assert_eq!(parse_semver("v2.0.0-beta.1"), Some((2, 0, 0)));
        assert!(is_newer_version("0.1.0", "0.2.0"));
        assert!(is_newer_version("0.1.0", "v0.1.1"));
        assert!(!is_newer_version("0.1.0", "v0.1.0"));
        assert!(!is_newer_version("0.2.0", "v0.1.9"));
    }

    #[test]
    fn parses_github_release_json_and_picks_macos_asset() {
        let sample = r#"{
            "tag_name": "v0.2.0",
            "html_url": "https://github.com/understann/designr/releases/tag/v0.2.0",
            "body": "Added auto-updater and unified SVG icons.",
            "assets": [
                {
                    "name": "designr-macos-arm64.zip.sha256",
                    "browser_download_url": "https://example.com/sha256"
                },
                {
                    "name": "designr-macos-arm64.zip",
                    "browser_download_url": "https://example.com/designr-macos-arm64.zip"
                }
            ]
        }"#;
        let rel = parse_github_release(sample, "aarch64").expect("parse release");
        assert_eq!(rel.tag_name, "v0.2.0");
        assert_eq!(rel.version, "0.2.0");
        assert_eq!(rel.asset_name.as_deref(), Some("designr-macos-arm64.zip"));
        assert_eq!(
            rel.asset_url.as_deref(),
            Some("https://example.com/designr-macos-arm64.zip")
        );
    }
}
