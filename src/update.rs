//! Self-update from GitHub releases.
//!
//! On launch (and every few hours) the app asks GitHub for the latest release of this repository. If it
//! is newer than the running version, the binary for this platform is downloaded next to the running
//! one, checked against the release's `.sha256` file and kept as `<exe>.new`. The topbar then offers
//! "Restart to update", which swaps the files and starts the new version.
//! Only assets of this repository's own releases on github.com are ever downloaded.

use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::PathBuf;

const REPO: &str = "empfi/luaprotect-app";
const MAX_BYTES: u64 = 150 * 1024 * 1024;

#[cfg(target_os = "windows")]
const ASSET: &str = "luaprotect-windows-x64.exe";
#[cfg(target_os = "macos")]
const ASSET: &str = "luaprotect-macos-universal";
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
const ASSET: &str = "luaprotect-linux-x64";

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

fn parse(v: &str) -> Option<(u32, u32, u32)> {
    let mut it = v.trim().trim_start_matches('v').split('.');
    let n = |s: Option<&str>| s?.parse::<u32>().ok();
    Some((n(it.next())?, n(it.next())?, n(it.next())?))
}

/// Is `latest` a higher version than `current`? Unparseable versions never update.
pub fn is_newer(latest: &str, current: &str) -> bool {
    matches!((parse(latest), parse(current)), (Some(l), Some(c)) if l > c)
}

fn exe() -> Option<PathBuf> {
    std::env::current_exe().ok()
}

fn sibling(suffix: &str) -> Option<PathBuf> {
    let e = exe()?;
    let mut name = e.file_name()?.to_os_string();
    name.push(suffix);
    Some(e.with_file_name(name))
}

/// Remove the leftovers of a finished update (Windows cannot delete a running exe, so it is renamed first).
pub fn cleanup() {
    if let Some(p) = sibling(".old") {
        let _ = std::fs::remove_file(p);
    }
}

fn get(url: &str) -> Result<ureq::Response, String> {
    ureq::get(url)
        .set("User-Agent", "LuaProtect-Desktop")
        .set("Accept", "application/vnd.github+json")
        .timeout(std::time::Duration::from_secs(60))
        .call()
        .map_err(|e| e.to_string())
}

fn asset_url(release: &serde_json::Value, name: &str) -> Option<String> {
    let prefix = format!("https://github.com/{REPO}/releases/download/");
    release["assets"].as_array()?.iter().find_map(|a| {
        let url = a["browser_download_url"].as_str()?;
        (a["name"].as_str()? == name && url.starts_with(&prefix)).then(|| url.to_string())
    })
}

/// Look for a newer release; when there is one, download and verify it. Returns its version.
pub fn check_and_stage() -> Result<Option<String>, String> {
    let release: serde_json::Value = get(&format!("https://api.github.com/repos/{REPO}/releases/latest"))?
        .into_json()
        .map_err(|e| e.to_string())?;
    let tag = release["tag_name"].as_str().ok_or("no tag")?;
    let version = tag.trim_start_matches('v').to_string();
    if !is_newer(&version, VERSION) {
        return Ok(None);
    }
    let bin_url = asset_url(&release, ASSET).ok_or("no asset for this platform")?;
    let sum_url = asset_url(&release, &format!("{ASSET}.sha256")).ok_or("no checksum")?;

    let sum = get(&sum_url)?.into_string().map_err(|e| e.to_string())?;
    let want = sum.split_whitespace().next().unwrap_or("").to_ascii_lowercase();
    let mut bytes = Vec::new();
    get(&bin_url)?.into_reader().take(MAX_BYTES).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    let got = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect::<String>();
    if want.len() != 64 || got != want {
        return Err("checksum mismatch".into());
    }

    let target = sibling(".new").ok_or("no exe path")?;
    std::fs::write(&target, &bytes).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o755));
    }
    Ok(Some(version))
}

/// Swap in the downloaded binary and start it. The caller then quits.
pub fn apply() -> Result<(), String> {
    let exe = exe().ok_or("no exe path")?;
    let new = sibling(".new").filter(|p| p.exists()).ok_or("no update downloaded")?;
    #[cfg(windows)]
    {
        let old = sibling(".old").ok_or("no exe path")?;
        let _ = std::fs::remove_file(&old);
        std::fs::rename(&exe, &old).map_err(|e| e.to_string())?;
        if let Err(e) = std::fs::rename(&new, &exe) {
            let _ = std::fs::rename(&old, &exe);
            return Err(e.to_string());
        }
    }
    #[cfg(not(windows))]
    std::fs::rename(&new, &exe).map_err(|e| e.to_string())?;
    std::process::Command::new(&exe).spawn().map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newer_versions_win() {
        assert!(is_newer("0.1.5", "0.1.0"));
        assert!(is_newer("v1.0.0", "0.9.9"));
        assert!(!is_newer("0.1.0", "0.1.0"));
        assert!(!is_newer("0.1.0", "0.1.5"));
        assert!(!is_newer("nightly", "0.1.0"));
    }
}
