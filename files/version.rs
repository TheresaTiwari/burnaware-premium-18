//! Static build info for Burnaware Premium 18.

pub const BUILD_VERSION: &str  = "v4.8.8";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "bb80f810da44";
pub const BUILD_TIMESTAMP: u64 = 1707373955;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Burnaware Premium 18", BUILD_VERSION, BUILD_CHANNEL)
}
