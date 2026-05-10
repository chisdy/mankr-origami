import { useCallback, useEffect, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { open } from '@tauri-apps/plugin-dialog'
import type { OutputSettings } from '@/types/settings'

const EVENT_SETTINGS = 'settings-updated'

function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

function normalize(s: OutputSettings): OutputSettings {
  return {
    mode: s.mode,
    fixedDirectory: s.fixedDirectory ?? null,
  }
}

const defaultSettings: OutputSettings = {
  mode: 'alongsideSource',
  fixedDirectory: null,
}

export function useOutputSettings() {
  const [settings, setSettings] = useState<OutputSettings>(defaultSettings)
  const [ready, setReady] = useState(false)

  useEffect(() => {
    if (!isTauri()) {
      setReady(true)
      return
    }

    let unlisten: UnlistenFn | undefined

    const run = async () => {
      try {
        const snap = await invoke<OutputSettings>('get_output_settings')
        setSettings(normalize(snap))
        unlisten = await listen<OutputSettings>(EVENT_SETTINGS, (e) => {
          setSettings(normalize(e.payload))
        })
      } finally {
        setReady(true)
      }
    }

    void run()

    return () => {
      void unlisten?.()
    }
  }, [])

  const setAlongsideSource = useCallback(async () => {
    if (!isTauri()) return
    await invoke('set_output_settings', {
      payload: { mode: 'alongsideSource', fixedDirectory: null },
    })
  }, [])

  /** 先切到固定目录模式但未选路径时，后端 path 为空，按规范等同「与源同目录」 */
  const setFixedDirectoryModePending = useCallback(async () => {
    if (!isTauri()) return
    await invoke('set_output_settings', {
      payload: { mode: 'fixedDirectory', fixedDirectory: null },
    })
  }, [])

  const pickFixedDirectory = useCallback(async () => {
    if (!isTauri()) return
    const selected = await open({
      directory: true,
      multiple: false,
      title: '选择输出目录',
    })
    const path = typeof selected === 'string' ? selected : null
    if (!path) return
    await invoke('set_output_settings', {
      payload: { mode: 'fixedDirectory', fixedDirectory: path },
    })
  }, [])

  return {
    settings,
    ready,
    isTauri: isTauri(),
    setAlongsideSource,
    setFixedDirectoryModePending,
    pickFixedDirectory,
  }
}
