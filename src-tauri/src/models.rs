use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// 与前端、IPC 共用的任务标识（序列化为纯字符串）
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct JobId(pub String);

impl JobId {
    pub fn new() -> Self {
        Self(uuid::Uuid::new_v4().to_string())
    }
}

/// 左侧菜单对应的管线类型（MVP）；IPC 中为 `"lossless"` / `"convert"` 字符串
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobKind {
    Lossless,
    Convert,
}

impl Serialize for JobKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(match self {
            JobKind::Lossless => "lossless",
            JobKind::Convert => "convert",
        })
    }
}

impl<'de> Deserialize<'de> for JobKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "lossless" => Ok(JobKind::Lossless),
            "convert" => Ok(JobKind::Convert),
            _ => Err(serde::de::Error::custom("invalid job kind")),
        }
    }
}

/// 任务生命周期状态
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum JobStatus {
    Queued,
    Running {
        /// 0.0–1.0，占位供后续管线上报
        progress: Option<f32>,
    },
    Succeeded {
        output_path: Option<String>,
    },
    Failed {
        message: String,
    },
    Cancelled,
}

impl JobStatus {
    pub fn is_running(&self) -> bool {
        matches!(self, JobStatus::Running { .. })
    }

    /// `clear_completed` 时移除的终态任务
    pub fn is_cleared_by_clear_completed(&self) -> bool {
        matches!(
            self,
            JobStatus::Succeeded { .. } | JobStatus::Failed { .. } | JobStatus::Cancelled
        )
    }
}

/// 管线参数占位（后续接编码器时扩展）
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobOptions {
    pub strip_metadata: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub id: JobId,
    pub input_path: String,
    pub kind: JobKind,
    pub status: JobStatus,
    pub options: JobOptions,
    pub created_at_ms: i64,
}

impl Job {
    pub fn new(input_path: String, kind: JobKind, options: JobOptions) -> Self {
        Self {
            id: JobId::new(),
            input_path,
            kind,
            status: JobStatus::Queued,
            options,
            created_at_ms: now_ms(),
        }
    }
}

fn now_ms() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn job_kind_json_string() {
        assert_eq!(
            serde_json::to_string(&JobKind::Lossless).unwrap(),
            "\"lossless\""
        );
    }

    #[test]
    fn job_status_queued_shape() {
        let j = JobStatus::Queued;
        let s = serde_json::to_string(&j).unwrap();
        assert!(
            s.contains("queued"),
            "JobStatus::Queued JSON should mention queued, got: {s}"
        );
    }
}
