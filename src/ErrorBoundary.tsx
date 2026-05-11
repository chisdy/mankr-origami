import { Component, type ErrorInfo, type ReactNode } from 'react'
import { HugeiconsIcon } from '@hugeicons/react'
import { AlertCircleIcon } from '@hugeicons/core-free-icons'

type Props = { children: ReactNode }

type State = { error: Error | null }

/**
 * 捕获渲染期异常，避免整页白屏且无提示（便于定位 IPC/数据形状问题）。
 */
export class ErrorBoundary extends Component<Props, State> {
  state: State = { error: null }

  static getDerivedStateFromError(error: Error): State {
    return { error }
  }

  componentDidCatch(error: Error, info: ErrorInfo): void {
    console.error('[ErrorBoundary]', error, info.componentStack)
  }

  render(): ReactNode {
    if (this.state.error) {
      return (
        <div className="origami-canvas flex min-h-screen flex-col gap-4 p-8 text-foreground">
          <div className="origami-glass mx-auto max-w-lg rounded-2xl p-6">
            <h1 className="flex items-center gap-2 font-display text-xl font-bold tracking-wide">
              <HugeiconsIcon
                icon={AlertCircleIcon}
                size={22}
                aria-hidden={true}
                className="text-destructive"
              />
              界面渲染出错
            </h1>
            <pre className="mt-4 max-h-[45vh] overflow-auto rounded-lg border border-border/60 bg-muted/30 p-3 font-mono text-xs whitespace-pre-wrap text-foreground">
              {this.state.error.message}
            </pre>
            <p className="mt-4 font-sans text-sm leading-relaxed text-muted-foreground">
              请尝试刷新窗口。若在选择图片后出现，请把控制台中 [ErrorBoundary] 的完整错误发给开发者。
            </p>
          </div>
        </div>
      )
    }
    return this.props.children
  }
}
