import type { ReactNode } from 'react'
import { Button } from '@/components/ui/button'
import { ScrollArea } from '@/components/ui/scroll-area'
import { Separator } from '@/components/ui/separator'
import { cn } from '@/lib/utils'

export type WorkspaceMode = 'lossless' | 'convert'

type AppShellProps = {
  mode: WorkspaceMode
  onModeChange: (mode: WorkspaceMode) => void
  /** 是否显示右侧队列栏（有进行中任务时必为 true；Tauri 下只要有任务也显示以便操作） */
  queueVisible: boolean
  /** 侧栏副标题，如「含进行中任务」 */
  queueSubtitle?: string
  /** 开发时用于验证三栏；接入真实队列后由后端状态驱动 */
  onToggleDemoActiveJobs?: () => void
  main: ReactNode
  queue: ReactNode
}

export function AppShell({
  mode,
  onModeChange,
  queueVisible,
  queueSubtitle = '统一队列',
  onToggleDemoActiveJobs,
  main,
  queue,
}: AppShellProps) {
  return (
    <div className="flex h-screen w-full overflow-hidden bg-background text-foreground">
      <aside
        className={cn(
          'flex w-56 shrink-0 flex-col border-r border-border bg-card',
        )}
      >
        <div className="px-4 py-3">
          <p className="text-sm font-semibold tracking-tight">mankr origami</p>
          <p className="text-xs text-muted-foreground">本地图片处理</p>
        </div>
        <Separator />
        <nav className="flex flex-col gap-1 p-2" aria-label="主功能">
          <Button
            type="button"
            variant={mode === 'lossless' ? 'secondary' : 'ghost'}
            className="justify-start"
            onClick={() => onModeChange('lossless')}
          >
            无损压缩
          </Button>
          <Button
            type="button"
            variant={mode === 'convert' ? 'secondary' : 'ghost'}
            className="justify-start"
            onClick={() => onModeChange('convert')}
          >
            格式转换
          </Button>
        </nav>
        <div className="min-h-0 flex-1" aria-hidden />
        {import.meta.env.DEV && onToggleDemoActiveJobs ? (
          <>
            <Separator />
            <div className="p-2">
              <Button
                type="button"
                size="sm"
                variant="outline"
                className="w-full"
                onClick={onToggleDemoActiveJobs}
              >
                {queueVisible ? '隐藏队列栏' : '预览三栏（演示）'}
              </Button>
            </div>
          </>
        ) : null}
      </aside>

      <div className="flex min-h-0 min-w-0 flex-1">
        <main className="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden">
          {main}
        </main>
        {queueVisible ? (
          <aside
            className="flex min-h-0 w-[min(100%,20rem)] shrink-0 flex-col border-l border-border bg-muted/30"
            aria-label="任务队列"
          >
            <div className="border-b border-border px-3 py-2">
              <p className="text-sm font-medium">任务队列</p>
              <p className="text-xs text-muted-foreground">{queueSubtitle}</p>
            </div>
            <ScrollArea className="min-h-0 flex-1">{queue}</ScrollArea>
          </aside>
        ) : null}
      </div>
    </div>
  )
}
