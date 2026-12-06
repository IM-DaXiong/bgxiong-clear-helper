use std::path::PathBuf;

pub const MAX_ITEMS_PER_CATEGORY: usize = 50_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JunkCategory {
    UserTemp,
    SystemTemp,
    RecycleBin,
    ThumbnailCache,
    Prefetch,
    EdgeCache,
    ChromeCache,
    WindowsUpdate,
    WindowsLogs,
}

impl JunkCategory {
    pub fn all() -> &'static [JunkCategory] {
        &[
            JunkCategory::UserTemp,
            JunkCategory::SystemTemp,
            JunkCategory::RecycleBin,
            JunkCategory::ThumbnailCache,
            JunkCategory::Prefetch,
            JunkCategory::EdgeCache,
            JunkCategory::ChromeCache,
            JunkCategory::WindowsUpdate,
            JunkCategory::WindowsLogs,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            JunkCategory::UserTemp => "用户临时文件",
            JunkCategory::SystemTemp => "系统临时文件",
            JunkCategory::RecycleBin => "回收站",
            JunkCategory::ThumbnailCache => "缩略图缓存",
            JunkCategory::Prefetch => "Prefetch",
            JunkCategory::EdgeCache => "Edge 缓存",
            JunkCategory::ChromeCache => "Chrome 缓存",
            JunkCategory::WindowsUpdate => "Windows 更新缓存",
            JunkCategory::WindowsLogs => "系统日志",
        }
    }

    pub fn requires_admin(self) -> bool {
        matches!(
            self,
            JunkCategory::SystemTemp
                | JunkCategory::Prefetch
                | JunkCategory::WindowsUpdate
                | JunkCategory::WindowsLogs
        )
    }

    pub fn warning(self) -> Option<&'static str> {
        match self {
            JunkCategory::WindowsUpdate => Some(
                "清理 Windows 更新缓存可能影响待安装更新，请确认无挂起更新后再清理。",
            ),
            JunkCategory::EdgeCache | JunkCategory::ChromeCache => {
                Some("建议关闭浏览器后再清理缓存。")
            }
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemStatus {
    Normal,
    NeedsAdmin,
    Skipped,
}

impl ItemStatus {
    pub fn label(self) -> &'static str {
        match self {
            ItemStatus::Normal => "正常",
            ItemStatus::NeedsAdmin => "需管理员",
            ItemStatus::Skipped => "跳过",
        }
    }
}

#[derive(Debug, Clone)]
pub struct JunkItem {
    pub category: JunkCategory,
    pub path: PathBuf,
    pub size: u64,
    pub status: ItemStatus,
    pub selected: bool,
    pub skip_reason: Option<String>,
    /// Recycle bin aggregate item (empty path, use category-level clean).
    pub is_recycle_bin: bool,
}

impl JunkItem {
    pub fn can_clean(&self, is_admin: bool) -> bool {
        match self.status {
            ItemStatus::Skipped => false,
            ItemStatus::NeedsAdmin => is_admin,
            ItemStatus::Normal => true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ScanProgress {
    pub category: JunkCategory,
    pub files_found: usize,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppPhase {
    Idle,
    Scanning,
    Results,
    Confirming,
    Cleaning,
}

#[derive(Debug, Default, Clone)]
pub struct CategorySummary {
    pub count: usize,
    pub total_size: u64,
    pub truncated: bool,
}

#[derive(Debug, Default, Clone)]
pub struct CleanResult {
    pub success_count: usize,
    pub fail_count: usize,
    pub freed_bytes: u64,
    pub errors: Vec<CleanError>,
}

#[derive(Debug, Clone)]
pub struct CleanError {
    pub path: PathBuf,
    pub reason: String,
}
