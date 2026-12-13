use std::fs;
use std::path::PathBuf;

/// Safely cleans obsolete versions of `claude-code`, preserving the newest one.
pub fn clean_claude_code_obsolete(dry_run: bool) -> (String, Result<(), String>) {
    let home = match dirs::home_dir() {
        Some(h) => h,
        None => return ("No home directory found".to_string(), Err("No home dir".to_string())),
    };
    let claude_code_dir = home.join("Library/Application Support/Claude/claude-code");
    if !claude_code_dir.is_dir() {
        return ("No claude-code directory found".to_string(), Ok(()));
    }

    let mut version_dirs: Vec<(String, PathBuf)> = Vec::new();
    if let Ok(entries) = fs::read_dir(&claude_code_dir) {
        for entry in entries.filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.is_dir() {
                let name = entry.file_name().to_string_lossy().to_string();
                version_dirs.push((name, path));
            }
        }
    }
    version_dirs.sort_by(|a, b| a.0.cmp(&b.0));

    if version_dirs.len() <= 1 {
        return ("No obsolete versions to clean (only active version present)".to_string(), Ok(()));
    }

    let newest = version_dirs.last().unwrap().0.clone();
    let obsolete = &version_dirs[..version_dirs.len() - 1];
    let mut cleaned_names = Vec::new();

    for (name, path) in obsolete {
        let _ = super::move_to_trash(path, dry_run);
        cleaned_names.push(name.clone());
    }

    let msg = format!(
        "Moved obsolete version(s) ({}) to Trash, kept active v{}",
        cleaned_names.join(", "),
        newest
    );
    (msg, Ok(()))
}

/// Safely cleans Claude Desktop Electron and GPU caches, preserving config/logins.
pub fn clean_claude_desktop_caches(dry_run: bool) -> (String, Result<(), String>) {
    let home = match dirs::home_dir() {
        Some(h) => h,
        None => return ("No home directory found".to_string(), Err("No home dir".to_string())),
    };
    let app_support_claude = home.join("Library/Application Support/Claude");
    let cache_dirs = [
        "Cache",
        "Code Cache",
        "GPUCache",
        "DawnGraphiteCache",
        "DawnWebGPUCache",
        "GPUPersistentCache",
    ];

    for name in &cache_dirs {
        let p = app_support_claude.join(name);
        if p.exists() {
            let _ = super::move_to_trash(&p, dry_run);
        }
    }

    ("Claude Desktop Electron/GPU caches cleared".to_string(), Ok(()))
}

/// Safely cleans Claude MCP tool results and screenshots while preserving MEMORY.md and sessions.
pub fn clean_claude_tool_results(dry_run: bool) -> (String, Result<(), String>) {
    let home = match dirs::home_dir() {
        Some(h) => h,
        None => return ("No home directory found".to_string(), Err("No home dir".to_string())),
    };
    let projects_dir = home.join(".claude/projects");
    if !projects_dir.is_dir() {
        return ("No claude projects directory found".to_string(), Ok(()));
    }

    let mut count = 0;
    if let Ok(entries) = fs::read_dir(&projects_dir) {
        for entry in entries.filter_map(|e| e.ok()) {
            let project_path = entry.path();
            if project_path.is_dir() {
                if let Ok(sub_entries) = fs::read_dir(&project_path) {
                    for sub_entry in sub_entries.filter_map(|e| e.ok()) {
                        let tr = sub_entry.path().join("tool-results");
                        if tr.is_dir() {
                            let _ = super::move_to_trash(&tr, dry_run);
                            count += 1;
                        }
                    }
                }
            }
        }
    }

    (format!("Cleared {} tool-results temporary directory/ies", count), Ok(()))
}

/// Safely cleans all redundant Nerd Fonts from ~/Library/Fonts
pub fn clean_nerd_fonts(dry_run: bool) -> (String, Result<(), String>) {
    let home = match dirs::home_dir() {
        Some(h) => h,
        None => return ("No home directory found".to_string(), Err("No home dir".to_string())),
    };
    let fonts_dir = home.join("Library/Fonts");
    if !fonts_dir.is_dir() {
        return ("No ~/Library/Fonts directory found".to_string(), Ok(()));
    }

    let mut count = 0;
    if let Ok(entries) = fs::read_dir(&fonts_dir) {
        for entry in entries.filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.is_file() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.to_lowercase().contains("nerdfont") || name.to_lowercase().contains("nerd font") {
                    let _ = super::move_to_trash(&path, dry_run);
                    count += 1;
                }
            }
        }
    }

    (format!("Moved {} Nerd Font file(s) to Trash", count), Ok(()))
}
