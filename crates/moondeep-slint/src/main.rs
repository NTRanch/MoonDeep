//! Host binary for the MoonDeep Slint prototype — the desktop
//! development surface. The phone build uses the cdylib
//! `android_main` entry in the library instead, rooted at the
//! app's private data path.

// On Windows, ship as a GUI-subsystem binary: no console window
// trails the game. Inert on every other platform.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use std::path::PathBuf;

fn main() -> Result<(), slint::PlatformError> {
    let data_dir = std::env::var_os("MOONDEEP_SLINT_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            // HOME on Linux/macOS; USERPROFILE on Windows, where
            // HOME is normally unset (without it the data dir
            // would land in the launch directory).
            let home = std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."));
            home.join(".local/share/moondeep-slint")
        });
    moondeep_slint::run(data_dir)
}
