//! Checks GitHub for a newer stable release (one request at startup, can be turned off).

use serde::Deserialize;
use std::time::Duration;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

/// The page the UI opens; never a URL taken from the response.
pub const RELEASES_URL: &str = "https://github.com/pinkyBOZZ/PS-Package-Pusher/releases/latest";

const API_URL: &str = "https://api.github.com/repos/pinkyBOZZ/PS-Package-Pusher/releases/latest";
const MAX_BODY: u64 = 1024 * 1024;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

/// Blocking, call from a background thread. `Ok(Some(v))` when a newer stable release exists.
pub fn check() -> Result<Option<String>, String> {
    let body = fetch(API_URL)?;
    let release: Release = serde_json::from_str(&body).map_err(|e| format!("release JSON: {e}"))?;
    Ok(newer(&release.tag_name, env!("CARGO_PKG_VERSION")))
}

fn fetch(url: &str) -> Result<String, String> {
    // Native TLS so the Windows certificate store decides trust, not bundled roots.
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .https_only(true)
        .timeout_connect(Some(Duration::from_secs(5)))
        .timeout_global(Some(Duration::from_secs(10)))
        .user_agent("ps-package-pusher")
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .into();
    let mut resp = agent
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("update check: {e}"))?;
    resp.body_mut()
        .with_config()
        .limit(MAX_BODY)
        .read_to_string()
        .map_err(|e| format!("update check: {e}"))
}

/// Parses `[v]major.minor.patch[-pre]` strictly; the bool says whether a pre-release suffix is present.
fn parse(tag: &str) -> Option<((u32, u32, u32), bool)> {
    let tag = tag.strip_prefix('v').unwrap_or(tag);
    let (core, pre) = match tag.split_once('-') {
        Some((core, pre)) => (core, Some(pre)),
        None => (tag, None),
    };
    if pre.is_some_and(|p| {
        p.is_empty()
            || !p
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
    }) {
        return None;
    }
    let mut parts = core.split('.');
    let mut num = || -> Option<u32> {
        let p = parts.next()?;
        if p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        p.parse().ok()
    };
    let v = (num()?, num()?, num()?);
    if parts.next().is_some() {
        return None;
    }
    Some((v, pre.is_some()))
}

/// Returns the latest version (rebuilt from numbers, never raw network text) if it beats `current`.
fn newer(latest_tag: &str, current: &str) -> Option<String> {
    let (latest, latest_pre) = parse(latest_tag)?;
    let (cur, cur_pre) = parse(current)?;
    if latest_pre {
        return None;
    }
    let is_newer = latest > cur || (latest == cur && cur_pre);
    is_newer.then(|| format!("{}.{}.{}", latest.0, latest.1, latest.2))
}

#[cfg(test)]
mod tests {
    use super::newer;

    #[test]
    fn newer_compares_numbers() {
        assert_eq!(newer("v1.2.0", "1.1.1"), Some("1.2.0".into()));
        assert_eq!(newer("v1.2.0", "1.2.0"), None);
        assert_eq!(newer("v1.1.0", "1.2.0"), None);
        assert_eq!(newer("v1.10.0", "1.9.0"), Some("1.10.0".into()));
    }

    #[test]
    fn newer_handles_pre_releases() {
        assert_eq!(newer("v1.2.0", "1.2.0-rc.1"), Some("1.2.0".into()));
        assert_eq!(newer("v1.1.1", "1.2.0-rc.1"), None);
        assert_eq!(newer("v1.2.0-rc.1", "1.1.1"), None);
    }

    #[test]
    fn newer_rejects_garbage() {
        for tag in [
            "",
            "v",
            "1.2",
            "1.2.3.4",
            "v1.2.x",
            "99999999999.0.0",
            "1.2.0-",
        ] {
            assert_eq!(newer(tag, "1.1.1"), None, "tag {tag:?}");
        }
    }
}
