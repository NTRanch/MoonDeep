//! Host binary for the MoonDeep Slint prototype — the desktop
//! development surface. The phone build uses the cdylib
//! `android_main` entry in the library instead, rooted at the
//! app's private data path.

use std::path::PathBuf;

fn main() -> Result<(), slint::PlatformError> {
    let data_dir = std::env::var_os("MOONDEEP_SLINT_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let home = std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."));
            home.join(".local/share/moondeep-slint")
        });
    moondeep_slint::run(data_dir)
}
