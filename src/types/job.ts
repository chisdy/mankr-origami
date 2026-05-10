/** 与 Rust `models::Job` / `JobStatus`（serde camelCase）对齐 */

export type JobKind = 'lossless' | 'convert'

export type JobStatus =
  | { queued: null }
  | { running: { progress: number | null } }
  | { succeeded: { outputPath: string | null } }
  | { failed: { message: string } }
  | { cancelled: null }

export type Job = {
  id: string
  inputPath: string
  kind: JobKind
  status: JobStatus
  options: { stripMetadata: boolean }
  createdAtMs: number
}

export function jobIsRunning(j: Job): boolean {
  return 'running' in j.status
}

export function jobIsTerminal(j: Job): boolean {
  return (
    'succeeded' in j.status ||
    'failed' in j.status ||
    'cancelled' in j.status
  )
}

export function jobCanRetry(j: Job): boolean {
  return 'failed' in j.status || 'cancelled' in j.status
}
