//! Gameplay and startup, above the reusable client library.
// No `#![recursion_limit]` or other inner attribute horizon-mixins doesn't know here: the
// launcher's horizon-mixins then rejects every native mod targeting this crate (#8169).
#![cfg_attr(not(target_os = "android"), forbid(unsafe_code))]
// The Android app (`android/`) calls the activity and the C library.
#![cfg_attr(target_os = "android", deny(unsafe_code))]
extern crate self as horizon_client;
pub use horizon_client_lib::carrier_store;
pub use horizon_client_lib::*;
#[cfg(target_os = "android")]
pub mod android;
#[cfg(target_os = "android")]
#[path = "../../horizon-game/src/look.rs"]
mod android_look;
#[doc(hidden)]
pub mod entry;

// The game's allocator lives in the library, not the executable: the prebuilt game (arismoko/horizon#589) is this crate as a
// dylib, and the allocator must be the one its code and the mods' executable share. The Windows and macOS archives
// build with `system-allocator`: their loaders bind each library to std's own allocator, which everything then
// shares (arismoko/horizon#2394, arismoko/horizon#3877).
#[cfg(not(feature = "system-allocator"))]
#[global_allocator]
static ALLOCATOR: horizon_threads::GameAllocator = horizon_threads::GAME_ALLOCATOR;
pub mod game;
pub mod orb_limits;
pub mod server_impulse;

#[cfg(test)]
mod test_cwd_isolation {
    #[test]
    fn test_binary_starts_in_isolated_game_dir() {
        horizon_threads::test_game_dir::ensure_linked();
        let isolated = horizon_threads::test_game_dir::isolated_dir()
            .expect("test binary should start in a per-binary scratch game directory");
        let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        assert_ne!(
            std::fs::canonicalize(isolated).unwrap_or_else(|_| isolated.to_path_buf()),
            std::fs::canonicalize(manifest).unwrap_or_else(|_| manifest.to_path_buf()),
        );
    }
}

// The desktop launcher's own code for accounts and Mojang's files, shared as
// it is, with the few things it takes from the launcher around it.
#[cfg(target_os = "android")]
#[allow(dead_code)]
#[path = "../../../launcher/src/account.rs"]
mod account;
#[cfg(target_os = "android")]
#[allow(dead_code)]
#[path = "../../../launcher/src/mojang.rs"]
mod mojang;
#[cfg(target_os = "android")]
#[allow(dead_code)]
#[path = "../../../launcher/src/sources.rs"]
mod sources;
#[cfg(target_os = "android")]
use android::backend;

/// The desktop launcher's proxy setting lives in its own settings, which the
/// Android launcher has none of: requests go direct.
#[cfg(target_os = "android")]
mod proxy {
    pub fn agent(builder: ureq::AgentBuilder, _url: &str) -> ureq::AgentBuilder {
        builder
    }
}

/// The launcher's words are English here.
#[cfg(target_os = "android")]
mod i18n {
    pub fn tr(en: &str) -> &str {
        en
    }
    pub fn trf(en: &str, args: &[(&str, &str)]) -> String {
        let mut out = en.to_string();
        for (name, value) in args {
            out = out.replace(&format!("{{{name}}}"), value);
        }
        out
    }
}

/// The player the launcher hands the real game, which the app never starts.
#[cfg(target_os = "android")]
mod java_launch {
    #[allow(dead_code)]
    pub struct Player {
        pub name: String,
        pub uuid: String,
        pub token: String,
        pub xuid: String,
    }
}
