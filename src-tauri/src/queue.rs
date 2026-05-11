use crate::models::{Job, JobId, JobKind, JobOptions, JobStatus};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum QueueError {
    #[error("job not found")]
    NotFound,
    #[error("invalid transition: {0}")]
    InvalidTransition(String),
}

/// 内存任务队列（单一真相源；后续由 Tauri State 持有）
#[derive(Debug, Default, Clone)]
pub struct JobQueue {
    jobs: Vec<Job>,
}

impl JobQueue {
    pub fn new() -> Self {
        Self { jobs: Vec::new() }
    }

    pub fn enqueue(&mut self, input_path: String, kind: JobKind, options: JobOptions) -> JobId {
        let job = Job::new(input_path, kind, options);
        let id = job.id.clone();
        self.jobs.push(job);
        id
    }

    pub fn jobs(&self) -> &[Job] {
        &self.jobs
    }

    pub fn job(&self, id: &JobId) -> Option<&Job> {
        self.jobs.iter().find(|j| &j.id == id)
    }

    fn job_mut(&mut self, id: &JobId) -> Option<&mut Job> {
        self.jobs.iter_mut().find(|j| &j.id == id)
    }

    /// 是否存在至少一个 `Running` 任务（驱动前端三栏布局）
    pub fn has_active_jobs(&self) -> bool {
        self.jobs.iter().any(|j| j.status.is_running())
    }

    /// `Queued` → `Running`
    pub fn start(&mut self, id: &JobId) -> Result<(), QueueError> {
        let job = self.job_mut(id).ok_or(QueueError::NotFound)?;
        match &job.status {
            JobStatus::Queued => {
                job.status = JobStatus::Running { progress: None };
                Ok(())
            }
            s => Err(QueueError::InvalidTransition(format!("start from {s:?}"))),
        }
    }

    /// `Running` → `Succeeded`
    pub fn complete_success(
        &mut self,
        id: &JobId,
        output_path: Option<String>,
        output_size_bytes: Option<u64>,
    ) -> Result<(), QueueError> {
        let job = self.job_mut(id).ok_or(QueueError::NotFound)?;
        match &job.status {
            JobStatus::Running { .. } => {
                job.output_size_bytes = output_size_bytes;
                job.status = JobStatus::Succeeded { output_path };
                Ok(())
            }
            s => Err(QueueError::InvalidTransition(format!(
                "complete_success from {s:?}"
            ))),
        }
    }

    /// 任务已开始后写入体积与格式展示字段（供前端进度区展示）
    pub fn set_job_file_stats(
        &mut self,
        id: &JobId,
        input_size_bytes: u64,
        source_format_label: String,
        target_format_label: String,
    ) -> Result<(), QueueError> {
        let job = self.job_mut(id).ok_or(QueueError::NotFound)?;
        match &job.status {
            JobStatus::Running { .. } => {
                job.input_size_bytes = Some(input_size_bytes);
                job.source_format_label = Some(source_format_label);
                job.target_format_label = Some(target_format_label);
                Ok(())
            }
            s => Err(QueueError::InvalidTransition(format!(
                "set_job_file_stats from {s:?}"
            ))),
        }
    }

    /// `Running` → `Failed`
    pub fn complete_failure(&mut self, id: &JobId, message: String) -> Result<(), QueueError> {
        let job = self.job_mut(id).ok_or(QueueError::NotFound)?;
        match &job.status {
            JobStatus::Running { .. } => {
                job.status = JobStatus::Failed { message };
                Ok(())
            }
            s => Err(QueueError::InvalidTransition(format!(
                "complete_failure from {s:?}"
            ))),
        }
    }

    /// `Queued` 或 `Running` → `Cancelled`
    pub fn cancel(&mut self, id: &JobId) -> Result<(), QueueError> {
        let job = self.job_mut(id).ok_or(QueueError::NotFound)?;
        match &job.status {
            JobStatus::Queued | JobStatus::Running { .. } => {
                job.status = JobStatus::Cancelled;
                Ok(())
            }
            s => Err(QueueError::InvalidTransition(format!("cancel from {s:?}"))),
        }
    }

    /// 失败、已取消，或无损「成功但未写出」的任务回到 `Queued`（供重试）
    pub fn retry(
        &mut self,
        id: &JobId,
        options_override: Option<JobOptions>,
    ) -> Result<(), QueueError> {
        let job = self.job_mut(id).ok_or(QueueError::NotFound)?;
        let allowed = matches!(
            &job.status,
            JobStatus::Failed { .. } | JobStatus::Cancelled
        ) || matches!(
            (&job.kind, &job.status),
            (JobKind::Lossless, JobStatus::Succeeded { output_path: None })
        );
        if !allowed {
            return Err(QueueError::InvalidTransition(format!(
                "retry from {:?}",
                job.status
            )));
        }
        if let Some(o) = options_override {
            job.options = o;
        }
        job.status = JobStatus::Queued;
        job.input_size_bytes = None;
        job.output_size_bytes = None;
        job.source_format_label = None;
        job.target_format_label = None;
        Ok(())
    }

    /// 移除终态任务（成功 / 失败 / 已取消）
    pub fn clear_completed(&mut self) {
        self.jobs
            .retain(|j| !j.status.is_cleared_by_clear_completed());
    }

    pub fn update_progress(&mut self, id: &JobId, progress: f32) -> Result<(), QueueError> {
        let job = self.job_mut(id).ok_or(QueueError::NotFound)?;
        match &mut job.status {
            JobStatus::Running { progress: p } => {
                *p = Some(progress.clamp(0.0, 1.0));
                Ok(())
            }
            s => Err(QueueError::InvalidTransition(format!(
                "update_progress from {s:?}"
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::JobKind;

    fn sample_opts() -> JobOptions {
        JobOptions::default()
    }

    #[test]
    fn enqueue_then_start_complete_success() {
        let mut q = JobQueue::new();
        let id = q.enqueue("/tmp/a.png".into(), JobKind::Lossless, sample_opts());
        assert!(matches!(q.job(&id).unwrap().status, JobStatus::Queued));
        assert!(!q.has_active_jobs());

        q.start(&id).unwrap();
        assert!(matches!(
            q.job(&id).unwrap().status,
            JobStatus::Running { progress: None }
        ));
        assert!(q.has_active_jobs());

        q.complete_success(&id, Some("/tmp/a_opt.png".into()), Some(12))
            .unwrap();
        assert!(matches!(
            q.job(&id).unwrap().status,
            JobStatus::Succeeded {
                output_path: Some(_)
            }
        ));
        assert!(!q.has_active_jobs());
    }

    #[test]
    fn enqueue_start_fail() {
        let mut q = JobQueue::new();
        let id = q.enqueue("/x.jpg".into(), JobKind::Convert, sample_opts());
        q.start(&id).unwrap();
        q.complete_failure(&id, "decode error".into()).unwrap();
        let st = &q.job(&id).unwrap().status;
        assert!(matches!(
            st,
            JobStatus::Failed {
                message: m
            } if m == "decode error"
        ));
    }

    #[test]
    fn cancel_queued() {
        let mut q = JobQueue::new();
        let id = q.enqueue("/y.png".into(), JobKind::Lossless, sample_opts());
        q.cancel(&id).unwrap();
        assert!(matches!(q.job(&id).unwrap().status, JobStatus::Cancelled));
    }

    #[test]
    fn cancel_running() {
        let mut q = JobQueue::new();
        let id = q.enqueue("/z.webp".into(), JobKind::Convert, sample_opts());
        q.start(&id).unwrap();
        q.cancel(&id).unwrap();
        assert!(matches!(q.job(&id).unwrap().status, JobStatus::Cancelled));
        assert!(!q.has_active_jobs());
    }

    #[test]
    fn clear_completed_removes_terminals() {
        let mut q = JobQueue::new();
        let a = q.enqueue("/a.png".into(), JobKind::Lossless, sample_opts());
        let b = q.enqueue("/b.png".into(), JobKind::Lossless, sample_opts());
        q.start(&a).unwrap();
        q.complete_success(&a, None, None).unwrap();
        q.cancel(&b).unwrap();
        assert_eq!(q.jobs().len(), 2);
        q.clear_completed();
        assert!(q.jobs().is_empty());
    }

    #[test]
    fn clear_completed_keeps_queued_and_running() {
        let mut q = JobQueue::new();
        let a = q.enqueue("/a.png".into(), JobKind::Lossless, sample_opts());
        let b = q.enqueue("/b.png".into(), JobKind::Lossless, sample_opts());
        q.start(&b).unwrap();
        q.clear_completed();
        assert_eq!(q.jobs().len(), 2);
        assert!(q.job(&a).is_some());
        assert!(matches!(q.job(&a).unwrap().status, JobStatus::Queued));
        assert!(matches!(
            q.job(&b).unwrap().status,
            JobStatus::Running { .. }
        ));
    }

    #[test]
    fn retry_failed_back_to_queued() {
        let mut q = JobQueue::new();
        let id = q.enqueue("/c.png".into(), JobKind::Convert, sample_opts());
        q.start(&id).unwrap();
        q.complete_failure(&id, "x".into()).unwrap();
        q.retry(&id, None).unwrap();
        assert!(matches!(q.job(&id).unwrap().status, JobStatus::Queued));
    }

    #[test]
    fn retry_lossless_skip_success_back_to_queued() {
        let mut q = JobQueue::new();
        let id = q.enqueue("/c.png".into(), JobKind::Lossless, sample_opts());
        q.start(&id).unwrap();
        q.complete_success(&id, None, None).unwrap();
        let mut patched = sample_opts();
        patched.lossless_write_even_if_larger = true;
        q.retry(&id, Some(patched)).unwrap();
        let j = q.job(&id).unwrap();
        assert!(matches!(j.status, JobStatus::Queued));
        assert!(j.options.lossless_write_even_if_larger);
    }

    #[test]
    fn invalid_start_twice() {
        let mut q = JobQueue::new();
        let id = q.enqueue("/d.png".into(), JobKind::Lossless, sample_opts());
        q.start(&id).unwrap();
        let err = q.start(&id).unwrap_err();
        assert!(matches!(err, QueueError::InvalidTransition(_)));
    }

    #[test]
    fn update_progress_only_when_running() {
        let mut q = JobQueue::new();
        let id = q.enqueue("/e.png".into(), JobKind::Lossless, sample_opts());
        assert!(q.update_progress(&id, 0.5).is_err());
        q.start(&id).unwrap();
        q.update_progress(&id, 0.42).unwrap();
        assert!(matches!(
            q.job(&id).unwrap().status,
            JobStatus::Running {
                progress: Some(p)
            } if (p - 0.42).abs() < f32::EPSILON
        ));
    }
}
