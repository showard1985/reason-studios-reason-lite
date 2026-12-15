//! Static build info for Reason Studios Reason Lite.

pub const BUILD_VERSION: &str  = "v2.4.27";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "6d187585b2ea";
pub const BUILD_TIMESTAMP: u64 = 1796605092;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Reason Studios Reason Lite", BUILD_VERSION, BUILD_CHANNEL)
}
