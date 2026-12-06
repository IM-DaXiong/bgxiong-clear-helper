use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;

use walkdir::WalkDir;

use crate::models::{ItemStatus, JunkCategory, JunkItem, ScanProgress, MAX_ITEMS_PER_CATEGORY};
use crate::scanner::temp::check_browser_path;
use crate::util::env_paths;

fn scan_browser_cache(
    category: JunkCategory,
    base_relative: &str,
    cancel: &AtomicBool,
    progress: &Sender<ScanProgress>,
) -> Vec<JunkItem> {
    let roots: Vec<PathBuf> = env_paths(&["LOCALAPPDATA"])
        .into_iter()
        .map(|p| p.join(base_relative))
        .filter(|p| p.exists())
        .collect();

    if roots.is_empty() {
        return Vec::new();
    }

    let mut items = Vec::new();
    let mut truncated = false;

    'outer: for user_data in &roots {
        for entry in WalkDir::new(user_data)
            .max_depth(6)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if cancel.load(Ordering::Relaxed) {
                break 'outer;
            }

            let path = entry.path();
            let path_str = path.to_string_lossy();

            // Match Cache directories under User Data profiles
            let is_cache = path.is_dir()
                && (path.file_name().and_then(|n| n.to_str()) == Some("Cache")
                    || path_str.contains("\\Cache\\")
                    || path_str.ends_with("\\GPUCache")
                    || path_str.ends_with("\\Code Cache"));

            if !is_cache && !path.is_file() {
                continue;
            }

            if path.is_dir() {
                // Only enumerate files inside cache dirs
                continue;
            }

            let status = check_browser_path(path);
            let skip_reason = if status == ItemStatus::Skipped {
                Some("文件被占用，浏览器可能正在运行".into())
            } else {
                None
            };

            let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
            items.push(JunkItem {
                category,
                path: path.to_path_buf(),
                size,
                status,
                selected: false,
                skip_reason,
                is_recycle_bin: false,
            });

            if items.len() % 200 == 0 {
                let _ = progress.send(ScanProgress {
                    category,
                    files_found: items.len(),
                    message: format!("{}: 已找到 {} 项", category.label(), items.len()),
                });
            }

            if items.len() >= MAX_ITEMS_PER_CATEGORY {
                truncated = true;
                break 'outer;
            }
        }
    }

    if truncated {
        let _ = progress.send(ScanProgress {
            category,
            files_found: items.len(),
            message: format!("{}: 已达展示上限", category.label()),
        });
    }

    items
}

pub fn scan_edge_cache(cancel: &AtomicBool, progress: &Sender<ScanProgress>) -> Vec<JunkItem> {
    scan_browser_cache(
        JunkCategory::EdgeCache,
        r"Microsoft\Edge\User Data",
        cancel,
        progress,
    )
}

pub fn scan_chrome_cache(cancel: &AtomicBool, progress: &Sender<ScanProgress>) -> Vec<JunkItem> {
    scan_browser_cache(
        JunkCategory::ChromeCache,
        r"Google\Chrome\User Data",
        cancel,
        progress,
    )
}
