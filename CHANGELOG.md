# 更新日志

[简体中文](CHANGELOG.md) · [English](CHANGELOG.en.md) · [返回 README](README.zh-CN.md)

本文件记录 PickleLink / Pickle连接器（基于 [Aenvo/MuseLink](https://github.com/Aenvo/MuseLink) 的分支，v0.3.1 及更早条目为上游 MuseLink 的历史记录）的功能更新、安全加固与问题修复，随版本发布与推送同步维护。

## [v0.3.5] - 2026-12-05

### 问题修复
- **公网入口不再因共享器回环限制被误判为失败**：首次配置 2/4「准备公网连接」以前要求应用从本机经公网地址回连自己的 Funnel 地址成功，家用路由器的 hairpin NAT（回环）限制会让这一步 100% 失败，于是外部访问完全正常时也显示「公网地址确认失败」，并卡住 3/4 的接入说明复制。现在只要本地文件服务健康（`127.0.0.1`）且 `tailscale funnel status` 显示 443 转发已指向本机端口并允许 Funnel，2/4 就立即通过，顶部徽章保持「已连接」，不再出现红色失败提示。
- **本机自查降级为可选提示**：自测仍可从 2/4 手动触发，但失败只在界面提示「共享器回环限制，不影响外部访问」，不拦流程；真正的确认移到 4/4「确认首次试用」——有外部客户端经隧道接入（带 `Tailscale-Funnel-Request` / `X-Forwarded-*` / `CF-Connecting-IP` 的已鉴权请求，本机自查不计）时自动完成，并写入本机记录。
- **概览页新增「公网接入确认」**：显示经隧道接入的已鉴权请求次数，并把「公网健康检查」改为本机自查参考，区分「已通过 / 回环受限 / 未进行」。

## [v0.3.4] - 2026-12-02

### 问题修复
- **Tailscale Funnel 停在首次配置 2/4 时，能分清具体缺了哪项设置**：此前应用只按 CLI 输出里的关键词判断，策略文件缺少 `nodeAttrs`、HTTPS 证书未启用和节点未授权都显示同一段「打开授权页 → 重试」提示，而节点授权页解决不了前两种问题，用户会在「打开权限页 → 重试」之间反复循环。现在应用读取 `tailscale status --json` 的 `Self.CapMap`（兼容短名 `funnel` / `https` 与完整 URL 键，以及旧版 `Capabilities` 数组）、`CurrentTailnet.MagicDNSEnabled` 与 `funnel status --json` 的 `AllowFunnel`，区分「未登录 / 节点离线 / 策略文件缺少 nodeAttrs / HTTPS 证书未启用 / MagicDNS 未开启 / 443 端口未允许 / 需要节点授权」，拿不到诊断时才退回原来的关键词判断。
- **首次连接签发证书不再被当成授权失败**：`tailscale funnel --bg` 输出证书签发等待提示时，等待上限由 20 秒放宽到 60 秒；仍未完成时显示「正在等待 Tailscale 签发 HTTPS 证书」，由后续状态轮询确认入口。

### 优化
- **2/4「准备公网连接」改为准备情况清单**：每项显示 ✓/✗、一句原因和对应处理入口——策略文件缺失时给出「打开策略 JSON 编辑器」（`https://login.tailscale.com/admin/acls`）和可一键复制的 `nodeAttrs` 片段，HTTPS 证书与 MagicDNS 给出「打开 DNS 设置」，只有确实缺少节点授权时才给出 `/f/funnel?node=…` 节点授权页。清单同时提示「改了策略可能需要手动运行 `tailscale down` / `tailscale up`（应用不会自动执行）」「首次连接签发证书可能需要几十秒」「Funnel 域名 DNS 生效最多 10 分钟」。
- **新增「再次检查」**（`probe_funnel` 命令）：只读地重新诊断并刷新清单，不启动、不停止、不修改任何入口。「现在不设置，直接用测试连接」保留。
- 授权链接校验与 `open_tool_setup` 新增 Access controls 页（`/admin/acls`，`tailscale_acls`）；诊断时只把 `CapMap` 的键名（不含值）写入调试日志，便于排查。
- 新增文案同步补齐 English / 日本語 / 한국어；四种语言的 README 新增「Funnel 停在 2/4」排障清单。

## [v0.3.3] - 2026-11-30

### 问题修复
- **连接错误不再显示中文原文**：后端用 `format!` 拼接的提示（如「切换失败：未检测到 cloudflared，请先安装；原连接恢复失败，请检查运行日志」）此前无法匹配任何界面文案键，会以中文原样出现。现在 `diagnostic()` 能识别拼接模板并递归翻译其中的嵌套错误，同时补齐了后端 186 条英文 / 日文 / 韩文文案；`scripts/check-messages.mjs` 会在 `pnpm build` 阶段检查后端文案与界面目录是否一一对应，缺一条就构建失败。
- **缺少 cloudflared 时给出明确提示和一键安装**：切换连接方式前会先检查所需的命令行工具。未安装时不再保存新配置、也不再出现回滚错误，而是在首次配置指引中显示「cloudflared가 설치되어 있지 않아요」，并提供 winget 一键安装（新增 `install_tool` 命令）、官方下载页和「重新检测」。
- **修复「打开 Tailscale 授权页」打开后显示 Not found**：Tailscale 管理台没有 `/admin/settings/funnel` 页面，取不到节点级授权链接时打开它会落到 404。现在兜底改为确实存在的「设置 → 功能」页（Funnel 开关），授权链接需通过校验（https、`tailscale.com` 域名、`/f/funnel` 的 `node` 为 4–64 位字母数字），并会先清除 CLI 输出里的 ANSI 颜色码；启动失败拿到的节点级链接会保留给后续状态轮询，不再被兜底地址覆盖。

### 文档
- **README 新增连接流程演示 GIF**（韩语 / English / 日本語 / 简体中文）：Tailscale Funnel 授权提示 → 切换到免注册的测试连接 → 确认公网地址。

## [v0.3.2] - 2026-11-30

### PickleLink 分支
- **面向 Pickle 的改名**：应用名称、窗口标题、托盘、安装包名称与全部界面文案改为 PickleLink / Pickle。为保持与上游 MuseLink 兼容，内部名称（crate 与包名 `muse-connector`、可执行文件名、数据目录 `~/.muse-bridge`、`MUSE_CONNECTOR_*` 变量）保持不变；应用标识已单独拆分，见下一条。
- **仓库名与应用标识变更**：仓库更名为 `cheapbutsimilar/PickleLink`，README、Issue 模板、安全公告入口、更新检查与更新日志链接全部指向新地址。应用标识由 `io.github.aenvo.muselink` 改为 `io.github.cheapbutsimilar.picklelink`，Windows 应用注册与安装条目不再与上游 MuseLink 重叠。数据目录仍与上游共用，因此两者装在同一台电脑时会共用设置与令牌，且不能同时运行。标识变更后，界面本地状态（如首次配置指引进度）会重置一次，macOS 需要重新授予「文件与文件夹 / 完全磁盘访问」权限；导出日志的默认文件名改为 `picklelink-logs-*`。
- **采用 Pickle 官方应用图标**：窗口、任务栏、托盘、安装包与 README 统一使用 Pickle 官方应用图标（绿色团子 + 黑眼睛），移除旧的幽灵吉祥物图标；应用顶部标题栏也会显示该图标。
- **全新深色界面**：界面改为基于 CSS 变量的现代深色配色，以 Pickle 绿为强调色（主要按钮、当前标签页、已连接状态）。顶部标题栏整合图标、名称、连接状态徽章、界面语言切换与设置入口；卡片、输入框、按钮、活动趋势图、日志列表、审批弹窗与通知统一了圆角、间距与状态样式。功能、页面结构与文案保持不变。
- **韩语界面**：界面、托盘菜单、窗口标题与原生对话框新增完整韩语（`ko`）翻译。未保存语言时默认使用韩语；仍可在「设置 → 常规」切换 English、简体中文与日本語。韩语界面下内嵌更新日志回退为英文。
- **Pickle 接入说明**：「连接」页的「复制接入说明」现在复制面向 Pickle 聊天的说明：设备名称、隧道 HTTPS 地址、`<PICKLELINK_TOKEN>` 占位符与令牌使用规则（说明中不包含令牌本身）、接口摘要，以及可直接运行的 `curl` / Python 示例。改名说明也按相同方式重写。
- **新增 `GET /agent/v1/health` 接口**：与其他 `/agent/v1` 接口一样使用专用令牌鉴权，返回 `ok`、`service`、`version` 以及搜索、读取、写入是否已授权，不暴露目录别名或路径。
- **更新源与链接**：更新检查、发布页链接与同步更新日志改为指向本分支仓库，避免 PickleLink 被上游 MuseLink 的发布版本覆盖。
- **自用更新签名密钥**：`muse-connector/src-tauri/tauri.conf.json` 的 Minisign 公钥由上游 MuseLink 的公钥换成本分支自建的密钥对（公钥 ID `75F0A6572BEAD7C8`），私钥保存在仓库 Secret `TAURI_SIGNING_PRIVATE_KEY` 中。从 `v0.3.1` 起，本分支的发布包由该密钥签名，应用内更新验签因此可用。
- **文档**：`README.md` 改为韩语主文档，`README.en.md`、`README.zh-CN.md` 与 `README.ja.md` 同步更新为 PickleLink，并注明原 MIT 许可项目的来源。
- **Cloudflare Quick Tunnel（测试连接）**：新增免注册、免域名的第三种连接方式 `cloudflare_quick`（`cloudflared tunnel --url`）。默认仍是 Tailscale Funnel；开启后从 cloudflared 输出解析 `https://*.trycloudflare.com` 地址写入隧道状态，暂停、停止与退出时清理 `cloudflared` 子进程，开发模式保持模拟行为。设置页与首次配置指引提示「应用或电脑重启后地址会变，需要把新地址再告诉 Pickle」。
- **Funnel 授权不再卡住**：读取 `tailscale funnel` 输出中的官方启用链接（取不到时退回 Tailscale 管理台的 Funnel 设置页），在首次配置指引里直接给出「打开授权页 → 启用 Funnel → 回到应用重试」三步按钮，并在旁边提供「现在不设置，直接用测试连接」一键切到 Quick Tunnel。
- **界面**：`ProviderKind` 增加测试连接选项后，韩语 / English / 简体中文 / 日本語 四语文案同步补齐；新增 Quick Tunnel 地址解析、Funnel 链接解析与状态观察的单元测试。

### 安全与稳定性加固
- **扩大默认读取保护范围**：`.npmrc`、`.pypirc` 由仅写保护升级为读 / 搜索 / 写全面保护；新增对 `.docker`、`.kube`、`.azure`、gcloud 凭证目录以及各平台浏览器凭证库的默认保护（Windows：Chrome / Edge 的 `User Data` 与 Firefox 的 `Profiles`；macOS：Application Support 下的 Chrome / Edge / Firefox，配合既有 `~/Library/Keychains` 保护；Linux：`google-chrome` / `chromium` / `microsoft-edge` 与 `.mozilla/firefox`），避免磁盘授权或主目录授权时令牌与登录数据被读取。

## [v0.3.1] - 2026-11-27

### 问题修复与跨平台适配
- **修复 macOS / Linux「复制专用令牌」必定失败以及 Windows 剪贴板短暂占用导致复制失败的问题**：
  - **macOS 原生隐私剪贴板**：通过 AppKit `NSPasteboard` 实现令牌复制，写入 `org.nspasteboard.ConcealedType`、`org.nspasteboard.TransientType` 标记并启用 `CurrentHostOnly` 选项，防止令牌被剪贴板历史工具记录或通过通用剪贴板跨设备同步。
  - **Linux 剪贴板支持**：支持通过 `wl-copy` / `xclip` / `xsel` 标准输入安全写入系统剪贴板（不经命令行参数传递令牌，并隔离后台守护进程输出管道）。
  - **Windows 剪贴板稳定性与隐私加固**：为 `OpenClipboard` 增加短退避重试（缓解刚复制完接入说明后剪贴板被系统剪贴板历史/第三方工具瞬时占用的竞态失败），并补全 4 字节 `DWORD(0)` 的 `CanIncludeInClipboardHistory` 与 `CanUploadClipboardData` 隐私标记。
  - **透出真实错误诊断**：新手指引与接入说明卡片复制令牌失败时展示具体失败原因（同步中/英/日三语），同时保留「定位令牌文件」兜底入口。
- **修复 macOS / Linux「管理本机磁盘（整机授权）」全部返回 403 且无法读取桌面的问题**：
  - **实现 Unix 本地根目录发现与校验**：`fixed_local_roots()` 在 macOS 与 Linux 上返回本机系统根目录 `root`（`/`），更新磁盘别名校验与前端磁盘选择器显示（「系统根目录（/）」），并在后端校验中拒绝空的整机根映射，彻底修复 `/agent/v1/roots` 为空与 `/agent/v1/locations/desktop` 返回 403 的问题。
  - **补齐 macOS / Linux 安全保护与搜索索引边界**：新增 macOS `~/Library/Keychains` 读写搜全保护，以及 macOS/Linux 系统目录、开机自启项（`~/Library/LaunchAgents`、`.config/autostart`）、登录 Shell 脚本（`.zprofile` / `.zshenv` / `.bash_profile`）与 `.app` 应用包的默认写保护；后台搜索索引自动跳过 macOS `/System`（避免重复扫描 `/System/Volumes/Data`）、`/Library`、`/Applications`、`/usr`、`/bin`、`/sbin`、`/private`、`~/Library`（避免触发 iCloud 云盘与第三方 App 容器等延迟隐私弹窗）、照片图库、`/dev`、虚拟目录及非本地挂载卷，以及 Linux `/proc`、`/sys`、`/dev`、`/run`（均不影响直接按路径读取）。
  - **优化 macOS 隐私权限（TCC）体验与接口报错**：预热索引前主动探测桌面/文稿/下载以消除弹窗间的长时间等待；在 macOS 整机授权界面新增「打开完全磁盘访问权限设置」一键直达按钮；更新三语接入说明中的跨平台桌面表述，并在操作系统拒绝目录访问（`PermissionDenied`）时返回带操作引导的 HTTP 403 响应。

## [v0.3.0] - 2026-11-27

### 新增功能
- **应用内自动更新与同步更新日志**：
  - **一键检查与重启更新（Windows 安装版 & Linux AppImage）**：支持启动静默检查与「关于 → 检查更新」手动检查，通过 GitHub Releases 静态 `latest.json` 与编译期固化的 Minisign 公钥验签（不走受限 REST API）；发现新版本时在右下角弹出可关闭的新版本提醒浮窗，下载与验签阶段保持现有连接不断流并展示绿色实时进度条，确认安装后安全停服（含释放 Windows 随包 `Everything.exe` 文件锁）并自动重启完成升级；Windows 免安装便携版、Linux `.deb` 与 macOS/源码构建统一通过静态 `latest.json` 比对版本号，正常提供新版本提醒、更新详情与直达 GitHub Releases 下载。
  - **内嵌更新日志与更新详情弹窗**：「关于」页按钮调整为纯文字「更新日志」、「GitHub」与「检查更新」；点击「更新日志」或右下角浮窗的「更新详情」均在应用内弹窗展示，随界面语言自动切换（日语回退英文日志）、自动过滤未发布草稿与跨语言导航头，采用本地内嵌秒开 + 后台静默同步 GitHub 最新日志（并以 `latest.json` 更新说明兜底），标题栏附外链图标直达 GitHub。
  - **三平台自动发布流水线**：新增 `.github/workflows/release.yml` 与 `generate-updater-manifest.ps1`，推送 `v*` 标签后并行在 Windows、Ubuntu 22.04 与 macOS 上运行测试，自动打包 Windows 便携版、签名 NSIS 安装包、Linux 签名 AppImage / `.deb` 与 macOS Universal `.dmg` / `.app.zip`，统一生成双平台自动更新清单 `latest.json` 与全产物 `SHA256SUMS.txt` 挂载至 Draft Release。
- **Linux 支持**：MuseLink 现已可在 Linux 上构建和运行，覆盖文件 API（列出 / 读取 / 写入 / 新建文件夹）与 Tailscale / Cloudflare 隧道配置。本机命令执行仍仅支持 Windows。
- **macOS 支持**：MuseLink 现已可在 macOS（Apple Silicon & Intel）上运行，覆盖文件 API（列出 / 读取 / 写入 / 新建文件夹）与 Tailscale / Cloudflare 隧道配置（自动发现 Tailscale 应用包与 Homebrew 安装），并提供 Universal `.dmg` 与 `.app.zip` 预构建包。本机命令执行仍仅支持 Windows；macOS 包未做 Apple 签名/公证，首次打开需在「系统设置 → 隐私与安全性」中放行。
- **日语本地化**：新增日语（`ja`）语言选项，界面全部文本（含自动更新与更新日志弹窗）、托盘与接入说明均支持日语显示，可在「设置 → 常规」中切换；并新增日语 README 与界面预览图。

## [v0.2.2] - 2026-11-27

### 优化与新增
- **大幅提升 `/agent/v1/read` 读取上限并支持分片读取与原始二进制直传（解决 #4）**：
  - **整文件 JSON 读取上限提升至 10 MiB**：原 2 MiB 上限提升至 10 MiB（与写入上限对齐），老连接器无需修改配置即可直接读取常见高分辨率图片；超限返回 HTTP `413` 并附带 `size`、`max_bytes`、`chunked_supported`、`recommended_limit`、`raw_supported` 与 `recommended_raw_limit` 引导分片重试；旧版 `/api/read` 仍保持 2 MiB 兼容。
  - **支持 `offset` / `limit` 分片读取（无总文件大小硬上限）**：在同一已校验操作系统句柄上按字节偏移分段读取，JSON 分片默认 2 MiB、单片上限 4 MiB，返回 `offset`、`bytes_read`、`total_size`、`next_offset`、`has_more` 与 `etag`；支持 `if_match` 查询参数或 `If-Match` 请求头（兼容带引号的 `ETag`），若读取中途文件发生变更返回 HTTP `409`。
  - **支持 `raw=1` 原始二进制直传**：直接返回对应 `Content-Type` 的原始字节流（无 Base64 33% 膨胀，实测经公网隧道提速约 40%，单次上限 32 MiB，支持与 `offset`/`limit` 组合分片），通过 `ETag` 与 `X-File-*` 响应头提供完整分片元信息。
  - **更新 Muse 接入说明（Prompt）**：同步更新中英文接入说明，指导 Muse 读取图片/二进制文件时优先使用 `raw=1`、大文件按 4 MiB 分片（或 JSON 2 MiB 分片）读取并按片重试。

## [v0.2.1] - 2026-11-25

### 优化与新增
- **桌面界面全面改版与信息架构重构**：
  - **组件视觉升级**：`Switch` 开启态升级为鲜明绿色（`#48C52C`）+ 白色滑块；`Input`、`Select` 与概览公网地址框统一调整为透明底仅描边风格，悬停时描边平滑提亮；日志搜索框新增内置放大镜图标与「查找记录…」占位提示；危险操作（撤销令牌、收回会话授权）使用红色语义强调；全站卡片与表单间距统一校准。
  - **连接页与首次配置重构**：顶部独立「指引 / 开始指引」卡片，设备名称改为清爽的行内布局，将「Muse 接入说明」（复制说明/复制专用令牌）整合至连接页底部，操作按钮左主右次排布更清晰；首次配置浮窗第 3 步将「复制接入说明」与「复制专用令牌」并排置于正文操作区，底部专注流程推进。
  - **文件权限页聚焦**：将「保存授权」提至卡片标题栏右侧，移除原索引与令牌运维杂项，专注权限范围与本机命令执行开关。
  - **日志页精简**：将时间范围筛选提至一级筛选条，与结果、类型、带图标搜索框单行排布，右上角保留单一「暂停同步 / 继续同步」主按钮。
  - **设置页重构为「常规」与「数据」两大板块**：统一收纳本机数据、本机文件索引（状态·占用、清除/重建、打开索引目录）、日志数据（实时磁盘占用、一键清除日志、筛选导出、打开目录）与本机令牌（撤销、轮换、打开目录）。
  - **优化启动与托盘行为**：开机自启默认关闭，开启自启后登录 Windows 时通过 `--autostart` 静默启动到托盘；平时手动打开程序正常弹出主窗口；「设置 → 常规」改为可配置的「关闭时最小化到托盘」（默认开启，关闭该项后点窗口关闭按钮直接安全退出程序）。
- **移除 Cloudflare 临时隧道（Quick Tunnel）**：该路径在实际接入 Muse 时会被边缘策略拦截且地址不固定，现已从前端与后端彻底移除，统一聚焦 Tailscale Funnel 与 Cloudflare 命名隧道（自有域名）；旧配置中若曾保存 `cloudflare_quick` 会自动平滑回退到 Tailscale Funnel。
- **命令审批与执行状态实时长轮询**：`GET /agent/v1/exec/{job_id}` 新增可选参数 `?wait_ms=`（默认 `0` 保持兼容，上限 `25000` ms，推荐 `20000` ms），异步等待期间不占用请求槽位与权限锁；在本机弹窗点击「允许」或「拒绝」、审批超时或命令结束时毫秒级即时唤醒返回，无需再切回聊天手动通知 Muse。
- **更新 Muse 接入说明（Prompt）**：同步更新中英文接入说明，明确指导 Muse 在收到 `awaiting_approval` 或 `running` 状态时保持工作流不中断，直接使用 `?wait_ms=20000` 持续轮询至终态，并内置 `expired` / `denied` 处理与连续轮询上限兜底（已有连接器用户可重新复制接入说明发送给 Muse 更新指令）。
- **审批弹窗倒计时归零防误点**：审批倒计时归零后自动禁用操作按钮，避免超时瞬间误触发。
- **可筛选日志导出与日志目录直达**：在「设置 → 数据 → 日志数据」提供「清除日志」「导出日志」弹窗与「打开目录」入口；支持按日志范围（全部日志 / 文件操作 / 命令执行 / 全部访问 / 运行日志）、结果、时间范围与关键词筛选导出为 `JSONL` 或 `CSV`（UTF-8 BOM），经系统保存对话框写入并做双重令牌脱敏兜底；「打开目录」直接定位本机日志文件与 10 MiB 轮转历史。
- **开源许可证与合规补齐**：新增仓库根目录 [LICENSE](LICENSE)（MIT License），同步 `package.json`、`Cargo.toml`、中英文 README、第三方组件声明及安装包/便携版随附许可证。

### 问题修复
- **修复后台孙进程继承管道导致任务卡在 `running` 的问题**：命令主进程退出后、等待 `stdout`/`stderr` 读取线程结束前立即通过 Windows `JobObject` 清理残留子进程树，避免被继承的管道写端未关闭导致读取线程永久阻塞。

## [v0.2.0] - 2026-11-25

### 新增功能
- **受控本机命令执行（默认关闭）**：在「文件权限 → Muse 文件工具」新增总开关与风险说明确认窗；开启后支持 Muse 通过 `/agent/v1/exec`、`/agent/v1/exec/{job_id}` 与 `/agent/v1/exec/{job_id}/cancel` 在已授权项目子目录内运行开发工具（`direct` 模式）及受控 `powershell` / `cmd`（禁止直接对盘符根目录执行）。
- **每工作区独立 Windows 写受限沙箱**：基于 `CreateRestrictedToken(WRITE_RESTRICTED)` 与按工作区规范路径 SHA-256 派生的独立 SID，仅允许写入当前项目子目录与单任务隔离临时目录，彻底隔离不同项目与父子目录之间的写权限；配合 Windows `JobObject` 施加内存、进程数与超时限制，失败即拒、绝不静默降级无沙箱。
- **三档风险分流与自动置顶审批弹窗**：
  - 常见只读与项目构建/测试命令自动放行，快速命令短等待内直接返回 HTTP 200；纯只读直调命令跳过工作区写 ACL 毫秒级返回。
  - 首次在项目内使用 Shell、安装/变更依赖或 `git push` 时，自动从托盘唤醒并临时置顶本机审批窗（120 秒未确认自动拒绝），支持「仅允许这一次」或按项目 4 小时会话免打扰（可在「文件权限 → 收回会话授权」一键撤销）。
  - 触碰敏感目录、命令含跨目录路径（`..`）、强制推送、递归/强制删除、系统管理工具、混淆脚本或请求 `unsandboxed` 时，强制单次确认且隐藏会话免打扰。
- **设备命名与改名回执**：支持在「连接」页为多台电脑设置独立设备名称，并自动生成改名说明与 Muse 回执确认流程。
- **日志筛选与关于页更新日志入口**：日志页新增「命令执行」筛选；「关于」页在「前往 GitHub」左侧新增「更新日志」按钮，直达仓库最新更新日志。

### 安全与稳定性加固
- **句柄级文件安全校验**：所有 Windows 文件读取与原子写入均经打开的操作系统句柄复核真实路径与属性，支持 Windows 短路径别名并防范符号链接/联接点逃逸与校验后路径替换（TOCTOU）。
- **默认敏感路径分级保护**：默认屏蔽凭证目录（`~/.muse-bridge`、`~/.ssh`、`~/.aws`、`~/.gnupg`），并对系统目录、启动项、Shell Profile、`.gitconfig` 及程序自身目录启用默认写保护。
- **托管子进程树自动回收**：通过 Windows `JobObject` 托管 `Everything.exe`、`cloudflared` 与命令子进程，退出或关闭开关时自动强杀整棵进程树，杜绝孤儿进程残留。
- **令牌脱敏与权限保留**：审计与运行日志自动脱敏 `mfa_` 专用令牌；「文件」日志默认包含 `/agent/v1/*` 请求；切换文件夹/磁盘授权模式时准确保留已有权限边界；修复 base64 写入 10 MiB 大小限制校验；收紧应用 CSP；升级 `url` 依赖修复 `RUSTSEC-2026-0592`。
- **关闭命令执行时返回明确错误码**：未开启命令执行时统一返回 HTTP 403 与 `{"error": "exec_disabled", "message": "command execution is disabled"}`。

### 工程与测试
- 新增 Windows GitHub Actions 构建与测试工作流（含格式化门禁、前端构建、Rust 测试、符号链接/联接点逃逸与写受限沙箱内核测试）。

## [v0.1.0] - 2026-11-24

### 首个版本发布
- **首次配置引导与文件授权**：支持选择指定文件夹或本机固定磁盘授权，后台建立 Everything 文件名索引并支持按需重建索引。
- **Muse 专用凭证与文件接口**：提供独立于旧版 File Bridge 的 `/agent/v1` 接口与专用 `agent-token`（支持生成、复制、定位、轮换与撤销），支持搜索、列目录、读取、写入与建目录。
- **公网隧道与托盘管理**：默认支持 Tailscale Funnel，可选 Cloudflare 临时隧道与命名隧道；支持系统托盘启停连接、访问统计与日志查看、简体中文 / English 双语界面切换。
- **Windows 分发形态**：提供免安装便携版 ZIP、NSIS 安装程序及 `SHA256SUMS.txt` 校验文件。
