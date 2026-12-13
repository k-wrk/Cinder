use super::dir_size;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ProjectArtifact {
    pub kind: String, // "Rust target", "node_modules", "Build/Dist", "Python venv", etc.
    pub path: PathBuf,
    pub size: u64,
}

/// Recursively scans the user's home directory for expendable build/dependency artifacts.
/// Works generically across any project location (~/Project, ~/Projects, ~/Developer, ~/code, ~/workspace, ~/Documents, etc.).
/// Safely skips system caches, ~/Library, and hidden configuration folders.
pub fn scan_project_artifacts() -> Vec<ProjectArtifact> {
    let mut list = Vec::new();
    let home = match dirs::home_dir() {
        Some(h) => h,
        None => return list,
    };

    scan_directory(&home, &mut list, 0, 6);
    list
}

fn is_blacklisted_dir(file_name: &str, depth: usize) -> bool {
    if depth == 1 {
        let top_level_ignore = [
            "Library",
            "Applications",
            "System",
            "Music",
            "Pictures",
            "Movies",
            "Photos",
            ".Trash",
            ".cache",
            ".local",
            ".rustup",
            ".cargo",
            ".npm",
            ".yarn",
            ".pnpm-store",
            ".gradle",
            ".m2",
            ".gemini",
            ".ollama",
            ".antigravity",
            ".antigravity-ide",
            ".vscode",
            ".rbenv",
            ".nvm",
            ".pyenv",
            ".asdf",
            ".git",
        ];
        if top_level_ignore.iter().any(|&ig| ig.eq_ignore_ascii_case(file_name)) {
            return true;
        }
    }

    if file_name.starts_with('.') && file_name != ".next" && file_name != ".nuxt" && file_name != ".venv" {
        return true;
    }

    false
}

fn scan_directory(current_dir: &Path, list: &mut Vec<ProjectArtifact>, depth: usize, max_depth: usize) {
    if depth > max_depth {
        return;
    }

    let entries = match std::fs::read_dir(current_dir) {
        Ok(e) => e,
        Err(_) => return,
    };

    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let file_name = entry.file_name().to_string_lossy().to_string();

        if is_blacklisted_dir(&file_name, depth + 1) {
            continue;
        }

        let matched_kind = match file_name.as_str() {
            "target" => {
                if path.parent().map(|p| p.join("Cargo.toml").exists()).unwrap_or(false) {
                    Some("rust_target")
                } else {
                    Some("target")
                }
            }
            "node_modules" => Some("node_modules"),
            ".next" | ".nuxt" => Some("build_dist"),
            "build" | "dist" => {
                if let Some(parent) = path.parent() {
                    if parent.join("package.json").exists()
                        || parent.join("build.gradle").exists()
                        || parent.join("build.gradle.kts").exists()
                        || parent.join("Cargo.toml").exists()
                        || parent.join("pom.xml").exists()
                        || parent.join("Makefile").exists()
                        || parent.join("CMakeLists.txt").exists()
                    {
                        Some("build_dist")
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            ".venv" | "venv" => {
                if path.join("pyvenv.cfg").exists() {
                    Some("python_venv")
                } else {
                    None
                }
            }
            "vendor" => {
                if path.parent().map(|p| p.join("composer.json").exists()).unwrap_or(false) {
                    Some("php_vendor")
                } else {
                    None
                }
            }
            _ => None,
        };

        if let Some(kind) = matched_kind {
            let size = dir_size(&path);
            if size > 1024 * 1024 { // > 1MB
                list.push(ProjectArtifact {
                    kind: kind.to_string(),
                    path: path.clone(),
                    size,
                });
            }
            continue;
        }

        scan_directory(&path, list, depth + 1, max_depth);
    }
}

pub fn clean_all_rust_targets(dry_run: bool) -> (String, Result<(), String>) {
    clean_artifacts_by_kind("rust_target", dry_run)
}

pub fn clean_all_node_modules(dry_run: bool) -> (String, Result<(), String>) {
    clean_artifacts_by_kind("node_modules", dry_run)
}

pub fn clean_all_python_venvs(dry_run: bool) -> (String, Result<(), String>) {
    clean_artifacts_by_kind("python_venv", dry_run)
}

pub fn clean_all_build_dist(dry_run: bool) -> (String, Result<(), String>) {
    clean_artifacts_by_kind("build_dist", dry_run)
}

pub fn clean_all_php_vendors(dry_run: bool) -> (String, Result<(), String>) {
    clean_artifacts_by_kind("php_vendor", dry_run)
}

fn clean_artifacts_by_kind(target_kind: &str, dry_run: bool) -> (String, Result<(), String>) {
    let artifacts = scan_project_artifacts();
    let matching: Vec<_> = artifacts.into_iter().filter(|a| a.kind == target_kind).collect();
    let count = matching.len();
    let mut total_freed = 0u64;

    for it in matching {
        let _ = super::move_to_trash(&it.path, dry_run);
        total_freed += it.size;
    }

    let msg = format!(
        "Moved {} '{}' directories ({}) to Trash",
        count,
        target_kind,
        super::format_size(total_freed)
    );
    (msg, Ok(()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blacklist_rules() {
        assert!(is_blacklisted_dir("Library", 1));
        assert!(is_blacklisted_dir(".git", 1));
        assert!(is_blacklisted_dir(".Trash", 1));
        assert!(is_blacklisted_dir(".cargo", 1));
        assert!(!is_blacklisted_dir("Projects", 1));
        assert!(!is_blacklisted_dir("Developer", 1));
        assert!(!is_blacklisted_dir(".venv", 2));
    }
}
