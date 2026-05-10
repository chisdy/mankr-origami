# mankr-origami Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 在 macOS 上交付可运行的 Tauri 2 桌面应用骨架，并完成 MVP 级的本地图片队列处理闭环（统一队列、两栏/三栏布局、JPEG/PNG/WebP 的无损或有损路径的最小可用实现），与产品规范 `@docs/superpowers/specs/2026-05-10-mankr-origami-design.md` 一致。

**Architecture:** 前端 React 19 + Vite 8 负责布局与任务展示，通过 Tauri Commands 提交任务、通过 Events 订阅队列更新；Rust 侧持有**唯一队列状态**与并发调度，图片编解码通过可替换的 **pipeline/codec** 模块完成。持久化设置（输出目录策略、固定目录路径）使用 `tauri-plugin-store` 或 `tauri-plugin-persisted-scope` 之一在实现时择一锁定（优先与 Tauri 2 官方插件兼容者）。

**Tech Stack:** Tauri 2 · Rust 2021 · React 19 · TypeScript · Vite 8 · pnpm · Tailwind CSS v4（`@tailwindcss/vite`）· shadcn/ui（CLI 落库）· `image` crate（JPEG/PNG/WebP，按需开启 features）· 可选 `oxipng` 或纯 `image` 路径做 PNG 无损优化（实现阶段二选一并在 Cargo 注释说明）。

**规范引用:** `docs/superpowers/specs/2026-05-10-mankr-origami-design.md`

---

## 文件结构（计划创建/修改）

| 路径 | 职责 |
|------|------|
| `package.json` / `pnpm-lock.yaml` | pnpm 脚本、`dev`/`build`、`@tauri-apps/cli`、前端依赖 |
| `vite.config.ts` | React 插件、`@tailwindcss/vite`、Tauri 所需的 `server`/`build`/`envPrefix`（对齐官方 Vite 集成文档） |
| `tsconfig.json` / `tsconfig.app.json` | `paths`: `@/*` → `src/*`（供 shadcn） |
| `components.json` | shadcn 配置 |
| `src/main.tsx` | React 入口 |
| `src/App.tsx` | 两栏/三栏壳 + 路由级状态 |
| `src/index.css` | `@import "tailwindcss"`；shadcn 主题与 `tw-animate-css`（若 CLI 生成） |
| `src/components/ui/*` | shadcn 生成组件 |
| `src/lib/utils.ts` | `cn()` |
| `src/features/queue/*` | 队列展示、订阅 Tauri events |
| `src/features/jobs/*` | 拖放区、参数表单（无损 / 转换） |
| `src-tauri/Cargo.toml` | crate 名、`image`、`serde`、`serde_json`、`tokio`（若异步调度）、`thiserror` |
| `src-tauri/tauri.conf.json` | `beforeDevCommand`/`beforeBuildCommand` 使用 **pnpm**；`devUrl`/`frontendDist` |
| `src-tauri/capabilities/default.json` | `core:default`、文件读写的 `scope`、对话框插件权限 |
| `src-tauri/src/lib.rs` | `run()`、模块注册、命令与事件导出 |
| `src-tauri/src/queue.rs` | 队列、并发信号量、任务状态机 |
| `src-tauri/src/pipeline/mod.rs` | 管线入口：按 `JobKind` 分发 |
| `src-tauri/src/pipeline/codec.rs` | `image` 读写封装、错误映射 |
| `src-tauri/src/commands.rs` | `#[tauri::command]`：`enqueue_paths`、`cancel_job`、`retry_job`、`clear_completed`、`open_output_folder`（按需） |
| `docs/superpowers/specs/2026-05-10-mankr-origami-design.md` | 已存在：产品真相源 |

---

### Task 1: 环境与工具链自检

**Files:** —

- [ ] **Step 1:** 确认本机已安装 **Rust stable**、`pnpm`、**Xcode Command Line Tools**（macOS）。

Run:

```bash
rustc --version && pnpm --version && xcode-select -p
```

Expected: 输出版本号与有效 Xcode 路径；若缺失先安装，不继续脚手架。

- [ ] **Step 2:** 在仓库根目录确认 Git 状态干净或可提交。

Run:

```bash
cd /Users/chisdy/Development/Desktop/mankr-origami && git status
```

- [ ] **Step 3:** Commit（若仅有文档变更则跳过）。

```bash
git add -A && git status
```

---

### Task 2: 在已有仓库中 scaffold Vite（React + TypeScript）

**说明:** 仓库根目录已存在 `docs/` 与 `.git`，`pnpm create vite@latest .` 可能拒绝非空目录；若失败则先在子目录生成再移入根目录（保留 `docs/`）。

**Files:**
- Create: `index.html`, `vite.config.ts`, `tsconfig.json`, `tsconfig.app.json`, `tsconfig.node.json`, `src/main.tsx`, `src/App.tsx`, `src/App.css`（或删除改用 Tailwind）, `src/vite-env.d.ts`, `public/`

- [ ] **Step 1:** 尝试在根目录创建 Vite 项目。

Run:

```bash
cd /Users/chisdy/Development/Desktop/mankr-origami
pnpm create vite@latest . --template react-ts
```

Expected: 生成 `package.json` 与 `src/` 等。  
若报错「directory not empty」：

```bash
pnpm create vite@latest mankr-vite-tmp --template react-ts
# 将 mankr-vite-tmp 内除 node_modules 外的文件移入仓库根目录后删除 mankr-vite-tmp
```

- [ ] **Step 2:** 安装依赖。

Run:

```bash
pnpm install
```

Expected: 生成 `pnpm-lock.yaml`。

- [ ] **Step 3:** 验证 dev server。

Run:

```bash
pnpm dev
```

Expected: 终端显示本地 URL，浏览器可打开（Ctrl+C 结束）。

- [ ] **Step 4:** Commit。

```bash
git add package.json pnpm-lock.yaml vite.config.ts tsconfig.json tsconfig.app.json tsconfig.node.json index.html src public
git commit -m "chore: scaffold Vite React TypeScript with pnpm"
```

---

### Task 3: 升级到 React 19

**Files:**
- Modify: `package.json`

- [ ] **Step 1:** 安装 React 19。

Run:

```bash
pnpm add react@^19 react-dom@^19
pnpm add -D @types/react@^19 @types/react-dom@^19
```

- [ ] **Step 2:** 运行构建确认无类型破坏。

Run:

```bash
pnpm run build
```

Expected: `dist/` 生成成功。

- [ ] **Step 3:** Commit。

```bash
git add package.json pnpm-lock.yaml
git commit -m "chore: bump React to 19"
```

---

### Task 4: 集成 Tauri 2（`pnpm tauri init`）

**Files:**
- Create: `src-tauri/**`（`Cargo.toml`, `tauri.conf.json`, `src/main.rs`, `src/lib.rs`, `capabilities/`, `icons/` 等，以 CLI 生成为准）
- Modify: `package.json`（scripts、`@tauri-apps/cli`、`@tauri-apps/api`）

- [ ] **Step 1:** 安装 CLI 并初始化。

Run:

```bash
pnpm add -D @tauri-apps/cli@latest
pnpm add @tauri-apps/api@latest
pnpm tauri init
```

在向导中：**app name** 建议 `mankr-origami`；**identifier** 建议 `com.mankr.origami`（可改）；前端 **dev** 与 **build** 命令与 Vite 默认对齐（`pnpm dev` / `pnpm build`）；**dist** 为 `../dist`。

- [ ] **Step 2:** 将 `src-tauri/tauri.conf.json` 的 `build.beforeDevCommand` / `beforeBuildCommand` 设为 **`pnpm dev`** / **`pnpm build`**（若向导写成 npm，需手改）。

- [ ] **Step 3:** 按官方文档合并 **Vite ↔ Tauri** 的 `vite.config.ts`（`clearScreen: false`、`server.port` 5173、`strictPort: true`、`watch.ignored` 含 `src-tauri`、`envPrefix`、`build.target` 等）。参考：Tauri v2 *Frontend configuration · Vite*。

- [ ] **Step 4:** 验证桌面端 dev。

Run:

```bash
pnpm tauri dev
```

Expected: 弹出窗口，显示 Vite 默认页面。

- [ ] **Step 5:** Commit。

```bash
git add src-tauri package.json pnpm-lock.yaml vite.config.ts
git commit -m "feat(tauri): init Tauri 2 with Vite frontend"
```

---

### Task 5: Tailwind CSS v4（Vite 插件）

**Files:**
- Modify: `vite.config.ts`（`import tailwindcss from '@tailwindcss/vite'` 并加入 `plugins`）
- Modify: `src/index.css`（`@import "tailwindcss";`）
- Modify: `src/main.tsx`（确保 `import './index.css'`）
- Delete: 无用的 `App.css`（若存在且未引用）

- [ ] **Step 1:** 安装依赖。

Run:

```bash
pnpm add -D tailwindcss @tailwindcss/vite
```

- [ ] **Step 2:** 按 [shadcn Vite 安装](https://ui.shadcn.com/docs/installation/vite) 配置 `vite.config.ts` 与 `src/index.css`。

- [ ] **Step 3:** 在 `App.tsx` 临时添加 `className="text-red-500"` 验证 Tailwind。

Run:

```bash
pnpm dev
```

Expected: 样式生效。

- [ ] **Step 4:** Commit。

```bash
git add package.json pnpm-lock.yaml vite.config.ts src/index.css src/main.tsx src/App.tsx
git commit -m "chore: add Tailwind CSS v4 with Vite plugin"
```

---

### Task 6: shadcn/ui 初始化（pnpm dlx）

**Files:**
- Create: `components.json`, `src/lib/utils.ts`, `src/components.json`（若 CLI 放置根目录则仅根 `components.json`）
- Modify: `tsconfig.json` / `components.json` 中的别名

- [ ] **Step 1:** 初始化（使用 pnpm，不用 npx）。

Run:

```bash
pnpm dlx shadcn@latest init
```

按提示选择：**React**、**TypeScript**、样式与基础色与规范一致；确保与 **Tailwind v4** 兼容（CLI 若询问 v4，选是）。

- [ ] **Step 2:** 添加 MVP 所需组件（可按需增减，但至少覆盖布局与队列）。

Run:

```bash
pnpm dlx shadcn@latest add button card scroll-area progress tabs separator badge alert-dialog sonner
```

- [ ] **Step 3:** `pnpm run build` 通过。

- [ ] **Step 4:** Commit。

```bash
git add components.json src/components/ui src/lib package.json pnpm-lock.yaml
git commit -m "chore(ui): init shadcn/ui and add core components"
```

（`git add` 以实际生成路径为准。）

---

### Task 7: 前端应用壳（两栏 / 三栏 + 左侧菜单）

**Files:**
- Create: `src/layout/AppShell.tsx`（或同级）
- Modify: `src/App.tsx`

- [ ] **Step 1:** 实现状态：  
  - `activeMode: 'lossless' | 'convert'`  
  - `hasActiveJobs: boolean`（存在 `running` 即 true）  
  当 `hasActiveJobs` 为真时，主区域为三栏（左 nav | 中工作区 | 右队列）；否则两栏（左 nav | 右合并工作区，队列隐藏）。

- [ ] **Step 2:** 使用 shadcn **Tabs** 或侧边 **Button** 组实现左侧「无损压缩 / 格式转换」切换。

- [ ] **Step 3:** 中间区：拖放占位 + 参数占位（具体接 Tauri 在 Task 10+）。

- [ ] **Step 4:** 手动验收：切换菜单、模拟 `hasActiveJobs` true/false 布局正确。

- [ ] **Step 5:** Commit。

```bash
git add src/App.tsx src/layout
git commit -m "feat(ui): app shell with two and three column layouts"
```

---

### Task 8: Rust — 任务模型与队列（单测优先）

**参考技能:** @superpowers:test-driven-development（Rust 侧建议先写队列与状态转换测试）。

**Files:**
- Create: `src-tauri/src/queue.rs`
- Create: `src-tauri/src/models.rs`（`Job`, `JobId`, `JobStatus`, `JobKind`）
- Modify: `src-tauri/src/lib.rs`（`mod models; mod queue;`）

- [ ] **Step 1:** 在 `models.rs` 定义序列化友好的任务结构（路径、`kind`、输出策略占位、`pipeline` 参数占位）。

- [ ] **Step 2:** 为 `Queue` 编写单元测试：入队、开始、完成、失败、取消、`clear_completed`。

Run:

```bash
cd src-tauri && cargo test queue:: -- --nocapture
```

Expected: 全通过。

- [ ] **Step 3:** Commit。

```bash
git add src-tauri/src
git commit -m "feat(core): job models and in-memory queue with tests"
```

---

### Task 9: Tauri Commands + Events（前端可订阅）

**Files:**
- Create: `src-tauri/src/commands.rs`
- Modify: `src-tauri/src/lib.rs`（注册 `invoke_handler`、管理 `AppState`）
- Modify: `src-tauri/capabilities/default.json`（允许 `core:event` 等）

- [ ] **Step 1:** 定义 `AppState`：`Arc<Mutex<Queue>>` 或 `tokio::sync::Mutex`（二选一，全项目统一）。

- [ ] **Step 2:** 实现命令：  
  - `enqueue_paths(paths: Vec<String>, kind: JobKindPayload, options: JobOptionsPayload) -> Vec<JobId>`  
  - `cancel_job(id: String) -> Result<(), String>`  
  - `retry_job(id: String) -> Result<(), String>`  
  - `clear_completed() -> Result<(), String>`  
  - `snapshot_queue() -> Vec<JobView>`（供前端首屏 hydration）

- [ ] **Step 3:** 在队列状态变化时 `app.emit("queue://updated", &view)`（事件名可调整，前后端一致即可）。

- [ ] **Step 4:** 前端 `listen` 事件 + `invoke snapshot_queue` 接到 Task 10。

- [ ] **Step 5:** Commit。

```bash
git add src-tauri/src src-tauri/capabilities
git commit -m "feat(tauri): queue commands and queue update events"
```

---

### Task 10: 文件访问与对话框插件

**Files:**
- Modify: `src-tauri/Cargo.toml`（`tauri-plugin-dialog` 等）
- Modify: `src-tauri/src/lib.rs`（`.plugin()` 注册）
- Modify: `src-tauri/capabilities/default.json`（`dialog:allow-open` 等，以 Tauri 2 插件文档为准）

- [ ] **Step 1:** 添加 `tauri-plugin-dialog`（文件夹选择）。

- [ ] **Step 2:** 前端使用 `@tauri-apps/plugin-dialog` 的 `open` 选择目录；把路径通过 `invoke` 传给 Rust 存 **AppSettings**（见 Task 11）。

- [ ] **Step 3:** 配置 **FS scope**：允许用户选中的目录读写（`scope` 动态允许或用户目录白名单，按官方安全文档最小权限）。

- [ ] **Step 4:** Commit。

```bash
git add src-tauri src package.json pnpm-lock.yaml
git commit -m "feat: dialog plugin and filesystem scope for user folders"
```

---

### Task 11: 输出策略持久化（与规范 §4 对齐）

**Files:**
- Create: `src-tauri/src/settings.rs`
- Modify: `src-tauri/src/commands.rs`（`get_settings` / `set_settings`）

- [ ] **Step 1:** 定义 `OutputPolicy`：`AlongsideSource` | `FixedDir { path: Option<PathBuf> }`。固定目录未设置时 **解析为与源同目录**（与规范一致）。

- [ ] **Step 2:** 使用 `tauri-plugin-store`（或等价）将设置写入应用数据目录。

- [ ] **Step 3:** 单元测试：序列化/默认值。

- [ ] **Step 4:** Commit。

```bash
git add src-tauri/src
git commit -m "feat: persist output directory policy"
```

---

### Task 12: 图片管线 MVP（JPEG / PNG / WebP）

**Files:**
- Create: `src-tauri/src/pipeline/mod.rs`, `src-tauri/src/pipeline/codec.rs`, `src-tauri/src/pipeline/lossless.rs`, `src-tauri/src/pipeline/lossy.rs`
- Modify: `src-tauri/Cargo.toml`（`image` features）

- [ ] **Step 1:** 在 `codec.rs` 用 `image::open` 读入，按 `JobKind`：  
  - **无损**：PNG/WebP 无损重新编码；JPEG 仅做「尽力」优化（若体积不降则跳过写出并在 `Job` 上标记 `skipped` 或复制，行为写死在注释并在 UI 提示）。  
  - **有损/转换**：JPEG/WebP 质量参数可配置；PNG 输出仍无损。

- [ ] **Step 2:** 为 **小 fixture**（仓库 `src-tauri/testdata/*.png`）写集成测试：往返字节或尺寸一致（无损路径）。

Run:

```bash
cd src-tauri && cargo test pipeline:: -- --nocapture
```

- [ ] **Step 3:** 将管线挂入队列 `running` 阶段，上报进度（可读文件大小比例近似即可）。

- [ ] **Step 4:** Commit。

```bash
git add src-tauri
git commit -m "feat(pipeline): JPEG/PNG/WebP encode paths for MVP"
```

---

### Task 13: 前端 — 拖放与调用 `enqueue`

**Files:**
- Create: `src/features/jobs/DropZone.tsx`
- Modify: `src/App.tsx` 或 `features` 容器

- [ ] **Step 1:** 使用 **Web drag-and-drop** 拿到文件路径：在 Tauri WebView 中通过 `dataTransfer.files` 与 `@tauri-apps/api/webview`（若需）或 **Tauri 文件 drop 插件**（若原生拖放路径不可用则查 Tauri 2 文件拖放文档）。**若 Web API 无法取绝对路径**，改用「选择文件」按钮 + `dialog` 作为 MVP 回退，并在计划中记录技术债。

- [ ] **Step 2:** `invoke('enqueue_paths', { paths, kind, options })`。

- [ ] **Step 3:** 订阅 `queue://updated`，驱动右侧队列列表（shadcn `ScrollArea` + `Badge` 状态）。

- [ ] **Step 4:** Commit。

```bash
git add src
git commit -m "feat(ui): enqueue files and display live queue"
```

---

### Task 14: 验收与手工清单

- [ ] **Step 1:** Release 构建。

Run:

```bash
pnpm tauri build
```

Expected: `src-tauri/target/release/bundle/` 下生成 `.app`（具体以 CLI 输出为准）。

- [ ] **Step 2:** 手工过规范 §6.1：大文件、无权限目录、取消任务（若已实现）、固定目录/同目录输出。

- [ ] **Step 3:** Commit（若有修复）。

```bash
git add -A && git commit -m "fix: address manual QA issues" || true
```

---

## Plan Review

- 计划审查：优先由人工审阅本文件与规范的一致性；若使用 `plan-document-reviewer` 子代理，向其提供 **本计划路径** 与 **规范路径** 两段独立上下文（不要粘贴整段会话历史）。

---

## Execution Handoff

**计划已保存至 `docs/superpowers/plans/2026-05-10-mankr-origami.md`。可选执行方式：**

1. **Subagent-Driven（推荐）** — 每个 Task 派生子代理执行，任务间审查，迭代快。需配合 **superpowers:subagent-driven-development**。
2. **Inline Execution** — 本会话内按 Task 顺序实现，配合 **superpowers:executing-plans** 与检查点。

**你希望采用哪一种？**（回复 `1` 或 `2`；若未指定，默认建议 `1`。）
