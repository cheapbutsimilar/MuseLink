# PickleLink 协作指南

- 本仓库是 [Aenvo/MuseLink](https://github.com/Aenvo/MuseLink) 的分支，面向韩国 AI 助手应用 Pickle。对外名称为 PickleLink（韩语「피클 PC 커넥터」、中文「Pickle连接器」）；crate / 包名 `muse-connector`、可执行文件名、数据目录（`~/.muse-bridge`）与 `MUSE_CONNECTOR_*` 环境变量沿用上游，不要随意改名；应用标识已与上游分离，为 `io.github.cheapbutsimilar.picklelink`（上游为 `io.github.aenvo.muselink`），仓库为 `cheapbutsimilar/PickleLink`。保留 `LICENSE` 中的原始版权声明与各 README 的分支说明。

- `muse-connector/src/` 是 React 界面，`muse-connector/src-tauri/` 是 Tauri 和 Rust 后端。优先复用现有组件、状态模型和命令。
- 界面文案通过 `muse-connector/src/lib/i18n.tsx`、`muse-connector/src/lib/messages.ts`（英、日）和 `muse-connector/src/lib/messages.ko.ts`（韩）管理，默认界面语言为韩语。更新页面、引导、托盘或反馈文案时同步中、英、日、韩四语（含 Rust 侧 `Language::text` 与 `muse-connector/src/lib/agent-setup.ts` 中的 Pickle 接入说明）。对外使用英文名 PickleLink 和中文名 Pickle连接器。
- 应用图标源文件为 `assets/picklelink-icon.png`（Pickle 官方应用图标，2048×2048，与 `muse-connector/src-tauri/app-icon.png` 相同）。更换图标时在 `muse-connector` 下运行 `pnpm tauri icon` 重新生成 `src-tauri/icons/` 的桌面图标（PNG、`icon.ico`、`icon.icns`、Square / StoreLogo），并把 `icons/icon.png` 保持为 1024×1024；不要提交其生成的 `android/`、`ios/` 目录。图标底色为白色，界面内需放在浅色圆角容器（`.app-logo`）中显示。
- 界面配色与圆角、阴影等通过 `muse-connector/src/index.css` 顶部的 CSS 变量管理（深色背景 `#0F1113`、卡片 `#171A1D`、强调色 Pickle 绿 `#1C6B3A` 与翡翠高亮 `#34D399`）。调整样式时优先改变量或 `components/ui/` 中的基础组件，不要在页面里写死颜色；顶部连接状态徽章约定为已连接=绿、等待=灰、需要处理 / 错误=琥珀。
- 维护文件授权与令牌边界。新版 `/agent/v1` 使用独立令牌，文件访问受已保存的授权范围和当前系统账户权限约束。变更权限、路径解析或令牌处理时，用隔离测试目录和测试凭证验证。
- 文件操作经 `muse-connector/src-tauri/src/core/handle/`（`windows.rs` / `unix.rs`）：打开句柄后核对对象实际路径与属性，读取只通过该句柄完成，写入以已验证目录中的临时文件替换并在重命名前后复核。校验后对象发生变化时返回 409 `path changed; retry`，不要退回只按路径字符串操作。
- 本地开发使用 `pnpm -C muse-connector tauri dev` 的隔离配置。界面变更运行 `pnpm -C muse-connector build`。Rust 变更运行 `cargo test --manifest-path muse-connector/src-tauri/Cargo.toml --locked`。原生窗口、隧道或文件操作的验收需要在对应入口验证。
- 更改支持平台、核心功能、权限/安全边界、用户流程、安装方式或构建命令时，必须通盘核对并同步更新 `README.md`（韩语主文档）、`README.en.md`、`README.zh-CN.md` 和 `README.ja.md`（逐项检查顶部标题与短描述、语言切换栏、平台徽章、界面预览、功能概览表、下载与安装、使用指南、权限与连接边界、源码构建章节）；涉及产品定位或支持平台变化时，一并检查 `muse-connector/src-tauri/Cargo.toml`、`muse-connector/package.json` 的 `description` 以及 GitHub 仓库 About / Topics，避免只改正文却漏改顶部简介、徽章或其他语种。文档使用仓库相对路径，提交前排除本机配置、凭证、日志、内部笔记和构建产物。
- 每次功能更新、问题修复或推送发布时，必须同步更新仓库根目录的 `CHANGELOG.md` 和 `CHANGELOG.en.md`（按版本与日期记录用户可见的新增、优化、修复与安全变更），确保 GitHub 首页的「更新日志」入口与程序内嵌「关于 → 更新日志 / 更新详情」弹窗（启动内置兜底并后台同步 GitHub）内容始终一致。
- 自动更新经 `muse-connector/src-tauri/src/updater.rs` 与 `muse-connector/src-tauri/tauri.conf.json` 编译期固化的 Minisign 公钥及 GitHub Releases 静态 `latest.json` 完成（正式构建禁止运行时环境变量覆盖更新源，客户端不调用受限的 `api.github.com`；更新源指向本分支仓库，内置公钥为本分支自建的 Minisign 公钥（上游公钥已弃用，发布前须确认它与仓库 Secret `TAURI_SIGNING_PRIVATE_KEY` 成对，换钥时同步更新本节与各 README 的维护说明）；更新安装前必须经 `suspend_for_update` 停止连接、命令与托管 `Everything.exe`。推送 `v*` 标签会触发 `.github/workflows/release.yml`（需配置 Secret `TAURI_SIGNING_PRIVATE_KEY`，且 `tauri.conf.json`、`Cargo.toml`、`package.json` 与标签版本一致），并行构建并签名 Windows 与 Linux（Ubuntu 22.04 AppImage / `.deb`）资产以及 macOS Universal（`.dmg` / `.app.zip`）未公证包并创建 Draft Release。

## 验证与覆盖

CI 工作流 `.github/workflows/windows.yml` 使用 runner 预装的 Node 22、pnpm 11.7.0 与 stable MSVC 工具链，不额外安装 Rust。

| 项目 | 命令 | CI | 本机（无管理员） | 专用 Windows 环境 |
| --- | --- | --- | --- | --- |
| 前端构建 | `pnpm -C muse-connector build` | 执行 | 执行 | — |
| 格式门禁 | `cargo fmt --manifest-path muse-connector/src-tauri/Cargo.toml --all -- --check` | 执行 | 执行 | — |
| Rust 测试 | `cargo test --manifest-path muse-connector/src-tauri/Cargo.toml --locked` | 执行 | 执行 | — |
| TCP 契约 `tcp_contract` | 含在上面的 Rust 测试内 | 执行 | 执行 | — |
| `junction_escape` | 含在上面的 Rust 测试内 | 执行 | 执行（`mklink /J` 不需提权） | — |
| `symlink_escape` | 含在上面的 Rust 测试内 | 执行（工作流启用开发者模式并设置 `MUSE_CONNECTOR_REQUIRE_SYMLINK_TESTS=1`） | 开发者模式开启时执行；否则标记未覆盖 | 执行 |
| Everything 文件名 IPC `official_named_ipc_…` | `MUSE_CONNECTOR_EVERYTHING_QA=<官方二进制目录> cargo test --manifest-path muse-connector/src-tauri/Cargo.toml --locked -- --ignored` | 不执行 | 执行（2026-11-24 已通过） | — |
| Everything NTFS 全卷 `official_ntfs_…` | 同上，另需 `MUSE_CONNECTOR_NTFS_QA_DIRS=<每块固定盘一个可写目录>` 且 Everything Service 运行中 | 不执行 | 不执行 | 执行 |
| 真实隧道与 Pickle 端到端 | 人工验收 | 不执行 | 不执行 | 人工 |

- `symlink_escape` 在缺少 `SeCreateSymbolicLinkPrivilege`（错误码 5 或 1314）时只标记未覆盖；开启 Windows 开发者模式后，非管理员账户也能真实执行。CI 通过环境变量把跳过转为失败，避免把「没跑」当成「通过」。
- 两个 Everything 用例都标记为 `#[ignore]`，需要官方 `Everything.exe` 与 `es.exe`（版本与 SHA256 见 `muse-connector/scripts/package-portable.ps1`）。NTFS 用例还会启动命名实例对每块固定盘做全卷索引，在开发者工作机上 I/O 开销过大，因此只在专用环境执行。
