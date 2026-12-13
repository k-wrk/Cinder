use crate::engine::{
    CleanProgress, CleanResult, CleanableItem, DiskInfo, ScanCategory, ScanResult, TrashEmptyResult,
};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOption {
    Size,
    Name,
}

pub struct CinderAppState {
    pub disk_info: Option<DiskInfo>,
    pub selected_category: ScanCategory,
    pub scan_cache: HashMap<ScanCategory, ScanResult>,
    pub selected_keys: HashSet<String>,
    pub inspected_key: Option<String>,
    pub is_scanning: bool,
    pub is_cleaning: bool,
    pub clean_progress: Option<CleanProgress>,
    pub search_query: String,
    pub show_selected_only: bool,
    pub sort_by: SortOption,
    pub sort_ascending: bool,
    pub show_confirm_dialog: bool,
    pub last_clean_result: Option<CleanResult>,
    pub trash_size_bytes: Option<u64>,
    pub confirm_empty_trash_inline: bool,
    pub is_emptying_trash: bool,
    pub last_trash_result: Option<TrashEmptyResult>,
    pub error_message: Option<String>,
    pub status_toast: Option<String>,
}

impl Default for CinderAppState {
    fn default() -> Self {
        Self {
            disk_info: None,
            selected_category: ScanCategory::SmartScan,
            scan_cache: HashMap::new(),
            selected_keys: HashSet::new(),
            inspected_key: None,
            is_scanning: false,
            is_cleaning: false,
            clean_progress: None,
            search_query: String::new(),
            show_selected_only: false,
            sort_by: SortOption::Size,
            sort_ascending: false,
            show_confirm_dialog: false,
            last_clean_result: None,
            trash_size_bytes: None,
            confirm_empty_trash_inline: false,
            is_emptying_trash: false,
            last_trash_result: None,
            error_message: None,
            status_toast: None,
        }
    }
}

impl CinderAppState {
    pub fn current_scan(&self) -> Option<&ScanResult> {
        self.scan_cache.get(&self.selected_category)
    }

    pub fn filtered_items(&self) -> Vec<CleanableItem> {
        let Some(scan) = self.current_scan() else {
            return Vec::new();
        };

        let query = self.search_query.trim().to_lowercase();
        let mut items: Vec<CleanableItem> = scan
            .items
            .iter()
            .filter(|item| {
                if !query.is_empty() {
                    let matches = item.name.to_lowercase().contains(&query)
                        || item.path.to_lowercase().contains(&query)
                        || item.category.to_lowercase().contains(&query)
                        || item
                            .subcategory
                            .as_deref()
                            .map(|s| s.to_lowercase().contains(&query))
                            .unwrap_or(false);
                    if !matches {
                        return false;
                    }
                }
                if self.show_selected_only && !self.selected_keys.contains(&item.unique_key()) {
                    return false;
                }
                true
            })
            .cloned()
            .collect();

        match self.sort_by {
            SortOption::Size => {
                if self.sort_ascending {
                    items.sort_by(|a, b| a.size_bytes.cmp(&b.size_bytes));
                } else {
                    items.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
                }
            }
            SortOption::Name => {
                if self.sort_ascending {
                    items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
                } else {
                    items.sort_by(|a, b| b.name.to_lowercase().cmp(&a.name.to_lowercase()));
                }
            }
        }

        items
    }

    pub fn selected_items_in_current_view(&self) -> Vec<CleanableItem> {
        let Some(scan) = self.current_scan() else {
            return Vec::new();
        };
        scan.items
            .iter()
            .filter(|it| self.selected_keys.contains(&it.unique_key()))
            .cloned()
            .collect()
    }

    pub fn selected_size_bytes(&self) -> u64 {
        self.selected_items_in_current_view()
            .iter()
            .map(|it| it.size_bytes)
            .sum()
    }

    pub fn inspected_item(&self) -> Option<CleanableItem> {
        let key = self.inspected_key.as_ref()?;
        let scan = self.current_scan()?;
        scan.items.iter().find(|it| &it.unique_key() == key).cloned()
    }

    pub fn toggle_item(&mut self, item: &CleanableItem) {
        let key = item.unique_key();
        if !self.selected_keys.remove(&key) {
            self.selected_keys.insert(key);
        }
    }

    pub fn select_all_visible(&mut self) {
        for item in self.filtered_items() {
            self.selected_keys.insert(item.unique_key());
        }
    }

    pub fn select_safe_only_visible(&mut self) {
        let visible = self.filtered_items();
        for item in &visible {
            self.selected_keys.remove(&item.unique_key());
        }
        for item in visible {
            if item.safe_to_clean {
                self.selected_keys.insert(item.unique_key());
            }
        }
    }

    pub fn deselect_all_visible(&mut self) {
        for item in self.filtered_items() {
            self.selected_keys.remove(&item.unique_key());
        }
    }

    pub fn set_sort_by(&mut self, option: SortOption) {
        if self.sort_by == option {
            self.sort_ascending = !self.sort_ascending;
        } else {
            self.sort_by = option;
            self.sort_ascending = option == SortOption::Name;
        }
    }

    pub fn apply_scan_result(&mut self, result: ScanResult) {
        let category = result.category;
        let current_keys: HashSet<String> = result.items.iter().map(|i| i.unique_key()).collect();
        let default_selected: Vec<String> = result
            .items
            .iter()
            .filter(|i| i.safe_to_clean)
            .map(|i| i.unique_key())
            .collect();

        self.selected_keys.retain(|k| !current_keys.contains(k));
        for k in default_selected {
            self.selected_keys.insert(k);
        }

        self.scan_cache.insert(category, result);
        self.is_scanning = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_item(id: &str, name: &str, size_bytes: u64, safe: bool) -> CleanableItem {
        CleanableItem {
            id: id.to_string(),
            name: name.to_string(),
            category: "devtools".to_string(),
            subcategory: None,
            path: format!("/tmp/{}", id),
            size_bytes,
            size_formatted: crate::scanners::format_size(size_bytes),
            safe_to_clean: safe,
            action_type: "TRASH".to_string(),
        }
    }

    fn state_with_samples() -> CinderAppState {
        let mut state = CinderAppState::default();
        state.selected_category = ScanCategory::DevTools;
        let items = vec![
            sample_item("xcode", "Xcode DerivedData", 3_000, true),
            sample_item("cargo", "Cargo Registry", 1_000, true),
            sample_item("alpha", "Alpha Cache", 2_000, false),
        ];
        state.apply_scan_result(ScanResult {
            category: ScanCategory::DevTools,
            total_size_bytes: 6_000,
            total_size_formatted: "5.86 KB".to_string(),
            duration_ms: 12,
            items,
        });
        state
    }

    #[test]
    fn test_default_preselects_safe_and_sorts_by_size_desc() {
        let state = state_with_samples();
        let names: Vec<String> = state.filtered_items().into_iter().map(|i| i.name).collect();
        assert_eq!(names, vec!["Xcode DerivedData", "Alpha Cache", "Cargo Registry"]);
        assert_eq!(state.selected_items_in_current_view().len(), 2);
        assert_eq!(state.selected_size_bytes(), 4_000);
    }

    #[test]
    fn test_selected_only_filter() {
        let mut state = state_with_samples();
        state.show_selected_only = true;
        let names: Vec<String> = state.filtered_items().into_iter().map(|i| i.name).collect();
        assert_eq!(names, vec!["Xcode DerivedData", "Cargo Registry"]);
    }

    #[test]
    fn test_sort_by_name_toggle() {
        let mut state = state_with_samples();
        state.set_sort_by(SortOption::Name);
        assert!(state.sort_ascending);
        let asc: Vec<String> = state.filtered_items().into_iter().map(|i| i.name).collect();
        assert_eq!(asc, vec!["Alpha Cache", "Cargo Registry", "Xcode DerivedData"]);

        state.set_sort_by(SortOption::Name);
        assert!(!state.sort_ascending);
        let desc: Vec<String> = state.filtered_items().into_iter().map(|i| i.name).collect();
        assert_eq!(desc, vec!["Xcode DerivedData", "Cargo Registry", "Alpha Cache"]);
    }

    #[test]
    fn test_search_filter() {
        let mut state = state_with_samples();
        state.search_query = "cargo".to_string();
        let items = state.filtered_items();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].id, "cargo");
    }
}
