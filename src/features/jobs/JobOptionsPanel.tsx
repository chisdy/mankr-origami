import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card'
import type { WorkspaceMode } from '@/layout/AppShell'
import type { JobOptions } from '@/types/job'

type JobOptionsPanelProps = {
  mode: WorkspaceMode
  options: JobOptions
  onChange: (next: JobOptions) => void
}

export function JobOptionsPanel({ mode, options, onChange }: JobOptionsPanelProps) {
  if (mode === 'lossless') {
    return (
      <Card className="origami-glass border-border/50 shadow-none ring-0">
        <CardHeader className="border-b border-border/40 pb-4">
          <CardTitle className="font-display text-lg font-semibold tracking-tight">无损压缩选项</CardTitle>
          <CardDescription className="font-sans text-xs leading-relaxed">
            重新编码时像素保持一致；默认仅在重新编码后体积小于源文件时才生成带 _origami
            后缀的输出。剥离元数据可能影响方向等信息。
          </CardDescription>
        </CardHeader>
        <CardContent className="flex flex-col gap-3 font-sans text-sm">
          <label
            htmlFor="lossless-write-even-if-larger"
            className="flex cursor-pointer items-start gap-2.5"
          >
            <input
              id="lossless-write-even-if-larger"
              type="checkbox"
              className="mt-1 size-4 shrink-0 rounded border-input bg-background"
              checked={Boolean(options.losslessWriteEvenIfLarger)}
              onChange={(e) =>
                onChange({ ...options, losslessWriteEvenIfLarger: e.target.checked })
              }
            />
            <span className="flex flex-col gap-0.5">
              <span>无损：即使未缩小也写出</span>
              <span className="text-[11px] leading-snug text-muted-foreground">
                仍会生成 _origami 文件；体积可能大于或等于原图（JPEG 质量 100 时尤甚）。
              </span>
            </span>
          </label>
          <label htmlFor="lossless-strip-meta" className="flex cursor-pointer items-start gap-2.5">
            <input
              id="lossless-strip-meta"
              type="checkbox"
              className="mt-1 size-4 shrink-0 rounded border-input bg-background"
              checked={options.stripMetadata}
              onChange={(e) =>
                onChange({ ...options, stripMetadata: e.target.checked })
              }
            />
            <span>剥离元数据（EXIF 等）</span>
          </label>
        </CardContent>
      </Card>
    )
  }

  const fmt = options.targetFormat ?? 'webp'

  return (
    <Card className="origami-glass border-border/50 shadow-none ring-0">
      <CardHeader className="border-b border-border/40 pb-4">
        <CardTitle className="font-display text-lg font-semibold tracking-tight">格式转换选项</CardTitle>
        <CardDescription className="font-sans text-xs leading-relaxed">
          输出文件名为 <code className="rounded bg-muted/80 px-1 py-0.5 font-mono text-[11px]">{'{原名}_origami.{扩展名}'}</code>
          ，不会覆盖源文件。
        </CardDescription>
      </CardHeader>
      <CardContent className="flex flex-col gap-4 font-sans text-sm">
        <div className="flex flex-col gap-1.5">
          <label htmlFor="convert-target-format" className="text-muted-foreground">
            输出格式
          </label>
          <select
            id="convert-target-format"
            className="h-10 min-h-10 w-full max-w-xs rounded-lg border border-input bg-background/80 px-3 text-sm text-foreground backdrop-blur-sm"
            value={fmt}
            onChange={(e) =>
              onChange({
                ...options,
                targetFormat: e.target.value as JobOptions['targetFormat'],
              })
            }
          >
            <option value="webp">WebP</option>
            <option value="jpeg">JPEG</option>
            <option value="png">PNG（无损）</option>
          </select>
        </div>

        {fmt === 'jpeg' ? (
          <div className="flex flex-col gap-1.5">
            <label className="flex justify-between gap-2 text-muted-foreground" htmlFor="convert-jpeg-quality">
              <span>JPEG 质量</span>
              <span className="tabular-nums text-foreground">
                {options.jpegQuality ?? 85}
              </span>
            </label>
            <input
              id="convert-jpeg-quality"
              type="range"
              min={1}
              max={100}
              value={options.jpegQuality ?? 85}
              onChange={(e) =>
                onChange({
                  ...options,
                  jpegQuality: Number.parseInt(e.target.value, 10),
                })
              }
              className="w-full max-w-xs accent-primary"
            />
          </div>
        ) : null}

        {fmt === 'webp' ? (
          <div className="flex flex-col gap-3">
            <label htmlFor="convert-webp-lossless" className="flex cursor-pointer items-start gap-2.5">
              <input
                id="convert-webp-lossless"
                type="checkbox"
                className="mt-1 size-4 shrink-0 rounded border-input bg-background"
                checked={options.webpLossless ?? false}
                onChange={(e) =>
                  onChange({
                    ...options,
                    webpLossless: e.target.checked,
                  })
                }
              />
              <span>WebP 无损（体积较大）</span>
            </label>
            {!options.webpLossless ? (
              <div className="flex flex-col gap-1.5">
                <label className="flex justify-between gap-2 text-muted-foreground" htmlFor="convert-webp-quality">
                  <span>WebP 质量</span>
                  <span className="tabular-nums text-foreground">
                    {Math.round(options.webpQuality ?? 80)}
                  </span>
                </label>
                <input
                  id="convert-webp-quality"
                  type="range"
                  min={0}
                  max={100}
                  step={1}
                  value={Math.round(options.webpQuality ?? 80)}
                  onChange={(e) =>
                    onChange({
                      ...options,
                      webpQuality: Number.parseFloat(e.target.value),
                    })
                  }
                  className="w-full max-w-xs accent-primary"
                />
              </div>
            ) : null}
          </div>
        ) : null}

        <label htmlFor="convert-strip-meta" className="flex cursor-pointer items-start gap-2.5 border-t border-border/50 pt-3">
          <input
            id="convert-strip-meta"
            type="checkbox"
            className="mt-1 size-4 shrink-0 rounded border-input bg-background"
            checked={options.stripMetadata}
            onChange={(e) =>
              onChange({ ...options, stripMetadata: e.target.checked })
            }
          />
          <span>剥离元数据</span>
        </label>
      </CardContent>
    </Card>
  )
}

export const defaultLosslessOptions = (): JobOptions => ({
  stripMetadata: false,
  losslessWriteEvenIfLarger: false,
})

export const defaultConvertOptions = (): JobOptions => ({
  stripMetadata: false,
  targetFormat: 'webp',
  jpegQuality: 85,
  webpLossless: false,
  webpQuality: 80,
})
