use std::path::PathBuf;

use crate::models::{CleanError, CleanResult, JunkItem};
use crate::util::is_locked_error;

pub fn clean_selected(items: &[JunkItem], is_admin: bool) -> CleanResult {
    let mut result = CleanResult::default();
    let mut recycle_bin_requested = false;

    for item in items {
        if !item.selected || !item.can_clean(is_admin) {
            continue;
        }

        if item.is_recycle_bin {
            recycle_bin_requested = true;
            continue;
        }

        delete_path(&item.path, item.size, &mut result);
    }

    if recycle_bin_requested {
        match empty_recycle_bin() {
            Ok(freed) => {
                result.success_count += 1;
                result.freed_bytes += freed;
            }
            Err(e) => {
                result.fail_count += 1;
                result.errors.push(CleanError {
                    path: PathBuf::from("回收站"),
                    reason: e,
                });
            }
        }
    }

    result
}

fn delete_path(path: &PathBuf, size: u64, result: &mut CleanResult) {
    match std::fs::remove_file(path) {
        Ok(()) => {
            result.success_count += 1;
            result.freed_bytes += size;
            return;
        }
        Err(file_err) => {
            if path.is_dir() {
                match std::fs::remove_dir_all(path) {
                    Ok(()) => {
                        result.success_count += 1;
                        result.freed_bytes += size;
                        return;
                    }
                    Err(dir_err) => {
                        result.fail_count += 1;
                        result.errors.push(CleanError {
                            path: path.clone(),
                            reason: format!("{file_err}; 目录删除: {dir_err}"),
                        });
                        return;
                    }
                }
            }

            let reason = if is_locked_error(&file_err) {
                format!("{file_err}（文件可能被占用）")
            } else {
                file_err.to_string()
            };
            result.fail_count += 1;
            result.errors.push(CleanError {
                path: path.clone(),
                reason,
            });
        }
    }
}

fn empty_recycle_bin() -> Result<u64, String> {
    use windows::Win32::UI::Shell::{SHEmptyRecycleBinW, SHERB_NOCONFIRMATION};

    let items = crate::scanner::scan_recycle_bin();
    if items.is_empty() {
        return Ok(0);
    }

    let size = items[0].size;

    unsafe {
        SHEmptyRecycleBinW(None, None, SHERB_NOCONFIRMATION)
            .map_err(|e| format!("清空回收站失败: {e}"))?;
    }

    Ok(size)
}
