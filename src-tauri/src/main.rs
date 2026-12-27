// Copyright 2026 Crynta
// Modified in 2026 by christianvanin

// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    #[cfg(target_os = "macos")]
    {
        // Disable macOS press-and-hold character popup, so key repeat works in terminal.
        use objc2::msg_send;
        use objc2_foundation::{ns_string, NSUserDefaults};
        unsafe {
            let defaults = NSUserDefaults::standardUserDefaults();
            let key = ns_string!("ApplePressAndHoldEnabled");
            let _: () = msg_send![&defaults, setBool: false, forKey: key];
        }
    }

    #[cfg(target_os = "windows")]
    {
        let low_gpu = std::env::var_os("APPDATA")
            .map(|p| std::path::PathBuf::from(p).join("app.aerocode.ide").join("low-gpu.flag").exists())
            .unwrap_or(false)
            || std::env::args().any(|a| a == "--disable-gpu");

        if low_gpu {
            std::env::set_var(
                "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
                "--disable-gpu --disable-gpu-compositing --disk-cache-size=16777216 --media-cache-size=8388608 --disable-features=Translate,InterestFeedContentSuggestions,MediaRouter",
            );
        } else {
            // Enable hardware acceleration, smooth scrolling, and GPU rasterization for WebView2
            // while capping disk/media caches to keep RAM usage low on 4 GB machines.
            std::env::set_var(
                "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
                "--enable-gpu-rasterization --enable-smooth-scrolling --disk-cache-size=33554432 --media-cache-size=16777216 --disable-features=Translate,InterestFeedContentSuggestions,MediaRouter --enable-features=ResourceScheduler",
            );
        }
    }

    taucode_lib::run()
}
