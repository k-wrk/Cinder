use crate::types::CleanupItem;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::thread;

pub fn clean_spotify(dry_run: bool) -> (String, Result<(), String>) {
    let home = dirs::home_dir().unwrap_or_default();
    let paths = [
        home.join("Library/Caches/com.spotify.client"),
        home.join("Library/Application Support/Spotify/PersistentCache"),
    ];
    for p in paths {
        let _ = super::move_to_trash(p, dry_run);
    }
    ("Spotify caches cleaned".to_string(), Ok(()))
}

pub fn clean_slack(dry_run: bool) -> (String, Result<(), String>) {
    let home = dirs::home_dir().unwrap_or_default();
    let paths = [
        home.join("Library/Application Support/Slack/Cache"),
        home.join("Library/Application Support/Slack/Code Cache"),
        home.join("Library/Caches/com.tinyspeck.slackmacgap"),
    ];
    for p in paths {
        let _ = super::move_to_trash(p, dry_run);
    }
    ("Slack caches cleaned".to_string(), Ok(()))
}

pub fn clean_discord(dry_run: bool) -> (String, Result<(), String>) {
    let home = dirs::home_dir().unwrap_or_default();
    let paths = [
        home.join("Library/Application Support/discord/Cache"),
        home.join("Library/Application Support/discord/Code Cache"),
        home.join("Library/Caches/com.hnc.Discord"),
    ];
    for p in paths {
        let _ = super::move_to_trash(p, dry_run);
    }
    ("Discord caches cleaned".to_string(), Ok(()))
}

pub fn clean_user_logs(dry_run: bool) -> (String, Result<(), String>) {
    let home = dirs::home_dir().unwrap_or_default();
    let logs_dir = home.join("Library/Logs");
    if let Ok(entries) = fs::read_dir(&logs_dir) {
        for entry in entries.filter_map(|e| e.ok()) {
            let name = entry.file_name().to_string_lossy().to_string();
            if name == "DiagnosticReports" {
                continue;
            }
            let _ = super::move_to_trash(entry.path(), dry_run);
        }
    }
    ("User logs cleaned".to_string(), Ok(()))
}

pub fn clean_orphan_containers(dry_run: bool) -> (String, Result<(), String>) {
    let (msg, res) = super::containers::clean_orphan_containers(dry_run);
    (msg, res.map_err(|e| e.to_string()))
}

pub fn clean_thunderbird(dry_run: bool) -> (String, Result<(), String>) {
    let home = dirs::home_dir().unwrap_or_default();
    let tb_cache = home.join("Library/Caches/Thunderbird");
    if tb_cache.exists() {
        let _ = super::move_to_trash(tb_cache, dry_run);
    }
    ("Thunderbird cache cleared".to_string(), Ok(()))
}

pub fn initial_items() -> Vec<CleanupItem> {
    let home = dirs::home_dir().unwrap_or_default();
    vec![
        CleanupItem {
            id: "snapshots".to_string(),
            name: "Time Machine Local Snapshots".to_string(),
            path: PathBuf::from("tm_snapshots"),
            size: 0,
            scanned: false,
            selected: true,
            custom_clean: Some(|dry_run| {
                if !dry_run {
                    let _ = Command::new("tmutil").args(["deletelocalsnapshots", "/"]).output();
                }
                ("Snapshots cleared".to_string(), Ok(()))
            }),
        },
        CleanupItem {
            id: "spotify".to_string(),
            name: "Spotify Cache".to_string(),
            path: home.join("Library/Caches/com.spotify.client"),
            size: 0,
            scanned: false,
            selected: true,
            custom_clean: Some(clean_spotify),
        },
        CleanupItem {
            id: "slack".to_string(),
            name: "Slack Cache".to_string(),
            path: home.join("Library/Application Support/Slack/Cache"),
            size: 0,
            scanned: false,
            selected: true,
            custom_clean: Some(clean_slack),
        },
        CleanupItem {
            id: "discord".to_string(),
            name: "Discord Cache".to_string(),
            path: home.join("Library/Application Support/discord/Cache"),
            size: 0,
            scanned: false,
            selected: true,
            custom_clean: Some(clean_discord),
        },
        CleanupItem {
            id: "telegram".to_string(),
            name: "Telegram Cache & Media".to_string(),
            path: home.join("Library/Group Containers/5U85Y5W795.ru.keepcoder.Telegram"),
            size: 0,
            scanned: false,
            selected: true,
            custom_clean: None,
        },
        CleanupItem {
            id: "mail_downloads".to_string(),
            name: "Apple Mail Downloads & Attachments".to_string(),
            path: home.join("Library/Containers/com.apple.mail/Data/Library/Mail Downloads"),
            size: 0,
            scanned: false,
            selected: true,
            custom_clean: None,
        },
        CleanupItem {
            id: "diagnostic_reports".to_string(),
            name: "macOS Diagnostic / Crash Reports".to_string(),
            path: home.join("Library/Logs/DiagnosticReports"),
            size: 0,
            scanned: false,
            selected: true,
            custom_clean: None,
        },
        CleanupItem {
            id: "user_logs".to_string(),
            name: "User Cache Logs".to_string(),
            path: home.join("Library/Logs"),
            size: 0,
            scanned: false,
            selected: true,
            custom_clean: Some(clean_user_logs),
        },
        CleanupItem {
            id: "containers".to_string(),
            name: "Orphan Containers (Third-Party)".to_string(),
            path: PathBuf::from("containers_scan"),
            size: 0,
            scanned: false,
            selected: true,
            custom_clean: Some(clean_orphan_containers),
        },
        CleanupItem {
            id: "thunderbird".to_string(),
            name: "Thunderbird Email Caches".to_string(),
            path: home.join("Library/Caches/Thunderbird"),
            size: 0,
            scanned: false,
            selected: true,
            custom_clean: Some(clean_thunderbird),
        },
    ]
}

pub fn get_spotify_size() -> u64 {
    let home = dirs::home_dir().unwrap_or_default();
    super::dir_size(home.join("Library/Caches/com.spotify.client"))
        + super::dir_size(home.join("Library/Application Support/Spotify/PersistentCache"))
}

pub fn get_slack_size() -> u64 {
    let home = dirs::home_dir().unwrap_or_default();
    super::dir_size(home.join("Library/Application Support/Slack/Cache"))
        + super::dir_size(home.join("Library/Application Support/Slack/Code Cache"))
        + super::dir_size(home.join("Library/Caches/com.tinyspeck.slackmacgap"))
}

pub fn get_discord_size() -> u64 {
    let home = dirs::home_dir().unwrap_or_default();
    super::dir_size(home.join("Library/Application Support/discord/Cache"))
        + super::dir_size(home.join("Library/Application Support/discord/Code Cache"))
        + super::dir_size(home.join("Library/Caches/com.hnc.Discord"))
}

pub fn get_user_logs_size() -> u64 {
    let home = dirs::home_dir().unwrap_or_default();
    let logs_dir = home.join("Library/Logs");
    let diag_dir = home.join("Library/Logs/DiagnosticReports");
    let logs_size = super::dir_size(logs_dir);
    let diag_size = super::dir_size(diag_dir);
    logs_size.saturating_sub(diag_size)
}

/// Scans all given general cleanup items concurrently and returns the populated items.
pub fn scan_general_items_from(mut items: Vec<CleanupItem>) -> Vec<CleanupItem> {
    let mut handles = Vec::new();
    for mut item in items.drain(..) {
        let handle = thread::spawn(move || {
            let size = if item.id == "containers" {
                super::containers::get_orphan_containers_size()
            } else if item.id == "snapshots" {
                let out = Command::new("tmutil")
                    .args(["listlocalsnapshots", "/"])
                    .output();
                let count = match out {
                    Ok(o) => {
                        let text = String::from_utf8_lossy(&o.stdout);
                        text.lines().filter(|l| l.contains("com.apple.TimeMachine")).count()
                    }
                    Err(_) => 0,
                };
                (count as u64) * 1500 * 1024 * 1024
            } else if item.id == "brew" {
                200 * 1024 * 1024
            } else if item.id == "spotify" {
                get_spotify_size()
            } else if item.id == "slack" {
                get_slack_size()
            } else if item.id == "discord" {
                get_discord_size()
            } else if item.id == "user_logs" {
                get_user_logs_size()
            } else {
                super::dir_size(&item.path)
            };
            item.size = size;
            item.scanned = true;
            item
        });
        handles.push(handle);
    }

    let mut scanned_items = Vec::new();
    for h in handles {
        if let Ok(item) = h.join() {
            scanned_items.push(item);
        }
    }
    scanned_items
}

/// Convenience helper that builds `initial_items()` and scans them all concurrently.
pub fn scan_general_items() -> Vec<CleanupItem> {
    scan_general_items_from(initial_items())
}
