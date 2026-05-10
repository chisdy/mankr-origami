import { useCallback, useEffect, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import type { Job, JobKind } from '@/types/job'
import { jobIsRunning } from '@/types/job'

const EVENT_QUEUE = 'queue-updated'

function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

export function useJobQueue() {
  const [jobs, setJobs] = useState<Job[]>([])
  const [bridgeReady, setBridgeReady] = useState(false)

  useEffect(() => {
    if (!isTauri()) {
      setBridgeReady(true)
      return
    }

    let unlisten: UnlistenFn | undefined

    const run = async () => {
      try {
        const snap = await invoke<Job[]>('snapshot_queue')
        setJobs(snap)
        unlisten = await listen<Job[]>(EVENT_QUEUE, (e) => {
          setJobs(e.payload)
        })
      } finally {
        setBridgeReady(true)
      }
    }

    void run()

    return () => {
      void unlisten?.()
    }
  }, [])

  const enqueuePaths = useCallback(
    async (paths: string[], kind: JobKind, stripMetadata = false) => {
      if (!isTauri()) return
      await invoke<string[]>('enqueue_paths', {
        payload: {
          paths,
          kind,
          options: { stripMetadata },
        },
      })
    },
    [],
  )

  const cancelJob = useCallback(async (id: string) => {
    if (!isTauri()) return
    await invoke('cancel_job', { id })
  }, [])

  const retryJob = useCallback(async (id: string) => {
    if (!isTauri()) return
    await invoke('retry_job', { id })
  }, [])

  const clearCompleted = useCallback(async () => {
    if (!isTauri()) return
    await invoke('clear_completed')
  }, [])

  /** 仅开发：将排队任务标为 running，用于验证三栏布局 */
  const devStartJob = useCallback(async (id: string) => {
    if (!isTauri()) return
    await invoke('dev_start_job', { id })
  }, [])

  const hasActiveJobs = jobs.some(jobIsRunning)

  return {
    jobs,
    bridgeReady,
    hasActiveJobs,
    isTauri: isTauri(),
    enqueuePaths,
    cancelJob,
    retryJob,
    clearCompleted,
    devStartJob,
  }
}
