import type { ReactNode } from 'react'
import { HugeiconsIcon } from '@hugeicons/react'
import { CogIcon, Exchange01Icon, MagicWand01Icon } from '@hugeicons/core-free-icons'
import { Button } from '@/components/ui/button'
import { ScrollArea } from '@/components/ui/scroll-area'
import { cn } from '@/lib/utils'

export type WorkspaceMode = 'lossless' | 'convert'

export type ShellPage = 'import' | 'settings'

type AppShellProps = {
  mode: WorkspaceMode
  onModeChange: (mode: WorkspaceMode) => void
  shellPage: ShellPage
  onShellPageChange: (page: ShellPage) => void
  /** 任务区副标题 */
  queueSubtitle?: string
  /** 导入页：上 — 添加图片 */
  importPane: ReactNode
  /** 导入页：下 — 当前模式任务列表 */
  taskPane: ReactNode
  /** 设置页：右侧整栏 */
  settingsPane: ReactNode
}

export function AppShell({
  mode,
  onModeChange,
  shellPage,
  onShellPageChange,
  queueSubtitle = '当前模式下的任务',
  importPane,
  taskPane,
  settingsPane,
}: AppShellProps) {
  const goImport = (next: WorkspaceMode) => {
    onModeChange(next)
    onShellPageChange('import')
  }

  return (
    <div className="origami-canvas flex h-screen w-full overflow-hidden text-foreground">
      <aside className="origami-rail flex w-[13.5rem] shrink-0 flex-col border-r border-border/50 sm:w-56">
        <div className="shrink-0 border-b border-border/50 px-4 py-5">
          <p className="font-display text-2xl font-bold tracking-tight text-foreground">折纸</p>
          <p className="mt-1 font-sans text-xs font-medium text-muted-foreground">
            mankr · 本地图片处理
          </p>
        </div>

        <nav className="flex flex-col gap-1 p-2" aria-label="主菜单">
          <Button
            type="button"
            variant="ghost"
            className={cn(
              'h-11 justify-start gap-2 rounded-lg px-3 font-sans text-sm font-medium',
              shellPage === 'import' && mode === 'lossless'
                ? 'origami-nav-active text-foreground'
                : 'text-muted-foreground hover:bg-muted/50 hover:text-foreground',
            )}
            aria-current={shellPage === 'import' && mode === 'lossless' ? 'page' : undefined}
            onClick={() => goImport('lossless')}
          >
            <HugeiconsIcon icon={MagicWand01Icon} size={18} aria-hidden={true} className="shrink-0" />
            无损压缩
          </Button>
          <Button
            type="button"
            variant="ghost"
            className={cn(
              'h-11 justify-start gap-2 rounded-lg px-3 font-sans text-sm font-medium',
              shellPage === 'import' && mode === 'convert'
                ? 'origami-nav-active text-foreground'
                : 'text-muted-foreground hover:bg-muted/50 hover:text-foreground',
            )}
            aria-current={shellPage === 'import' && mode === 'convert' ? 'page' : undefined}
            onClick={() => goImport('convert')}
          >
            <HugeiconsIcon icon={Exchange01Icon} size={18} aria-hidden={true} className="shrink-0" />
            格式转换
          </Button>
        </nav>

        <div className="min-h-0 flex-1" aria-hidden />

        <div className="shrink-0 border-t border-border/50 p-2">
          <Button
            type="button"
            variant="ghost"
            className={cn(
              'h-11 w-full justify-start gap-2 rounded-lg px-3 font-sans text-sm font-medium',
              shellPage === 'settings'
                ? 'origami-nav-active text-foreground'
                : 'text-muted-foreground hover:bg-muted/50 hover:text-foreground',
            )}
            aria-current={shellPage === 'settings' ? 'page' : undefined}
            onClick={() => onShellPageChange('settings')}
          >
            <HugeiconsIcon icon={CogIcon} size={18} aria-hidden={true} className="shrink-0" />
            设置
          </Button>
        </div>
      </aside>

      <div className="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden">
        {shellPage === 'settings' ? (
          <main
            id="workspace-main"
            className="min-h-0 flex-1 overflow-y-auto"
            tabIndex={-1}
            aria-labelledby="settings-heading"
          >
            {settingsPane}
          </main>
        ) : (
          <div className="flex min-h-0 flex-1 flex-col overflow-hidden">
            <section
              className="origami-import-deck shrink-0 px-4 py-4 sm:px-6 sm:py-5"
              aria-labelledby="import-card-title"
            >
              <div className="mx-auto w-full max-w-3xl">{importPane}</div>
            </section>
            <aside
              className="origami-fold-panel flex min-h-0 min-w-0 flex-1 flex-col"
              aria-labelledby="task-panel-title"
            >
              <div className="shrink-0 border-b border-border/40 px-4 py-3 sm:px-6">
                <h2
                  id="task-panel-title"
                  className="font-display text-sm font-semibold tracking-tight text-foreground"
                >
                  任务进度
                </h2>
                <p className="mt-0.5 font-sans text-xs text-muted-foreground">
                  {queueSubtitle}
                </p>
              </div>
              <ScrollArea className="min-h-0 flex-1">{taskPane}</ScrollArea>
            </aside>
          </div>
        )}
      </div>
    </div>
  )
}
