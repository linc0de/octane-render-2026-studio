//! Static build info for Octane Render 2026 Studio.

pub const BUILD_VERSION: &str  = "v4.0.21";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "630051225c52";
pub const BUILD_TIMESTAMP: u64 = 1730562032;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Octane Render 2026 Studio", BUILD_VERSION, BUILD_CHANNEL)
}
