//! Self-update from this repository's GitHub releases. The binary is checksum-verified, kept as
//! `<exe>.new`, and swapped in when the user clicks "Restart" in the topbar.

use sha2::{Digest, Sha256};
use std::io::Read;
use std::time::Duration;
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

pub fn cleanup() {
    if let Some(p) = sibling(".old") {
        let _ = std::fs::remove_file(p);
    }
}

// Use the system TLS stack on Windows and macOS. Linux keeps rustls so
// the standalone download does not require a particular OpenSSL version.
fn update_agent() -> Result<ureq::Agent, String> {
    let builder = ureq::AgentBuilder::new().user_agent("LuaProtect-Desktop");
    #[cfg(any(windows, target_os = "macos"))]
    let builder = {
        let tls = ureq::native_tls::TlsConnector::new().map_err(|e| e.to_string())?;
        builder.tls_connector(std::sync::Arc::new(tls))
    };
    Ok(builder.build())
}

fn get(agent: &ureq::Agent, url: &str) -> Result<ureq::Response, String> {
    agent.get(url)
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

#[derive(Default)]
pub struct UpdateCheck {
    etag: Option<String>,
    failures: u32,
}

impl UpdateCheck {
    pub fn run(&mut self) -> Result<Option<String>, String> {
        self.fetch(&format!("https://api.github.com/repos/{REPO}/releases/latest"))
    }

    fn fetch(&mut self, url: &str) -> Result<Option<String>, String> {
        let agent = update_agent()?;
        let mut request = agent.get(url)
            .set("Accept", "application/vnd.github+json")
            .timeout(Duration::from_secs(15));
        if let Some(tag) = &self.etag {
            request = request.set("If-None-Match", tag);
        }
        let response = request.call().map_err(|e| e.to_string())?;
        if response.status() == 304 {
            return Ok(None);
        }
        let etag = response.header("ETag").map(str::to_owned);
        let release = response.into_json().map_err(|e| e.to_string())?;
        // Never cache a failed staging attempt: a 304 would prevent retrying it.
        let result = stage(&agent, release)?;
        self.etag = etag;
        Ok(result)
    }

    pub fn delay(&mut self, failed: bool) -> Duration {
        self.failures = if failed { (self.failures + 1).min(4) } else { 0 };
        Duration::from_secs((300u64 << self.failures).min(3600))
    }
}

fn stage(agent: &ureq::Agent, release: serde_json::Value) -> Result<Option<String>, String> {
    let tag = release["tag_name"].as_str().ok_or("no tag")?;
    let version = tag.trim_start_matches('v').to_string();
    if !is_newer(&version, VERSION) {
        return Ok(None);
    }
    let bin_url = asset_url(&release, ASSET).ok_or("no asset for this platform")?;
    let sum_url = asset_url(&release, &format!("{ASSET}.sha256")).ok_or("no checksum")?;

    let sum = get(agent, &sum_url)?.into_string().map_err(|e| e.to_string())?;
    let want = sum.split_whitespace().next().unwrap_or("").to_ascii_lowercase();
    let mut bytes = Vec::new();
    get(agent, &bin_url)?.into_reader().take(MAX_BYTES).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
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
    std::process::Command::new(&exe).arg("--updated").spawn().map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires access to the public GitHub release"]
    fn live_update_transport() {
        let agent = update_agent().unwrap();
        let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
        let release: serde_json::Value = get(&agent, &url).unwrap().into_json().unwrap();
        let url = asset_url(&release, ASSET).unwrap();
        let checksum = asset_url(&release, &format!("{ASSET}.sha256")).unwrap();
        let sum = get(&agent, &checksum).unwrap().into_string().unwrap();
        let mut bytes = Vec::new();
        get(&agent, &url).unwrap().into_reader().take(MAX_BYTES).read_to_end(&mut bytes).unwrap();
        assert_eq!(format!("{:x}", Sha256::digest(bytes)), sum.split_whitespace().next().unwrap());
    }

    #[test]
    fn background_schedule_recovers_after_errors() {
        let mut check = UpdateCheck::default();
        for (error, minutes) in [(false, 5), (true, 10), (true, 20), (true, 40), (true, 60), (true, 60), (false, 5)] {
            assert_eq!(check.delay(error), Duration::from_secs(minutes * 60));
        }
    }

    #[test]
    fn conditional_check_retries_incomplete_releases() {
        use std::{io::Write, net::TcpListener};
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/latest", server.local_addr().unwrap());
        let thread = std::thread::spawn(move || {
            for (status, body, cached) in [
                ("200 OK", r#"{"tag_name":"v999.0.0"}"#, false),
                ("200 OK", r#"{"tag_name":"v0.0.0"}"#, false),
                ("304 Not Modified", "", true),
            ] {
                let (mut client, _) = server.accept().unwrap();
                let mut reader = std::io::BufReader::new(&client);
                let mut headers = String::new();
                use std::io::BufRead;
                while !headers.ends_with("\r\n\r\n") {
                    assert!(reader.read_line(&mut headers).unwrap() > 0);
                }
                assert_eq!(headers.to_ascii_lowercase().contains("if-none-match: \"test\""), cached);
                write!(client,"HTTP/1.1 {status}\r\nETag: \"test\"\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
            }
        });
        let mut check = UpdateCheck::default();
        assert!(check.fetch(&url).is_err());
        assert_eq!(check.fetch(&url).unwrap(), None);
        assert_eq!(check.fetch(&url).unwrap(), None);
        thread.join().unwrap();
    }

    #[test]
    fn newer_versions_win() {
        assert!(is_newer("0.1.5", "0.1.0"));
        assert!(is_newer("v1.0.0", "0.9.9"));
        assert!(!is_newer("0.1.0", "0.1.0"));
        assert!(!is_newer("0.1.0", "0.1.5"));
        assert!(!is_newer("nightly", "0.1.0"));
    }
}
