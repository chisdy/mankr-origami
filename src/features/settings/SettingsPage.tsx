import { HugeiconsIcon } from '@hugeicons/react'
import { CogIcon, FolderCogIcon, FolderOpenIcon, FolderUploadIcon } from '@hugeicons/core-free-icons'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card'
import { JobOptionsPanel } from '@/features/jobs/JobOptionsPanel'
import type { WorkspaceMode } from '@/layout/AppShell'
import type { JobOptions } from '@/types/job'

type OutputApi = ReturnType<
  (typeof import('@/hooks/use-output-settings'))['useOutputSettings']
>

type SettingsPageProps = {
  isTauri: boolean
  mode: WorkspaceMode
  jobOptions: JobOptions
  onJobOptionsChange: (next: JobOptions) => void
  output: OutputApi
}

export function SettingsPage({
  isTauri,
  mode,
  jobOptions,
  onJobOptionsChange,
  output,
}: SettingsPageProps) {
  return (
    <div className="origami-stagger flex min-h-0 flex-1 flex-col gap-6 overflow-y-auto px-5 py-6 sm:px-8 sm:py-8">
      <div className="flex max-w-3xl flex-col gap-2">
        <div className="flex items-center gap-2 text-muted-foreground">
          <HugeiconsIcon icon={CogIcon} size={20} aria-hidden={true} className="shrink-0" />
          <span className="font-sans text-xs font-medium tracking-wide">偏好</span>
        </div>
        <h1
          id="settings-heading"
          className="font-display text-2xl font-bold tracking-tight text-foreground sm:text-3xl"
        >
          设置
        </h1>
        <p className="max-w-xl font-sans text-sm leading-relaxed text-muted-foreground">
          在左侧菜单切换「无损压缩 / 格式转换」；此处配置当前模式下的选项与输出目录。
        </p>
      </div>

      <div className="flex max-w-3xl flex-col gap-6">
        {isTauri ? (
          <JobOptionsPanel mode={mode} options={jobOptions} onChange={onJobOptionsChange} />
        ) : (
          <p className="font-sans text-sm text-muted-foreground">
            在浏览器预览中无法持久化设置；请使用桌面应用（pnpm tauri dev）管理选项与输出目录。
          </p>
        )}

        {isTauri ? (
          <Card className="origami-glass border-border/50 shadow-none ring-0">
            <CardHeader className="border-b border-border/40 pb-4">
              <CardTitle className="font-display text-lg font-semibold tracking-tight">输出位置</CardTitle>
              <CardDescription className="font-sans text-xs leading-relaxed">
                默认与源文件同目录；固定目录未选择前仍按同目录处理。
              </CardDescription>
            </CardHeader>
            <CardContent className="flex flex-col gap-3 font-sans text-sm">
              <div className="flex flex-wrap gap-2">
                <Button
                  type="button"
                  size="sm"
                  variant={output.settings.mode === 'alongsideSource' ? 'secondary' : 'outline'}
                  onClick={() => void output.setAlongsideSource()}
                >
                  <HugeiconsIcon icon={FolderOpenIcon} aria-hidden={true} />
                  与源文件同目录
                </Button>
                <Button
                  type="button"
                  size="sm"
                  variant={output.settings.mode === 'fixedDirectory' ? 'secondary' : 'outline'}
                  onClick={() => void output.setFixedDirectoryModePending()}
                >
                  <HugeiconsIcon icon={FolderCogIcon} aria-hidden={true} />
                  固定输出目录
                </Button>
              </div>
              {output.settings.mode === 'fixedDirectory' ? (
                <div className="flex flex-col gap-2 rounded-xl border border-dashed border-primary/30 bg-primary/5 p-3">
                  <Button
                    type="button"
                    size="sm"
                    variant="default"
                    className="w-fit"
                    onClick={() => void output.pickFixedDirectory()}
                  >
                    <HugeiconsIcon icon={FolderUploadIcon} aria-hidden={true} />
                    选择文件夹…
                  </Button>
                  <p className="break-all font-sans text-xs text-muted-foreground">
                    {output.settings.fixedDirectory
                      ? `当前：${output.settings.fixedDirectory}`
                      : '尚未选择目录（写入时将回退为与源同目录）'}
                  </p>
                </div>
              ) : null}
            </CardContent>
          </Card>
        ) : null}
      </div>
    </div>
  )
}
