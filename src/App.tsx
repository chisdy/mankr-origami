import { useCallback, useEffect, useMemo, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { HugeiconsIcon } from '@hugeicons/react'
import {
  Cancel01Icon,
  Delete01Icon,
  InboxIcon,
  PlayIcon,
  Refresh01Icon,
} from '@hugeicons/core-free-icons'
import { toast } from 'sonner'
import { AppShell, type ShellPage, type WorkspaceMode } from '@/layout/AppShell'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Progress } from '@/components/ui/progress'
import { ImageImportCard } from '@/features/jobs/ImageImportCard'
import { SettingsPage } from '@/features/settings/SettingsPage'
import { defaultConvertOptions, defaultLosslessOptions } from '@/features/jobs/defaults'
import { useJobQueue } from '@/hooks/use-job-queue'
import { useOutputSettings } from '@/hooks/use-output-settings'
import type { Job, JobOptions, JobStatus } from '@/types/job'
import {
  isRecord,
  jobCanRetry,
  jobFailedMessage,
  jobIsQueued,
  jobIsRunning,
  jobIsSucceeded,
  jobIsTerminal,
  jobSucceededOutputPath,
} from '@/types/job'
import { cn } from '@/lib/utils'

function statusLabel(s: JobStatus | null | undefined): string {
  if (s == null) return '未知'
  // 单元变体经 serde 序列化为裸字符串
  if (s === 'queued') return '排队中'
  if (s === 'cancelled') return '已取消'
  // 结构变体为标签对象
  if (isRecord(s)) {
    if ('running' in s) return '进行中'
    if ('succeeded' in s) return '已完成'
    if ('failed' in s) return '失败'
  }
  return '未知'
}

/** 成功但未写出文件时（无损「体积未减小」）避免被误认为失败 */
function jobStatusBadgeText(job: Job): string {
  if (
    jobIsSucceeded(job) &&
    jobSucceededOutputPath(job) === null &&
    job.kind === 'lossless'
  ) {
    return '已完成 · 未写入新文件'
  }
  return statusLabel(job.status)
}

function formatBytes(n: number | null | undefined): string {
  if (n == null || !Number.isFinite(n) || n < 0) return '—'
  const units = ['B', 'KB', 'MB', 'GB'] as const
  let v = n
  let i = 0
  while (v >= 1024 && i < units.length - 1) {
    v /= 1024
    i += 1
  }
  const digits = i === 0 ? 0 : 1
  return `${v.toFixed(digits)} ${units[i]}`
}

/** 相对输入体积的节省比例（百分比），与常见「压缩率」口语一致 */
function compressionPercentSaved(
  inputBytes: number | null | undefined,
  outputBytes: number | null | undefined,
): string | null {
  if (
    inputBytes == null ||
    outputBytes == null ||
    !Number.isFinite(inputBytes) ||
    !Number.isFinite(outputBytes) ||
    inputBytes <= 0
  ) {
    return null
  }
  if (outputBytes >= inputBytes) return '0%'
  const pct = (1 - outputBytes / inputBytes) * 100
  return `${pct.toFixed(1)}%`
}

function runningProgressPercent(status: JobStatus | unknown): number {
  if (!isRecord(status) || !('running' in status)) return 0
  const inner = (status as { running?: { progress?: unknown } }).running
  if (!isRecord(inner)) return 0
  const p = inner.progress
  if (p == null || typeof p !== 'number' || !Number.isFinite(p)) return 0
  return Math.round(Math.min(1, Math.max(0, p)) * 100)
}

function JobRow({
  job,
  onCancel,
  onRetry,
  onStart,
  onStillSaveLossless,
}: {
  job: Job
  onCancel: (id: string) => void
  onRetry: (id: string, options?: JobOptions) => void
  onStart: (id: string) => void
  onStillSaveLossless?: (job: Job) => void
}) {
  const running = jobIsRunning(job)
  const terminal = jobIsTerminal(job)
  const srcFmt = job.sourceFormatLabel?.trim()
  const tgtFmt = job.targetFormatLabel?.trim()

  const inputB = job.inputSizeBytes ?? null
  const succeeded = jobIsSucceeded(job)
  const succOutPath = succeeded ? jobSucceededOutputPath(job) : undefined
  const outputB = succeeded ? (job.outputSizeBytes ?? null) : null
  const savedPct = compressionPercentSaved(inputB, outputB)
  const showSkippedLine = succeeded && succOutPath === null
  const failMsg = jobFailedMessage(job)

  const pathId = `job-path-${job.id}`
  const progressPct = runningProgressPercent(job.status)
  /** 无损优化耗时不透明（oxipng/Zopfli），用不确定进度避免假百分比停在 28%/32% */
  const losslessIndeterminate = running && job.kind === 'lossless'

  return (
    <article
      className={cn(
        'origami-glass rounded-xl p-3.5 text-xs transition-shadow duration-200 motion-reduce:transition-none',
        running && 'origami-job-running',
      )}
      aria-busy={running}
      aria-labelledby={pathId}
    >
      <div className="flex items-center justify-between gap-2">
        <div className="flex flex-wrap items-center gap-1.5">
          <Badge
            variant="outline"
            className="shrink-0 border-primary/35 bg-primary/10 font-sans font-medium text-foreground"
          >
            {jobStatusBadgeText(job)}
          </Badge>
          <Badge
            variant="secondary"
            className="shrink-0 border border-border/60 bg-muted/60 font-sans text-xs font-medium"
          >
            {job.kind === 'lossless' ? '无损' : '转换'}
          </Badge>
        </div>
        <span
          className="truncate font-mono text-[10px] text-muted-foreground tabular-nums tracking-wide"
          title={String(job.id)}
        >
          {String(job.id).slice(0, 8)}
          {String(job.id).length > 8 ? '…' : ''}
        </span>
      </div>
      {running ? (
        <div className="mt-2.5 space-y-1.5">
          <div className="flex items-center justify-between gap-2 font-sans text-xs text-muted-foreground">
            <span>进度</span>
            <span className="tabular-nums text-foreground">
              {losslessIndeterminate ? '计算中' : `${progressPct}%`}
            </span>
          </div>
          <Progress
            className="h-2 rounded-md"
            indeterminate={losslessIndeterminate}
            value={losslessIndeterminate ? undefined : progressPct}
            aria-label={
              losslessIndeterminate
                ? '正在无损优化，无确定百分比'
                : `处理进度 ${progressPct}%`
            }
          />
        </div>
      ) : null}
      <p
        id={pathId}
        className="mt-2 break-all font-sans text-sm leading-snug text-foreground"
        title={job.inputPath}
      >
        {job.inputPath}
      </p>
      {srcFmt &&
      tgtFmt &&
      (job.kind === 'convert' || srcFmt !== tgtFmt) ? (
        <p className="mt-1 font-sans text-xs text-muted-foreground">
          {job.kind === 'convert' ? '转换格式（前 → 后）' : '格式'}：{srcFmt} →{' '}
          {tgtFmt}
        </p>
      ) : null}
      <p className="mt-1 font-sans text-xs text-muted-foreground">
        <span className="text-foreground/90">原始</span> {formatBytes(inputB)}
        {' · '}
        <span className="text-foreground/90">输出</span>{' '}
        {succeeded
          ? showSkippedLine
            ? job.kind === 'lossless'
              ? '无（体积未减小）'
              : '无输出文件'
            : formatBytes(outputB)
          : running
            ? '…'
            : '—'}
        {' · '}
        <span className="text-foreground/90">压缩率</span>{' '}
        {succeeded
          ? showSkippedLine
            ? '0%（无新文件）'
            : savedPct ?? '—'
          : running
            ? '…'
            : '—'}
      </p>
      {showSkippedLine && job.kind === 'lossless' ? (
        <div className="mt-2 space-y-2">
          <p className="rounded-lg border border-border/60 bg-muted/30 px-2.5 py-2 font-sans text-xs leading-relaxed text-muted-foreground">
            无损任务仅在重新编码后体积更小时才写入带 _origami 后缀的新文件。本次结果未小于原文件，因此未生成新文件，源文件未被修改。若需要强制另存为其它格式，请在左侧菜单切换到「格式转换」。
          </p>
          {!job.options.losslessWriteEvenIfLarger && onStillSaveLossless ? (
            <button
              type="button"
              className="font-sans text-xs text-primary underline decoration-primary/40 underline-offset-2 hover:decoration-primary"
              onClick={() => onStillSaveLossless(job)}
            >
              仍要保存文件
            </button>
          ) : null}
        </div>
      ) : showSkippedLine ? (
        <p className="mt-1 font-sans text-xs text-muted-foreground">
          任务已完成，但未生成输出路径（非预期情况时可重试或反馈）。
        </p>
      ) : null}
      {failMsg ? (
        <p
          role="alert"
          className="mt-2 rounded-lg border border-destructive/40 bg-destructive/10 px-2.5 py-2 font-sans text-xs leading-relaxed text-destructive"
          title={failMsg}
        >
          失败原因：{failMsg}
        </p>
      ) : null}
      <div className="mt-3 flex flex-wrap gap-2">
        {!running && !terminal ? (
          <>
            <Button
              type="button"
              size="sm"
              variant="secondary"
              onClick={() => onStart(job.id)}
            >
              <HugeiconsIcon icon={PlayIcon} aria-hidden={true} />
              开始处理
            </Button>
            <Button
              type="button"
              size="sm"
              variant="ghost"
              onClick={() => onCancel(job.id)}
            >
              <HugeiconsIcon icon={Cancel01Icon} aria-hidden={true} />
              取消
            </Button>
          </>
        ) : null}
        {running ? (
          <Button type="button" size="sm" variant="ghost" onClick={() => onCancel(job.id)}>
            <HugeiconsIcon icon={Cancel01Icon} aria-hidden={true} />
            取消
          </Button>
        ) : null}
        {terminal && jobCanRetry(job) ? (
          <Button type="button" size="sm" variant="outline" onClick={() => onRetry(job.id)}>
            <HugeiconsIcon icon={Refresh01Icon} aria-hidden={true} />
            重试
          </Button>
        ) : null}
      </div>
    </article>
  )
}

function App() {
  const [shellPage, setShellPage] = useState<ShellPage>('import')
  const [mode, setMode] = useState<WorkspaceMode>('lossless')
  const [losslessOptions, setLosslessOptions] = useState(defaultLosslessOptions)
  const [convertOptions, setConvertOptions] = useState(defaultConvertOptions)

  const output = useOutputSettings()
  const queueBridge = useJobQueue()
  const {
    jobs,
    isTauri,
    enqueuePaths,
    cancelJob,
    retryJob,
    startJob,
    startAllPending,
    clearCompleted,
  } = queueBridge

  const handleLosslessOptionsChange = useCallback((next: JobOptions) => {
    setLosslessOptions((prev) => {
      if (Boolean(prev.losslessWriteEvenIfLarger) !== Boolean(next.losslessWriteEvenIfLarger)) {
        void invoke('set_lossless_prefs', {
          payload: { losslessWriteEvenIfLarger: Boolean(next.losslessWriteEvenIfLarger) },
        })
      }
      return next
    })
  }, [])

  useEffect(() => {
    if (!isTauri) return
    let unlisten: UnlistenFn | undefined
    const run = async () => {
      try {
        const snap = await invoke<{ losslessWriteEvenIfLarger: boolean }>('get_lossless_prefs')
        setLosslessOptions((o) => ({
          ...o,
          losslessWriteEvenIfLarger: snap.losslessWriteEvenIfLarger,
        }))
        unlisten = await listen<{ losslessWriteEvenIfLarger: boolean }>(
          'lossless-prefs-updated',
          (e) => {
            setLosslessOptions((o) => ({
              ...o,
              losslessWriteEvenIfLarger: e.payload.losslessWriteEvenIfLarger,
            }))
          },
        )
      } catch {
        /* 读取失败时保留组件内默认 */
      }
    }
    void run()
    return () => {
      void unlisten?.()
    }
  }, [isTauri])

  const handleStillSaveLossless = useCallback(
    async (job: Job) => {
      if (!isTauri) return
      try {
        await invoke('set_lossless_prefs', {
          payload: { losslessWriteEvenIfLarger: true },
        })
        setLosslessOptions((o) => ({ ...o, losslessWriteEvenIfLarger: true }))
        const merged: JobOptions = {
          ...defaultLosslessOptions(),
          ...job.options,
          losslessWriteEvenIfLarger: true,
        }
        await retryJob(job.id, merged)
        await startJob(job.id)
      } catch {
        /* 忽略 */
      }
    },
    [isTauri, retryJob, startJob],
  )

  const modeLabel = mode === 'lossless' ? '无损压缩' : '格式转换'
  const kind = mode === 'lossless' ? 'lossless' : 'convert'
  const jobOptions = mode === 'lossless' ? losslessOptions : convertOptions
  const setJobOptions =
    mode === 'lossless' ? handleLosslessOptionsChange : setConvertOptions

  const filteredJobs = useMemo(() => jobs.filter((j) => j.kind === kind), [jobs, kind])

  const queueSubtitle = useMemo(() => {
    const n = filteredJobs.length
    if (n === 0) return '暂无任务，添加图片后将显示在此'
    if (filteredJobs.some(jobIsRunning)) return `共 ${n} 条 · 含进行中`
    return `共 ${n} 条`
  }, [filteredJobs])

  const hasQueuedJobs = useMemo(
    () => filteredJobs.some(jobIsQueued),
    [filteredJobs],
  )

  const hasTerminalJobs = useMemo(
    () => filteredJobs.some(jobIsTerminal),
    [filteredJobs],
  )

  const handleStartAll = useCallback(async () => {
    if (!isTauri) return
    try {
      const started = await startAllPending(kind)
      if (started > 0) toast.success(`已开始处理 ${started} 个任务`)
    } catch (e) {
      toast.error(String(e))
    }
  }, [isTauri, startAllPending, kind])

  const handleClearCompleted = useCallback(async () => {
    if (!isTauri) return
    try {
      await clearCompleted()
    } catch (e) {
      toast.error(String(e))
    }
  }, [isTauri, clearCompleted])

  const importPane = (
    <ImageImportCard
      kind={kind}
      modeLabel={modeLabel}
      jobOptions={jobOptions}
      enqueuePaths={enqueuePaths}
    />
  )

  const settingsPane = (
    <SettingsPage
      isTauri={isTauri}
      mode={mode}
      jobOptions={jobOptions}
      onJobOptionsChange={setJobOptions}
      output={output}
    />
  )

  const taskPane = (
    <div className="space-y-3 p-4 font-sans text-sm" role="list" aria-label="任务列表">
      {hasQueuedJobs || hasTerminalJobs ? (
        <div className="flex items-center justify-between gap-2">
          {hasTerminalJobs ? (
            <Button
              type="button"
              size="sm"
              variant="ghost"
              onClick={() => void handleClearCompleted()}
            >
              <HugeiconsIcon icon={Delete01Icon} aria-hidden={true} />
              清空已完成
            </Button>
          ) : <span />}
          {hasQueuedJobs ? (
            <Button
              type="button"
              size="sm"
              onClick={() => void handleStartAll()}
            >
              <HugeiconsIcon icon={PlayIcon} aria-hidden={true} />
              开始处理全部
            </Button>
          ) : null}
        </div>
      ) : null}
      {filteredJobs.length === 0 ? (
        <p
          className="flex flex-col items-center gap-3 px-2 py-10 text-center text-muted-foreground"
          role="status"
        >
          <HugeiconsIcon
            icon={InboxIcon}
            size={32}
            aria-hidden={true}
            className="text-primary/50"
          />
          <span className="max-w-[14rem] text-xs leading-relaxed">
            当前模式下暂无任务。添加图片或切换左侧菜单后，进度将显示在这里。
          </span>
        </p>
      ) : (
        filteredJobs.map((job) => (
          <div key={job.id} role="listitem">
            <JobRow
              job={job}
              onCancel={(id) => void cancelJob(id)}
              onRetry={(id, opts) => void retryJob(id, opts)}
              onStart={(id) => void startJob(id)}
              onStillSaveLossless={(j) => void handleStillSaveLossless(j)}
            />
          </div>
        ))
      )}
    </div>
  )

  return (
    <AppShell
      mode={mode}
      onModeChange={setMode}
      shellPage={shellPage}
      onShellPageChange={setShellPage}
      queueSubtitle={queueSubtitle}
      importPane={importPane}
      taskPane={taskPane}
      settingsPane={settingsPane}
    />
  )
}

export default App
