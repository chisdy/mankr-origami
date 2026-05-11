import { useCallback, useEffect, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import type { Job, JobKind, JobOptions } from '@/types/job'
import { jobIsRunning } from '@/types/job'

const EVENT_QUEUE = 'queue-updated'

function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

/** IPC/反序列化异常时避免非数组 payload 导致 `.map` 崩溃白屏 */
function coerceJobsPayload(data: unknown): Job[] {
  if (data == null) return []
  if (typeof data === 'string') {
    try {
      return coerceJobsPayload(JSON.parse(data) as unknown)
    } catch {
      return []
    }
  }
  if (!Array.isArray(data)) return []
  return data as Job[]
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
        const snap = await invoke<unknown>('snapshot_queue')
        setJobs(coerceJobsPayload(snap))
        unlisten = await listen<unknown>(EVENT_QUEUE, (e) => {
          setJobs(coerceJobsPayload(e.payload))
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
    async (paths: string[], kind: JobKind, options: JobOptions) => {
      if (!isTauri()) return []
      return await invoke<string[]>('enqueue_paths', {
        payload: {
          paths,
          kind,
          options,
        },
      })
    },
    [],
  )

  const enqueueDemoFixture = useCallback(
    async (kind: JobKind, options: JobOptions) => {
      if (!isTauri()) return []
      return await invoke<string[]>('enqueue_demo_fixture', {
        payload: { kind, options },
      })
    },
    [],
  )

  const cancelJob = useCallback(async (id: string) => {
    if (!isTauri()) return
    await invoke('cancel_job', { id })
  }, [])

  const retryJob = useCallback(async (id: string, options?: JobOptions) => {
    if (!isTauri()) return
    await invoke('retry_job', {
      payload: {
        id,
        ...(options != null ? { options } : {}),
      },
    })
  }, [])

  const clearCompleted = useCallback(async () => {
    if (!isTauri()) return
    await invoke('clear_completed')
  }, [])

  const startJob = useCallback(async (id: string) => {
    if (!isTauri()) return
    await invoke('start_job', { id })
  }, [])

  const hasActiveJobs = jobs.some(jobIsRunning)

  return {
    jobs,
    bridgeReady,
    hasActiveJobs,
    isTauri: isTauri(),
    enqueuePaths,
    enqueueDemoFixture,
    cancelJob,
    retryJob,
    clearCompleted,
    startJob,
  }
}
