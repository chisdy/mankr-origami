import { useCallback, useState } from 'react'
import { AppShell, type WorkspaceMode } from '@/layout/AppShell'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card'
import { Separator } from '@/components/ui/separator'
import { useJobQueue } from '@/hooks/use-job-queue'
import type { Job, JobStatus } from '@/types/job'
import { jobCanRetry, jobIsRunning, jobIsTerminal } from '@/types/job'

function statusLabel(s: JobStatus): string {
  if ('queued' in s) return '排队中'
  if ('running' in s) return '进行中'
  if ('succeeded' in s) return '已完成'
  if ('failed' in s) return '失败'
  if ('cancelled' in s) return '已取消'
  return '未知'
}

function JobRow({
  job,
  onCancel,
  onRetry,
  onDevStart,
}: {
  job: Job
  onCancel: (id: string) => void
  onRetry: (id: string) => void
  onDevStart: (id: string) => void
}) {
  const running = jobIsRunning(job)
  const terminal = jobIsTerminal(job)
  return (
    <div className="rounded-md border border-border bg-card p-2 text-xs">
      <div className="flex items-center justify-between gap-2">
        <Badge variant="outline" className="shrink-0 font-normal">
          {statusLabel(job.status)}
        </Badge>
        <span className="truncate text-muted-foreground" title={job.id}>
          {job.id.slice(0, 8)}…
        </span>
      </div>
      <p className="mt-1 break-all text-foreground" title={job.inputPath}>
        {job.inputPath}
      </p>
      <div className="mt-2 flex flex-wrap gap-1">
        {!running && !terminal ? (
          <>
            <Button
              type="button"
              size="sm"
              variant="secondary"
              className="h-7 text-[11px]"
              onClick={() => onDevStart(job.id)}
            >
              开始（演示）
            </Button>
            <Button
              type="button"
              size="sm"
              variant="ghost"
              className="h-7 text-[11px]"
              onClick={() => onCancel(job.id)}
            >
              取消
            </Button>
          </>
        ) : null}
        {running ? (
          <Button
            type="button"
            size="sm"
            variant="ghost"
            className="h-7 text-[11px]"
            onClick={() => onCancel(job.id)}
          >
            取消
          </Button>
        ) : null}
        {terminal && jobCanRetry(job) ? (
          <Button
            type="button"
            size="sm"
            variant="outline"
            className="h-7 text-[11px]"
            onClick={() => onRetry(job.id)}
          >
            重试
          </Button>
        ) : null}
      </div>
    </div>
  )
}

function App() {
  const [mode, setMode] = useState<WorkspaceMode>('lossless')
  const [demoHasActiveJobs, setDemoHasActiveJobs] = useState(false)

  const queueBridge = useJobQueue()
  const {
    jobs,
    isTauri,
    hasActiveJobs: tauriActive,
    enqueuePaths,
    cancelJob,
    retryJob,
    clearCompleted,
    devStartJob,
  } = queueBridge

  const queueVisible = isTauri ? jobs.length > 0 : demoHasActiveJobs
  const queueSubtitle = isTauri
    ? tauriActive
      ? '含进行中任务'
      : jobs.length > 0
        ? '等待处理'
        : '统一队列'
    : '演示模式'

  const toggleDemoActiveJobs = useCallback(() => {
    setDemoHasActiveJobs((v) => !v)
  }, [])

  const modeLabel = mode === 'lossless' ? '无损压缩' : '格式转换'

  const kind = mode === 'lossless' ? 'lossless' : 'convert'

  const handleEnqueueDemo = useCallback(async () => {
    const fake = `/demo/sample-${Date.now()}.png`
    await enqueuePaths([fake], kind)
  }, [enqueuePaths, kind])

  const main = (
    <div className="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto p-4">
      <div className="flex flex-wrap items-center gap-2">
        <h1 className="text-lg font-semibold">工作区</h1>
        <Badge variant="secondary">{modeLabel}</Badge>
        {isTauri ? (
          <Badge variant="outline" className="font-normal">
            Tauri 已连接
          </Badge>
        ) : null}
      </div>
      <Card className="min-h-[12rem] flex-1 border-dashed">
        <CardHeader>
          <CardTitle className="text-base">拖入图片</CardTitle>
          <CardDescription>
            将文件或文件夹拖到此处；当前可用下方按钮模拟入队（开发）
          </CardDescription>
        </CardHeader>
        <CardContent className="flex flex-1 flex-col items-center justify-center gap-3 text-center text-sm text-muted-foreground">
          <p>占位：拖放区域</p>
          {isTauri ? (
            <div className="flex flex-wrap justify-center gap-2">
              <Button type="button" size="sm" onClick={() => void handleEnqueueDemo()}>
                入队测试文件
              </Button>
              <Button
                type="button"
                size="sm"
                variant="outline"
                onClick={() => void clearCompleted()}
              >
                清空已完成
              </Button>
            </div>
          ) : (
            <p className="text-xs">在浏览器预览中请用侧栏「预览三栏」；入队需 `pnpm tauri dev`</p>
          )}
          <Separator className="max-w-xs" />
          <p className="text-xs">参数与输出选项将出现在此处</p>
        </CardContent>
      </Card>
    </div>
  )

  const queue = (
    <div className="space-y-2 p-3 text-sm">
      {jobs.length === 0 ? (
        <p className="text-muted-foreground">
          暂无任务。处理开始后，进度与结果将显示在这里。
        </p>
      ) : (
        jobs.map((job) => (
          <JobRow
            key={job.id}
            job={job}
            onCancel={(id) => void cancelJob(id)}
            onRetry={(id) => void retryJob(id)}
            onDevStart={(id) => void devStartJob(id)}
          />
        ))
      )}
    </div>
  )

  return (
    <AppShell
      mode={mode}
      onModeChange={setMode}
      queueVisible={queueVisible}
      queueSubtitle={queueSubtitle}
      onToggleDemoActiveJobs={isTauri ? undefined : toggleDemoActiveJobs}
      main={main}
      queue={queue}
    />
  )
}

export default App
