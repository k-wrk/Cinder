use crate::scanners;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScanCategory {
    SmartScan,
    General,
    DevTools,
    Projects,
    Browsers,
    AiModels,
    AppSupport,
    Docker,
    Documents,
    Apps,
}

impl ScanCategory {
    pub const ALL: &'static [ScanCategory] = &[
        ScanCategory::SmartScan,
        ScanCategory::General,
        ScanCategory::DevTools,
        ScanCategory::Projects,
        ScanCategory::Browsers,
        ScanCategory::AiModels,
        ScanCategory::AppSupport,
        ScanCategory::Docker,
        ScanCategory::Documents,
        ScanCategory::Apps,
    ];

    pub fn key(&self) -> &'static str {
        match self {
            ScanCategory::SmartScan => "all",
            ScanCategory::General => "general",
            ScanCategory::DevTools => "devtools",
            ScanCategory::Projects => "projects",
            ScanCategory::Browsers => "browsers",
            ScanCategory::AiModels => "aimodels",
            ScanCategory::AppSupport => "appsupport",
            ScanCategory::Docker => "docker",
            ScanCategory::Documents => "documents",
            ScanCategory::Apps => "apps",
        }
    }

    pub fn title(&self) -> &'static str {
        match self {
            ScanCategory::SmartScan => "Smart Scan",
            ScanCategory::General => "System & App Caches",
            ScanCategory::DevTools => "Developer Tools",
            ScanCategory::Projects => "Project Artifacts",
            ScanCategory::Browsers => "Browser Caches",
            ScanCategory::AiModels => "AI Models & Caches",
            ScanCategory::AppSupport => "App Support & Orphans",
            ScanCategory::Docker => "Docker & VMs",
            ScanCategory::Documents => "Largest Files",
            ScanCategory::Apps => "Unused Applications",
        }
    }

    pub fn subtitle(&self) -> &'static str {
        match self {
            ScanCategory::SmartScan => "Full system & developer caches overview",
            ScanCategory::General => "Spotify, Slack, Discord, Mail, Logs & Containers",
            ScanCategory::DevTools => "Xcode, Cargo, Gradle, npm, pnpm, Homebrew, Claude",
            ScanCategory::Projects => "target/, node_modules/, .venv/, dist/ across workspaces",
            ScanCategory::Browsers => "Chrome, Arc, Brave, Safari, Firefox, Zen",
            ScanCategory::AiModels => "Ollama local models & Hugging Face caches",
            ScanCategory::AppSupport => "Application Support data & orphan folders",
            ScanCategory::Docker => "Docker images, volumes & VM disk images",
            ScanCategory::Documents => "Top 50 largest files in Documents & Downloads",
            ScanCategory::Apps => "Large applications unused for >30 days & bulky casks",
        }
    }

    pub fn icon_glyph(&self) -> &'static str {
        use egui_phosphor::regular;
        match self {
            ScanCategory::SmartScan => regular::SPARKLE,
            ScanCategory::General => regular::BROOM,
            ScanCategory::DevTools => regular::CODE,
            ScanCategory::Projects => regular::FOLDER_SIMPLE,
            ScanCategory::Browsers => regular::GLOBE,
            ScanCategory::AiModels => regular::CPU,
            ScanCategory::AppSupport => regular::ARCHIVE,
            ScanCategory::Docker => regular::PACKAGE,
            ScanCategory::Documents => regular::FILE_TEXT,
            ScanCategory::Apps => regular::APP_WINDOW,
        }
    }
}

pub fn category_display_name(category_key: &str) -> &'static str {
    match category_key {
        "general" => "System & Caches",
        "devtools" => "DevTools",
        "projects" => "Projects",
        "browsers" => "Browsers",
        "aimodels" => "AI Models",
        "appsupport" => "App Support",
        "docker" => "Docker",
        "documents" => "Largest Files",
        "apps" => "Applications",
        _ => "Other",
    }
}

#[derive(Debug, Clone)]
pub struct CleanableItem {
    pub id: String,
    pub name: String,
    pub category: String,
    pub subcategory: Option<String>,
    pub path: String,
    pub size_bytes: u64,
    pub size_formatted: String,
    pub safe_to_clean: bool,
    pub action_type: String,
}

impl CleanableItem {
    pub fn unique_key(&self) -> String {
        format!("{}:{}:{}", self.category, self.id, self.path)
    }

    pub fn path_buf(&self) -> PathBuf {
        PathBuf::from(&self.path)
    }
}

#[derive(Debug, Clone)]
pub struct ScanResult {
    pub category: ScanCategory,
    pub total_size_bytes: u64,
    pub total_size_formatted: String,
    pub duration_ms: u128,
    pub items: Vec<CleanableItem>,
}

#[derive(Debug, Clone)]
pub struct CleanResult {
    pub dry_run: bool,
    pub freed_bytes: u64,
    pub freed_formatted: String,
    pub cleaned_count: usize,
    pub success: bool,
    pub messages: Vec<String>,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct DiskInfo {
    pub mount_point: String,
    pub total_bytes: u64,
    pub total_formatted: String,
    pub available_bytes: u64,
    pub available_formatted: String,
    pub used_bytes: u64,
    pub used_formatted: String,
    pub used_percent: f64,
}

fn slugify(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev_underscore = false;
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_underscore = false;
        } else if !prev_underscore && !out.is_empty() {
            out.push('_');
            prev_underscore = true;
        }
    }
    out.trim_end_matches('_').to_string()
}

fn make_item(
    id: String,
    name: String,
    category: &str,
    subcategory: Option<String>,
    path: &Path,
    size_bytes: u64,
    safe_to_clean: bool,
    action_type: &str,
) -> CleanableItem {
    CleanableItem {
        id,
        name,
        category: category.to_string(),
        subcategory,
        path: path.to_string_lossy().to_string(),
        size_bytes,
        size_formatted: scanners::format_size(size_bytes),
        safe_to_clean,
        action_type: action_type.to_string(),
    }
}

pub fn scan_category_items(category: ScanCategory) -> Vec<CleanableItem> {
    match category {
        ScanCategory::General => scanners::general::scan_general_items()
            .into_iter()
            .filter(|it| it.size > 0)
            .map(|it| {
                let action_type = if it.id == "snapshots" {
                    "CLI"
                } else if it.custom_clean.is_some() {
                    "SAFE CLEAN"
                } else {
                    "TRASH"
                };
                make_item(
                    it.id,
                    it.name,
                    "general",
                    None,
                    &it.path,
                    it.size,
                    true,
                    action_type,
                )
            })
            .collect(),
        ScanCategory::DevTools => scanners::devtools::scan_dev_tools()
            .into_iter()
            .map(|it| {
                make_item(
                    it.id,
                    it.name,
                    "devtools",
                    None,
                    &it.path,
                    it.size,
                    true,
                    it.action_type,
                )
            })
            .collect(),
        ScanCategory::Projects => {
            let mut items: Vec<CleanableItem> = scanners::projects::scan_project_artifacts()
                .into_iter()
                .map(|it| {
                    let display_name = it
                        .path
                        .parent()
                        .and_then(|p| p.file_name())
                        .zip(it.path.file_name())
                        .map(|(proj, dir)| {
                            format!("{}/{}", proj.to_string_lossy(), dir.to_string_lossy())
                        })
                        .unwrap_or_else(|| it.path.to_string_lossy().to_string());
                    make_item(
                        format!("project:{}", it.path.to_string_lossy()),
                        display_name,
                        "projects",
                        Some(it.kind),
                        &it.path,
                        it.size,
                        true,
                        "TRASH",
                    )
                })
                .collect();
            items.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
            items
        }
        ScanCategory::Browsers => scanners::browsers::scan_browsers()
            .into_iter()
            .map(|it| {
                make_item(
                    format!("browser:{}", slugify(&it.name)),
                    it.name,
                    "browsers",
                    None,
                    &it.path,
                    it.size,
                    true,
                    "TRASH",
                )
            })
            .collect(),
        ScanCategory::AiModels => scanners::aimodels::scan_ai_models()
            .into_iter()
            .map(|it| {
                let action_type = if it.source == "Ollama" {
                    "SAFE CLEAN"
                } else {
                    "TRASH"
                };
                make_item(
                    it.id,
                    it.name,
                    "aimodels",
                    Some(it.source.to_string()),
                    &it.path,
                    it.size,
                    false,
                    action_type,
                )
            })
            .collect(),
        ScanCategory::Apps => scanners::apps::scan_apps()
            .into_iter()
            .map(|it| {
                let sub = if it.path.to_string_lossy().contains("Caskroom") {
                    "Homebrew Cask"
                } else {
                    "macOS Application"
                };
                make_item(
                    format!("app:{}", it.path.to_string_lossy()),
                    it.name,
                    "apps",
                    Some(sub.to_string()),
                    &it.path,
                    it.size,
                    false,
                    "UNINSTALL",
                )
            })
            .collect(),
        ScanCategory::AppSupport => scanners::appsupport::scan_app_support()
            .into_iter()
            .map(|it| {
                make_item(
                    format!("appsupport:{}", it.path.to_string_lossy()),
                    it.name,
                    "appsupport",
                    Some(if it.orphan { "Orphan" } else { "Installed" }.to_string()),
                    &it.path,
                    it.size,
                    it.orphan,
                    "TRASH",
                )
            })
            .collect(),
        ScanCategory::Docker => scanners::docker::scan_docker()
            .into_iter()
            .map(|it| {
                let action_type = if it.custom_clean.is_some() {
                    "CLI"
                } else {
                    "TRASH"
                };
                let safe = it.id != "vm_storage";
                make_item(
                    it.id,
                    it.name,
                    "docker",
                    None,
                    &it.path,
                    it.size,
                    safe,
                    action_type,
                )
            })
            .collect(),
        ScanCategory::Documents => scanners::documents::scan_documents()
            .into_iter()
            .map(|it| {
                let name = it
                    .path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| it.path.to_string_lossy().to_string());
                let sub = it
                    .path
                    .parent()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().to_string());
                make_item(
                    format!("doc:{}", it.path.to_string_lossy()),
                    name,
                    "documents",
                    sub,
                    &it.path,
                    it.size,
                    false,
                    "TRASH",
                )
            })
            .collect(),
        ScanCategory::SmartScan => {
            let categories = [
                ScanCategory::General,
                ScanCategory::DevTools,
                ScanCategory::Browsers,
                ScanCategory::AiModels,
                ScanCategory::AppSupport,
                ScanCategory::Docker,
                ScanCategory::Documents,
                ScanCategory::Apps,
            ];
            let handles: Vec<_> = categories
                .iter()
                .map(|&cat| thread::spawn(move || scan_category_items(cat)))
                .collect();

            let mut all_items = Vec::new();
            for handle in handles {
                if let Ok(mut part) = handle.join() {
                    all_items.append(&mut part);
                }
            }
            all_items.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
            all_items
        }
    }
}

pub fn run_scan(category: ScanCategory) -> ScanResult {
    let start = Instant::now();
    let mut items = scan_category_items(category);
    items.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    let total_size_bytes: u64 = items.iter().map(|i| i.size_bytes).sum();
    let duration_ms = start.elapsed().as_millis();

    ScanResult {
        category,
        total_size_bytes,
        total_size_formatted: scanners::format_size(total_size_bytes),
        duration_ms,
        items,
    }
}

#[derive(Debug, Clone)]
pub struct CleanProgress {
    pub current: usize,
    pub total: usize,
    pub current_item: String,
    pub freed_bytes: u64,
}

#[derive(Debug, Clone)]
pub struct TrashEmptyResult {
    pub freed_bytes: u64,
    pub freed_formatted: String,
    pub removed_count: usize,
    pub errors: Vec<String>,
}

pub fn run_clean_items(items: &[CleanableItem], dry_run: bool) -> CleanResult {
    run_clean_items_with_progress(items, dry_run, |_| {})
}

pub fn run_clean_items_with_progress<F>(
    items: &[CleanableItem],
    dry_run: bool,
    mut on_progress: F,
) -> CleanResult
where
    F: FnMut(CleanProgress),
{
    let total = items.len();
    let mut processed: usize = 0;
    let mut freed_bytes: u64 = 0;
    let mut cleaned_count: usize = 0;
    let mut messages: Vec<String> = Vec::new();
    let mut errors: Vec<String> = Vec::new();

    // Group IDs for categories with custom cleaners; trash direct paths for path-based categories
    let mut ids_by_cat: HashMap<&str, HashSet<String>> = HashMap::new();
    let mut direct_items: Vec<&CleanableItem> = Vec::new();

    for item in items {
        match item.category.as_str() {
            "general" | "devtools" | "docker" | "aimodels" => {
                ids_by_cat
                    .entry(item.category.as_str())
                    .or_default()
                    .insert(item.id.clone());
            }
            _ => {
                direct_items.push(item);
            }
        }
    }

    for (cat, mut remaining_ids) in ids_by_cat {
        clean_category_by_ids_with_progress(
            cat,
            &mut remaining_ids,
            dry_run,
            total,
            &mut processed,
            &mut freed_bytes,
            &mut cleaned_count,
            &mut messages,
            &mut errors,
            &mut on_progress,
        );
        for missing_id in remaining_ids {
            processed = (processed + 1).min(total);
            errors.push(format!("Item '{}' not found during cleanup", missing_id));
            on_progress(CleanProgress {
                current: processed,
                total,
                current_item: missing_id,
                freed_bytes,
            });
        }
    }

    for item in direct_items {
        on_progress(CleanProgress {
            current: processed,
            total,
            current_item: item.name.clone(),
            freed_bytes,
        });
        clean_single_path(
            &item.path_buf(),
            dry_run,
            &mut freed_bytes,
            &mut cleaned_count,
            &mut messages,
            &mut errors,
        );
        processed = (processed + 1).min(total);
        on_progress(CleanProgress {
            current: processed,
            total,
            current_item: item.name.clone(),
            freed_bytes,
        });
    }

    CleanResult {
        dry_run,
        freed_bytes,
        freed_formatted: scanners::format_size(freed_bytes),
        cleaned_count,
        success: errors.is_empty(),
        messages,
        errors,
    }
}

fn record_custom_or_trash_result(
    name: &str,
    path: &Path,
    size: u64,
    custom_clean: Option<fn(bool) -> (String, Result<(), String>)>,
    dry_run: bool,
    freed_bytes: &mut u64,
    cleaned_count: &mut usize,
    messages: &mut Vec<String>,
    errors: &mut Vec<String>,
) {
    if let Some(cleaner) = custom_clean {
        let (msg, res) = cleaner(dry_run);
        match res {
            Ok(()) => {
                *freed_bytes += size;
                *cleaned_count += 1;
                messages.push(msg);
            }
            Err(e) => errors.push(format!("{}: {}", name, e)),
        }
    } else {
        match scanners::move_to_trash(path, dry_run) {
            Ok(()) => {
                *freed_bytes += size;
                *cleaned_count += 1;
                let prefix = if dry_run {
                    "[DRY RUN] Would trash"
                } else {
                    "Moved to Trash:"
                };
                messages.push(format!("{} {}", prefix, path.display()));
            }
            Err(e) => errors.push(format!("Failed to trash {}: {}", path.display(), e)),
        }
    }
}

fn clean_category_by_ids_with_progress<F>(
    category: &str,
    remaining_ids: &mut HashSet<String>,
    dry_run: bool,
    total: usize,
    processed: &mut usize,
    freed_bytes: &mut u64,
    cleaned_count: &mut usize,
    messages: &mut Vec<String>,
    errors: &mut Vec<String>,
    on_progress: &mut F,
) where
    F: FnMut(CleanProgress),
{
    match category {
        "general" => {
            let matching: Vec<_> = scanners::general::initial_items()
                .into_iter()
                .filter(|item| remaining_ids.contains(&item.id))
                .collect();
            for item in scanners::general::scan_general_items_from(matching) {
                if remaining_ids.remove(&item.id) {
                    on_progress(CleanProgress {
                        current: *processed,
                        total,
                        current_item: item.name.clone(),
                        freed_bytes: *freed_bytes,
                    });
                    record_custom_or_trash_result(
                        &item.name,
                        &item.path,
                        item.size,
                        item.custom_clean,
                        dry_run,
                        freed_bytes,
                        cleaned_count,
                        messages,
                        errors,
                    );
                    *processed = (*processed + 1).min(total);
                    on_progress(CleanProgress {
                        current: *processed,
                        total,
                        current_item: item.name,
                        freed_bytes: *freed_bytes,
                    });
                }
            }
        }
        "devtools" => {
            for item in scanners::devtools::scan_dev_tools() {
                if remaining_ids.remove(&item.id) {
                    on_progress(CleanProgress {
                        current: *processed,
                        total,
                        current_item: item.name.clone(),
                        freed_bytes: *freed_bytes,
                    });
                    record_custom_or_trash_result(
                        &item.name,
                        &item.path,
                        item.size,
                        item.custom_clean,
                        dry_run,
                        freed_bytes,
                        cleaned_count,
                        messages,
                        errors,
                    );
                    *processed = (*processed + 1).min(total);
                    on_progress(CleanProgress {
                        current: *processed,
                        total,
                        current_item: item.name,
                        freed_bytes: *freed_bytes,
                    });
                }
            }
        }
        "docker" => {
            let mut matched = Vec::new();
            for item in scanners::docker::scan_docker() {
                if remaining_ids.contains(&item.id) {
                    matched.push(item.id.clone());
                    on_progress(CleanProgress {
                        current: *processed,
                        total,
                        current_item: item.name.clone(),
                        freed_bytes: *freed_bytes,
                    });
                    record_custom_or_trash_result(
                        &item.name,
                        &item.path,
                        item.size,
                        item.custom_clean,
                        dry_run,
                        freed_bytes,
                        cleaned_count,
                        messages,
                        errors,
                    );
                    *processed = (*processed + 1).min(total);
                    on_progress(CleanProgress {
                        current: *processed,
                        total,
                        current_item: item.name,
                        freed_bytes: *freed_bytes,
                    });
                }
            }
            for id in matched {
                remaining_ids.remove(&id);
            }
        }
        "aimodels" => {
            for item in scanners::aimodels::scan_ai_models() {
                if remaining_ids.remove(&item.id) {
                    on_progress(CleanProgress {
                        current: *processed,
                        total,
                        current_item: item.name.clone(),
                        freed_bytes: *freed_bytes,
                    });
                    match scanners::aimodels::delete_ai_item(&item, dry_run) {
                        Ok(()) => {
                            *freed_bytes += item.size;
                            *cleaned_count += 1;
                            let prefix = if dry_run {
                                "[DRY RUN] Would delete AI model"
                            } else {
                                "Deleted AI model"
                            };
                            messages.push(format!("{}: {}", prefix, item.name));
                        }
                        Err(e) => errors.push(e),
                    }
                    *processed = (*processed + 1).min(total);
                    on_progress(CleanProgress {
                        current: *processed,
                        total,
                        current_item: item.name,
                        freed_bytes: *freed_bytes,
                    });
                }
            }
        }
        _ => {}
    }
}

fn clean_single_path(
    path: &Path,
    dry_run: bool,
    freed_bytes: &mut u64,
    cleaned_count: &mut usize,
    messages: &mut Vec<String>,
    errors: &mut Vec<String>,
) {
    if !path.exists() {
        errors.push(format!("Path does not exist: {}", path.display()));
        return;
    }

    let size = if path.is_dir() {
        scanners::dir_size(path)
    } else {
        path.metadata().map(|m| m.len()).unwrap_or(0)
    };

    match scanners::move_to_trash(path, dry_run) {
        Ok(()) => {
            *freed_bytes += size;
            *cleaned_count += 1;
            let prefix = if dry_run {
                "[DRY RUN] Would trash"
            } else {
                "Moved to Trash:"
            };
            messages.push(format!(
                "{} {} ({})",
                prefix,
                path.display(),
                scanners::format_size(size)
            ));
        }
        Err(e) => {
            errors.push(format!("Failed to trash {}: {}", path.display(), e));
        }
    }
}

pub fn parse_df_k_output(stdout: &str) -> Result<DiskInfo, String> {
    let data_line = stdout
        .lines()
        .nth(1)
        .ok_or_else(|| "Unexpected `df -k /` output: missing data line".to_string())?;

    let cols: Vec<&str> = data_line.split_whitespace().collect();
    if cols.len() < 4 {
        return Err(format!("Unexpected `df -k /` columns: {}", data_line));
    }

    let total_kb: u64 = cols[1]
        .parse()
        .map_err(|_| format!("Invalid total blocks in df output: {}", cols[1]))?;
    let reported_used_kb: u64 = cols[2]
        .parse()
        .map_err(|_| format!("Invalid used blocks in df output: {}", cols[2]))?;
    let avail_kb: u64 = cols[3]
        .parse()
        .map_err(|_| format!("Invalid available blocks in df output: {}", cols[3]))?;

    let total_bytes = total_kb.saturating_mul(1024);
    let available_bytes = avail_kb.saturating_mul(1024);
    let used_bytes = if available_bytes <= total_bytes {
        total_bytes - available_bytes
    } else {
        reported_used_kb.saturating_mul(1024)
    };

    let used_percent = if total_bytes > 0 {
        ((used_bytes as f64 / total_bytes as f64) * 1000.0).round() / 10.0
    } else {
        0.0
    };

    let mount_point = cols.last().copied().unwrap_or("/").to_string();

    Ok(DiskInfo {
        mount_point,
        total_bytes,
        total_formatted: scanners::format_size(total_bytes),
        available_bytes,
        available_formatted: scanners::format_size(available_bytes),
        used_bytes,
        used_formatted: scanners::format_size(used_bytes),
        used_percent,
    })
}

pub fn get_disk_info() -> DiskInfo {
    let output = Command::new("df").args(["-k", "/"]).output();
    if let Ok(out) = output {
        if out.status.success() {
            let stdout = String::from_utf8_lossy(&out.stdout);
            if let Ok(info) = parse_df_k_output(&stdout) {
                return info;
            }
        }
    }

    DiskInfo {
        mount_point: "/".to_string(),
        total_bytes: 0,
        total_formatted: "0 B".to_string(),
        available_bytes: 0,
        available_formatted: "0 B".to_string(),
        used_bytes: 0,
        used_formatted: "0 B".to_string(),
        used_percent: 0.0,
    }
}

pub fn open_full_disk_access_settings() {
    let _ = Command::new("open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles")
        .spawn();
}

pub fn reveal_in_finder(path: &str) {
    let _ = Command::new("open").args(["-R", path]).spawn();
}

pub fn get_trash_size() -> u64 {
    let Some(home) = dirs::home_dir() else {
        return 0;
    };
    let trash_dir = home.join(".Trash");
    if !trash_dir.exists() {
        return 0;
    }
    scanners::dir_size(&trash_dir)
}

pub fn empty_trash() -> TrashEmptyResult {
    let Some(home) = dirs::home_dir() else {
        return TrashEmptyResult {
            freed_bytes: 0,
            freed_formatted: "0 B".to_string(),
            removed_count: 0,
            errors: vec!["Could not resolve home directory".to_string()],
        };
    };
    let trash_dir = home.join(".Trash");

    // If ~/.Trash is readable (Full Disk Access granted), empty silently in-process
    if std::fs::read_dir(&trash_dir).is_ok() {
        return empty_dir_contents(&trash_dir);
    }

    // Fallback when macOS TCC blocks direct access to ~/.Trash: use Finder's Empty Trash
    #[cfg(target_os = "macos")]
    {
        let out = Command::new("osascript")
            .args(["-e", r#"tell application "Finder" to empty trash"#])
            .output();
        match out {
            Ok(o) if o.status.success() => TrashEmptyResult {
                freed_bytes: 0,
                freed_formatted: "macOS Trash".to_string(),
                removed_count: 1,
                errors: Vec::new(),
            },
            Ok(o) => {
                let stderr = String::from_utf8_lossy(&o.stderr).trim().to_string();
                TrashEmptyResult {
                    freed_bytes: 0,
                    freed_formatted: "0 B".to_string(),
                    removed_count: 0,
                    errors: vec![if stderr.is_empty() {
                        "Could not empty Trash (grant Full Disk Access or Automation permission)"
                            .to_string()
                    } else {
                        stderr
                    }],
                }
            }
            Err(e) => TrashEmptyResult {
                freed_bytes: 0,
                freed_formatted: "0 B".to_string(),
                removed_count: 0,
                errors: vec![format!("Failed to invoke Finder: {}", e)],
            },
        }
    }

    #[cfg(not(target_os = "macos"))]
    empty_dir_contents(&trash_dir)
}

pub fn empty_dir_contents(dir: &Path) -> TrashEmptyResult {
    let mut freed_bytes: u64 = 0;
    let mut removed_count: usize = 0;
    let mut errors: Vec<String> = Vec::new();

    if !dir.exists() {
        return TrashEmptyResult {
            freed_bytes: 0,
            freed_formatted: "0 B".to_string(),
            removed_count: 0,
            errors,
        };
    }

    match std::fs::read_dir(dir) {
        Ok(entries) => {
            for entry in entries.flatten() {
                let path = entry.path();
                if path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n == ".DS_Store")
                    .unwrap_or(false)
                {
                    continue;
                }
                let size = if path.is_dir() {
                    scanners::dir_size(&path)
                } else {
                    path.metadata().map(|m| m.len()).unwrap_or(0)
                };
                let res = if path.is_dir() {
                    std::fs::remove_dir_all(&path)
                } else {
                    std::fs::remove_file(&path)
                };
                match res {
                    Ok(()) => {
                        freed_bytes += size;
                        removed_count += 1;
                    }
                    Err(e) => {
                        errors.push(format!("{}: {}", path.display(), e));
                    }
                }
            }
        }
        Err(e) => {
            errors.push(format!("Failed to read Trash directory: {}", e));
        }
    }

    TrashEmptyResult {
        freed_bytes,
        freed_formatted: scanners::format_size(freed_bytes),
        removed_count,
        errors,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_parse_df_k_output() {
        let sample = "\
Filesystem     1024-blocks      Used Available Capacity iused     ifree %iused  Mounted on
/dev/disk3s1s1   239362496  13441040  38752348    26%  486811 387523480    0%   /
";
        let info = parse_df_k_output(sample).unwrap();
        assert_eq!(info.mount_point, "/");
        assert_eq!(info.total_bytes, 239_362_496 * 1024);
        assert_eq!(info.available_bytes, 38_752_348 * 1024);
        assert_eq!(info.used_bytes, (239_362_496 - 38_752_348) * 1024);
        assert!(info.used_percent > 80.0 && info.used_percent < 90.0);
    }

    #[test]
    fn test_disk_info_live() {
        let info = get_disk_info();
        assert_eq!(info.mount_point, "/");
        assert!(info.total_bytes > 0);
    }

    #[test]
    fn test_clean_items_dry_run_preserves_files() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let file_a = tmp_dir.path().join("cache_a.bin");
        fs::write(&file_a, vec![7u8; 2048]).unwrap();

        let item = make_item(
            format!("doc:{}", file_a.display()),
            "cache_a.bin".to_string(),
            "documents",
            None,
            &file_a,
            2048,
            false,
            "TRASH",
        );

        let res = run_clean_items(&[item], true);
        assert!(res.dry_run);
        assert!(res.success);
        assert_eq!(res.cleaned_count, 1);
        assert_eq!(res.freed_bytes, 2048);
        assert!(res.errors.is_empty());
        assert!(file_a.exists());
    }

    #[test]
    fn test_empty_dir_contents_removes_files_and_dirs() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let file_a = tmp_dir.path().join("old_cache.bin");
        let sub_dir = tmp_dir.path().join("nested_folder");
        fs::create_dir_all(&sub_dir).unwrap();
        fs::write(&file_a, vec![1u8; 1024]).unwrap();
        fs::write(sub_dir.join("inner.dat"), vec![2u8; 2048]).unwrap();

        let res = empty_dir_contents(tmp_dir.path());
        assert!(res.errors.is_empty());
        assert_eq!(res.removed_count, 2);
        assert!(res.freed_bytes > 0);
        assert!(!file_a.exists());
        assert!(!sub_dir.exists());
    }
}
