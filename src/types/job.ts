/** 与 Rust `models::Job` / `JobStatus`（serde camelCase）对齐。
 *
 * serde 默认外部标签表示：单元变体序列化为**裸字符串**，结构变体序列化为**标签对象**。
 * 即 `Queued` → `"queued"`、`Cancelled` → `"cancelled"`；`Running{..}` → `{running:{progress}}` 等。
 * 判断函数须同时处理字符串与对象两种形态，勿对 status 直接用 `in`（字符串上会抛 TypeError）。 */
export type JobKind = 'lossless' | 'convert'

export type JobStatus =
  | 'queued'
  | { running: { progress: number | null } }
  | { succeeded: { outputPath: string | null } }
  | { failed: { message: string } }
  | 'cancelled'

export type JobOptions = {
  stripMetadata: boolean
  /** 无损：未缩小时仍写出 `_origami`；默认 false */
  losslessWriteEvenIfLarger?: boolean
  targetFormat?: 'jpeg' | 'png' | 'webp'
  jpegQuality?: number
  webpLossless?: boolean
  webpQuality?: number
}

export type Job = {
  id: string
  inputPath: string
  kind: JobKind
  status: JobStatus
  options: JobOptions
  createdAtMs: number
  /** 字节；任务开始后由后端填入 */
  inputSizeBytes?: number | null
  /** 成功写出后填入 */
  outputSizeBytes?: number | null
  sourceFormatLabel?: string | null
  targetFormatLabel?: string | null
}

export function isRecord(v: unknown): v is Record<string, unknown> {
  return v != null && typeof v === 'object' && !Array.isArray(v)
}

export function jobIsSucceeded(j: Job): boolean {
  return isRecord(j.status) && 'succeeded' in j.status
}

/** 仅在 `jobIsSucceeded` 为真时有意义；异常 payload 时返回 `undefined` */
export function jobSucceededOutputPath(
  j: Job,
): string | null | undefined {
  if (!jobIsSucceeded(j)) return undefined
  const inner = (j.status as { succeeded?: unknown }).succeeded
  if (!isRecord(inner) || !('outputPath' in inner)) return undefined
  const p = inner.outputPath
  if (p === null) return null
  if (typeof p === 'string') return p
  return undefined
}

/** 避免 `in` 作用在 null/undefined/string 上导致整页崩溃 */
export function jobIsRunning(j: Job): boolean {
  return isRecord(j.status) && 'running' in j.status
}

export function jobIsQueued(j: Job): boolean {
  return j.status === 'queued'
}

export function jobIsTerminal(j: Job): boolean {
  const s = j.status
  // 字符串态只可能是 'queued' | 'cancelled'（serde 单元变体）；仅 cancelled 为终态
  if (typeof s === 'string') return s === 'cancelled'
  return 'succeeded' in s || 'failed' in s || 'cancelled' in s
}

export function jobCanRetry(j: Job): boolean {
  const s = j.status
  if (typeof s === 'string') {
    // 字符串态里仅 cancelled 可重试（queued 本就处于待处理，无需 retry）
    return s === 'cancelled'
  }
  if ('failed' in s || 'cancelled' in s) return true
  if (
    j.kind === 'lossless' &&
    'succeeded' in s &&
    jobSucceededOutputPath(j) === null
  ) {
    return true
  }
  return false
}

/** 失败任务的后端错误文案，便于排查「无法打开图片」等真实错误 */
export function jobFailedMessage(j: Job): string | undefined {
  const s = j.status
  if (typeof s === 'string' || !isRecord(s) || !('failed' in s)) return undefined
  const inner = (s as { failed?: unknown }).failed
  if (!isRecord(inner) || typeof inner.message !== 'string') return undefined
  const t = inner.message.trim()
  return t.length > 0 ? t : undefined
}
