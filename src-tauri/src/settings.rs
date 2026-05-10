use serde::{Deserialize, Serialize};

/// 输出落盘策略（与产品规范 §4 对齐）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OutputMode {
    AlongsideSource,
    FixedDirectory,
}

#[derive(Debug, Clone)]
pub struct OutputSettings {
    pub mode: OutputMode,
    pub fixed_directory: Option<String>,
}

impl Default for OutputSettings {
    fn default() -> Self {
        Self {
            mode: OutputMode::AlongsideSource,
            fixed_directory: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputSettingsSnapshot {
    pub mode: OutputMode,
    pub fixed_directory: Option<String>,
}

impl From<&OutputSettings> for OutputSettingsSnapshot {
    fn from(s: &OutputSettings) -> Self {
        Self {
            mode: s.mode,
            fixed_directory: s.fixed_directory.clone(),
        }
    }
}
