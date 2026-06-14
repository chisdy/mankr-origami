/** 是否运行在 Tauri 桌面运行时内（vs. 纯浏览器/vite dev 预览）。
 *
 * Tauri 在 window 上注入 `__TAURI_INTERNALS__`；浏览器环境则没有，
 * 据此在调用 `invoke`/事件前做守卫，避免预览态报错。 */
export function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}
