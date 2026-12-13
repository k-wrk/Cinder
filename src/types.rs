use std::path::PathBuf;

#[derive(Clone)]
pub struct CleanupItem {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    pub scanned: bool,
    pub selected: bool,
    pub custom_clean: Option<fn(bool) -> (String, Result<(), String>)>,
}
