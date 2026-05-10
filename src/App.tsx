import { useCallback, useState } from 'react'
import { AppShell, type WorkspaceMode } from '@/layout/AppShell'
import { Badge } from '@/components/ui/badge'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card'
import { Separator } from '@/components/ui/separator'

function App() {
  const [mode, setMode] = useState<WorkspaceMode>('lossless')
  const [hasActiveJobs, setHasActiveJobs] = useState(false)

  const toggleDemoActiveJobs = useCallback(() => {
    setHasActiveJobs((v) => !v)
  }, [])

  const modeLabel = mode === 'lossless' ? '无损压缩' : '格式转换'

  const main = (
    <div className="flex min-h-0 flex-1 flex-col gap-4 p-4">
      <div className="flex flex-wrap items-center gap-2">
        <h1 className="text-lg font-semibold">工作区</h1>
        <Badge variant="secondary">{modeLabel}</Badge>
      </div>
      <Card className="min-h-[12rem] flex-1 border-dashed">
        <CardHeader>
          <CardTitle className="text-base">拖入图片</CardTitle>
          <CardDescription>
            将文件或文件夹拖到此处（接入 Tauri 后启用）
          </CardDescription>
        </CardHeader>
        <CardContent className="flex flex-1 flex-col items-center justify-center gap-2 text-center text-sm text-muted-foreground">
          <p>占位：拖放区域</p>
          <Separator className="my-2 max-w-xs" />
          <p className="text-xs">参数与输出选项将出现在此处</p>
        </CardContent>
      </Card>
    </div>
  )

  const queue = (
    <div className="space-y-2 p-3 text-sm">
      <p className="text-muted-foreground">
        暂无任务。处理开始后，进度与结果将显示在这里。
      </p>
    </div>
  )

  return (
    <AppShell
      mode={mode}
      onModeChange={setMode}
      hasActiveJobs={hasActiveJobs}
      onToggleDemoActiveJobs={toggleDemoActiveJobs}
      main={main}
      queue={queue}
    />
  )
}

export default App
