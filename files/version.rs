//! Static build info for Peachtree Pro 2010 Legacy.

pub const BUILD_VERSION: &str  = "v2.8.27";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "456c39412dbe";
pub const BUILD_TIMESTAMP: u64 = 1795429196;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Peachtree Pro 2010 Legacy", BUILD_VERSION, BUILD_CHANNEL)
}
