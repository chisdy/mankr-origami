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

/// 转换目标格式（`convert` 任务；未指定时后端默认 WebP）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ConvertTargetFormat {
    Jpeg,
    Png,
    Webp,
}

/// 管线参数（与前端 camelCase 对齐）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobOptions {
    /// 默认 `true`，与 ImageOptim 默认剥离非图像块、减小体积的习惯一致。
    #[serde(default = "default_strip_metadata")]
    pub strip_metadata: bool,
    /// 无损管线在 `new_len >= orig_len` 时仍写出 `_origami` 文件（默认 false 保持跳过）
    #[serde(default)]
    pub lossless_write_even_if_larger: bool,
    #[serde(default)]
    pub target_format: Option<ConvertTargetFormat>,
    #[serde(default)]
    pub jpeg_quality: Option<u8>,
    #[serde(default)]
    pub webp_lossless: Option<bool>,
    #[serde(default)]
    pub webp_quality: Option<f32>,
}

fn default_strip_metadata() -> bool {
    true
}

impl Default for JobOptions {
    fn default() -> Self {
        Self {
            strip_metadata: true,
            lossless_write_even_if_larger: false,
            target_format: None,
            jpeg_quality: None,
            webp_lossless: None,
            webp_quality: None,
        }
    }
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
    /// 入队后首次 `start` 时由后端填入（字节）
    #[serde(default)]
    pub input_size_bytes: Option<u64>,
    /// 成功写出输出文件后填入；跳过优化时保持 `None`
    #[serde(default)]
    pub output_size_bytes: Option<u64>,
    /// 源文件格式展示名（如 PNG）
    #[serde(default)]
    pub source_format_label: Option<String>,
    /// 目标格式展示名（转换任务为输出格式；无损为同家族格式）
    #[serde(default)]
    pub target_format_label: Option<String>,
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
            input_size_bytes: None,
            output_size_bytes: None,
            source_format_label: None,
            target_format_label: None,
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

    /// 固定 IPC 序列化契约：单元变体序列化为裸字符串，结构变体序列化为对象。
    /// 前端 `JobStatus` 类型与所有 `in status` 判断须与此对齐，否则 `in` 运算符
    /// 在字符串上会抛 TypeError（`j.status is not an Object`）。
    #[test]
    fn job_status_serialization_contract() {
        assert_eq!(
            serde_json::to_string(&JobStatus::Queued).unwrap(),
            r#""queued""#
        );
        assert_eq!(
            serde_json::to_string(&JobStatus::Cancelled).unwrap(),
            r#""cancelled""#
        );
        let running = serde_json::to_string(&JobStatus::Running { progress: Some(0.5) }).unwrap();
        assert!(
            running.starts_with(r#"{"running":{"progress":"#),
            "Running should serialize as tagged object, got: {running}"
        );
        let succeeded =
            serde_json::to_string(&JobStatus::Succeeded { output_path: None }).unwrap();
        assert!(
            succeeded.starts_with(r#"{"succeeded":{"outputPath":"#),
            "Succeeded should serialize as tagged object with camelCase field, got: {succeeded}"
        );
    }

    #[test]
    fn job_json_id_is_string() {
        let j = Job::new("/tmp/x.png".into(), JobKind::Lossless, JobOptions::default());
        let v = serde_json::to_value(&j).unwrap();
        assert!(v["id"].is_string(), "id field: {:?}", v["id"]);
        let arr = vec![j.clone()];
        let v2 = serde_json::to_value(&arr).unwrap();
        assert!(v2[0]["id"].is_string());
    }
}
