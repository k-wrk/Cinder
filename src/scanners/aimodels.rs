use super::huggingface;
use super::ollama;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct AIModelItem {
    pub id: String,
    pub source: &'static str, // "Ollama" or "Hugging Face"
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    pub selected: bool,
}

pub fn scan_ai_models() -> Vec<AIModelItem> {
    let mut list = Vec::new();

    // 1. Scan Ollama models
    let ollama_models = ollama::scan_ollama();
    for it in ollama_models {
        list.push(AIModelItem {
            id: format!("ollama_{}", it.name),
            source: "Ollama",
            name: it.name,
            path: it.path,
            size: it.size,
            selected: false,
        });
    }

    // 2. Scan Hugging Face cache & models
    let hf_items = huggingface::scan_hugging_face();
    for it in hf_items {
        list.push(AIModelItem {
            id: format!("hf_{}", it.name),
            source: "Hugging Face",
            name: it.name,
            path: it.path,
            size: it.size,
            selected: false,
        });
    }

    list.sort_by(|a, b| b.size.cmp(&a.size));
    list
}

pub fn delete_ai_item(item: &AIModelItem, dry_run: bool) -> Result<(), String> {
    if item.source == "Ollama" {
        ollama::delete_ollama_model(&item.path, dry_run)
            .map_err(|e| format!("Failed to delete Ollama model: {}", e))
    } else {
        super::move_to_trash(&item.path, dry_run)
            .map_err(|e| format!("Failed to trash Hugging Face item: {}", e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scan_ai_models() {
        let items = scan_ai_models();
        for item in &items {
            assert!(!item.name.is_empty());
            assert!(item.size > 0);
            assert!(item.source == "Ollama" || item.source == "Hugging Face");
        }
    }
}
