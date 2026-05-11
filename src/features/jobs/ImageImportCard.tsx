import { useCallback, useEffect, useState } from 'react'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import { open } from '@tauri-apps/plugin-dialog'
import { HugeiconsIcon } from '@hugeicons/react'
import { FolderUploadIcon, ImageUpload01Icon } from '@hugeicons/core-free-icons'
import { toast } from 'sonner'
import { Button } from '@/components/ui/button'
import { cn } from '@/lib/utils'
import type { JobKind, JobOptions } from '@/types/job'

const IMAGE_FILTER = {
  name: '图片',
  extensions: ['png', 'jpg', 'jpeg', 'webp'] as string[],
}

function isTauriEnv(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

type ImageImportCardProps = {
  kind: JobKind
  modeLabel: string
  jobOptions: JobOptions
  enqueuePaths: (paths: string[], kind: JobKind, options: JobOptions) => Promise<string[]>
}

export function ImageImportCard({
  kind,
  modeLabel,
  jobOptions,
  enqueuePaths,
}: ImageImportCardProps) {
  const [dropHover, setDropHover] = useState(false)
  const isTauri = isTauriEnv()

  const runEnqueue = useCallback(
    async (paths: string[]) => {
      if (paths.length === 0) return
      try {
        const ids = await enqueuePaths(paths, kind, jobOptions)
        toast.success(`已入队 ${ids.length} 个任务（${modeLabel}）`)
      } catch (e) {
        toast.error(String(e))
      }
    },
    [enqueuePaths, jobOptions, kind, modeLabel],
  )

  useEffect(() => {
    if (!isTauri) return

    let unlisten: (() => void) | undefined

    void getCurrentWebview()
      .onDragDropEvent((event) => {
        const { payload } = event
        if (payload.type === 'enter' || payload.type === 'over') {
          setDropHover(true)
          return
        }
        if (payload.type === 'leave') {
          setDropHover(false)
          return
        }
        if (payload.type === 'drop') {
          setDropHover(false)
          const paths = payload.paths
          if (paths.length > 0) void runEnqueue([...paths])
        }
      })
      .then((fn) => {
        unlisten = fn
      })
      .catch(() => {
        /* webview API 不可用时忽略 */
      })

    return () => {
      unlisten?.()
    }
  }, [isTauri, runEnqueue])

  const pickFiles = useCallback(async () => {
    const selected = await open({
      title: '选择图片（可多选）',
      multiple: true,
      filters: [IMAGE_FILTER],
    })
    if (!selected) return
    const paths = Array.isArray(selected) ? selected : [selected]
    await runEnqueue(paths)
  }, [runEnqueue])

  const pickFolder = useCallback(async () => {
    const selected = await open({
      title: '选择文件夹（仅扫描该层内的图片）',
      directory: true,
      multiple: false,
    })
    const path = typeof selected === 'string' ? selected : null
    if (!path) return
    await runEnqueue([path])
  }, [runEnqueue])

  return (
    <div
      role="region"
      aria-labelledby="import-card-title"
      className={cn(
        'relative flex min-h-[11rem] flex-col justify-center gap-4 rounded-xl border border-dashed px-4 py-6 transition-[border-color,box-shadow,background-color] duration-300 motion-reduce:transition-none sm:min-h-[12rem] sm:px-6 sm:py-8',
        isTauri && 'origami-glass shadow-none ring-0',
        dropHover && isTauri
          ? 'border-primary/55 bg-primary/12 origami-drop-glow'
          : 'border-border/50 bg-transparent',
        !isTauri && 'border-border/60 bg-muted/20',
      )}
    >
      <div
        className="pointer-events-none absolute -right-12 -top-16 size-44 rounded-full bg-primary/10 blur-3xl sm:size-52"
        aria-hidden
      />
      <div className="relative text-center">
        <h1
          id="import-card-title"
          className="font-display text-lg font-semibold tracking-tight text-foreground sm:text-xl"
        >
          添加图片
        </h1>
        <p className="mx-auto mt-2 max-w-md font-sans text-xs leading-relaxed text-muted-foreground sm:text-sm">
          {isTauri
            ? '将图片或文件夹拖到此处，或使用按钮选择。支持单张、多张或文件夹（文件夹仅扫描直接子文件；JPEG / PNG / WebP）。'
            : `当前为「${modeLabel}」；浏览器预览无法访问本机路径，请使用 pnpm tauri dev。`}
        </p>
      </div>
      {isTauri ? (
        <div className="relative flex flex-wrap items-center justify-center gap-2">
          <Button type="button" size="sm" onClick={() => void pickFiles()}>
            <HugeiconsIcon icon={ImageUpload01Icon} aria-hidden={true} />
            选择图片
          </Button>
          <Button type="button" size="sm" variant="secondary" onClick={() => void pickFolder()}>
            <HugeiconsIcon icon={FolderUploadIcon} aria-hidden={true} />
            选择文件夹
          </Button>
        </div>
      ) : null}
    </div>
  )
}
