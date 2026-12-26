//! Static build info for Sql Server Management Express.

pub const BUILD_VERSION: &str  = "v2.5.19";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "f19b13ec1f49";
pub const BUILD_TIMESTAMP: u64 = 1759287639;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Sql Server Management Express", BUILD_VERSION, BUILD_CHANNEL)
}
