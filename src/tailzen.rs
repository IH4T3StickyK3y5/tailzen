//! Tailzen: RustDesk for connecting only over a Tailscale network.
//!
//! Fills the same maps a RustDesk custom client config fills. Tailscale already does what
//! RustDesk's servers do (finding the peer, hole punching, relaying), so peers connect straight
//! to each other's Tailscale address and RustDesk's ID, relay and update servers are never used.

use base::config::keys;
use hbb_common::config;
use std::collections::HashMap;

pub const APP_NAME: &str = "Tailzen";

/// Tailscale's address ranges (IPv4 CGNAT block and its IPv6 ULA prefix), plus this machine.
const TAILSCALE_WHITELIST: &str = "100.64.0.0/10,fd7a:115c:a1e0::/48,127.0.0.1,::1";

/// A rendezvous server that never answers, so the app never registers with RustDesk's.
const NO_RENDEZVOUS_SERVER: &str = "127.0.0.1";

pub fn apply() {
    *config::APP_NAME.write().unwrap() = APP_NAME.to_owned();

    insert(
        &config::OVERWRITE_SETTINGS,
        &[
            (keys::OPTION_DIRECT_SERVER, "Y"),
            (keys::OPTION_WHITELIST, TAILSCALE_WHITELIST),
            (keys::OPTION_CUSTOM_RENDEZVOUS_SERVER, NO_RENDEZVOUS_SERVER),
            (keys::OPTION_ALLOW_AUTO_UPDATE, "N"),
        ],
    );
    insert(
        &config::DEFAULT_SETTINGS,
        &[
            (keys::OPTION_VERIFICATION_METHOD, "use-permanent-password"),
            (keys::OPTION_APPROVE_MODE, "password"),
            (keys::OPTION_ENABLE_HWCODEC, "Y"),
            (keys::OPTION_ENABLE_LAN_DISCOVERY, "N"),
        ],
    );
    // RustDesk's updater would replace Tailzen with stock RustDesk.
    insert(
        &config::OVERWRITE_LOCAL_SETTINGS,
        &[(keys::OPTION_ENABLE_CHECK_UPDATE, "N")],
    );
    insert(
        &config::DEFAULT_DISPLAY_SETTINGS,
        &[
            (keys::OPTION_KEYBOARD_MODE, "map"),
            (keys::OPTION_IMAGE_QUALITY, "best"),
            (keys::OPTION_CODEC_PREFERENCE, "h264"),
        ],
    );
    insert(
        &config::BUILTIN_SETTINGS,
        &[
            (keys::OPTION_HIDE_SERVER_SETTINGS, "Y"),
            (keys::OPTION_HIDE_PROXY_SETTINGS, "Y"),
            (keys::OPTION_HIDE_WEBSOCKET_SETTINGS, "Y"),
        ],
    );
}

fn insert(map: &std::sync::RwLock<HashMap<String, String>>, values: &[(&str, &str)]) {
    let mut map = map.write().unwrap();
    for (k, v) in values {
        map.insert((*k).to_owned(), (*v).to_owned());
    }
}
