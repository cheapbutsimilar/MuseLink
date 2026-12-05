# Changelog

[简体中文](CHANGELOG.md) · [English](CHANGELOG.en.md) · [Back to README](README.en.md)

This changelog tracks feature updates, security hardening, and bug fixes for PickleLink (a fork of [Aenvo/MuseLink](https://github.com/Aenvo/MuseLink); entries up to v0.3.1 are upstream MuseLink history), kept in sync with repository pushes and releases.

## [v0.3.5] - 2026-12-05

### Fixes
- **A public entry is no longer reported as failed because of router loopback**: Setup step 2/4, "Set up public access", used to require the app to reach its own Funnel address through the public URL from this PC. A home router's hairpin NAT makes that fail every time, so the app showed "public address check failed" and blocked step 3/4 (copying the connection instructions) even though outside access worked. Now step 2/4 passes as soon as the local file service is healthy (`127.0.0.1`) and `tailscale funnel status` shows the 443 forward pointing at this machine's port with Funnel allowed; the header badge stays "Connected" instead of showing a red failure.
- **The self-check is now an optional hint**: You can still run it from step 2/4, but a failure only shows "router loopback limit; outside access is unaffected" and never blocks the flow. The real check moved to step 4/4, "Confirm the first trial": it completes automatically, and is remembered on this PC, when an external client reaches the entry through the tunnel (an authenticated request carrying `Tailscale-Funnel-Request` / `X-Forwarded-*` / `CF-Connecting-IP`; the app's own self-check is excluded).
- **Overview adds "Public access confirmed"**: It shows how many authenticated requests arrived through the tunnel, and the public health row now reports the self-check as a hint (passed / loopback-limited / not run).

## [v0.3.4] - 2026-12-02

### Fixes
- **Tailscale Funnel stuck at setup step 2/4 now tells you which setting is missing**: The app used to guess from keywords in the CLI output, so a policy file without `nodeAttrs`, disabled HTTPS certificates, and a node that wasn't approved all showed the same "open the authorization page → retry" prompt. The node approval page can't fix the first two, so users looped between opening the page and retrying. The app now reads `Self.CapMap` from `tailscale status --json` (short `funnel` / `https` keys and full URL keys, plus the older `Capabilities` array), `CurrentTailnet.MagicDNSEnabled`, and `AllowFunnel` from `funnel status --json`, and distinguishes not signed in / node offline / policy file missing nodeAttrs / HTTPS certificates off / MagicDNS off / port 443 not allowed / node approval needed. The keyword guess remains only as a fallback when no diagnosis is available.
- **Certificate issuance on the first connection is no longer treated as an authorization failure**: When `tailscale funnel --bg` reports that it is waiting for a certificate, the wait limit grows from 20 to 60 seconds; if it still hasn't finished, the status reads "Waiting for Tailscale to issue the HTTPS certificate" and later status polls confirm the endpoint.

### Improvements
- **Step 2/4 "Set up public access" is now a readiness checklist**: Each item shows ✓/✗, a one-line cause, and its own fix — **Open the policy JSON editor** (`https://login.tailscale.com/admin/acls`) with a one-click copyable `nodeAttrs` snippet when the policy file is missing it, **Open DNS settings** for HTTPS certificates and MagicDNS, and the `/f/funnel?node=…` node approval page only when node approval is actually what's missing. The checklist also notes that a policy change may need a manual `tailscale down` / `tailscale up` (the app never runs these), that the first connection can take tens of seconds while the certificate is issued, and that Funnel DNS can take up to 10 minutes.
- **New "Check again"** (`probe_funnel` command): re-runs the diagnosis read-only and refreshes the checklist without starting, stopping, or changing any endpoint. "Skip setup and use the test connection" is still there.
- Link validation and `open_tool_setup` now include the Access controls page (`/admin/acls`, `tailscale_acls`); diagnosis writes only the `CapMap` key names (no values) to the debug log for troubleshooting.
- New copy is available in English / 日本語 / 한국어, and all four READMEs gained a "Funnel stops at 2/4" troubleshooting checklist.

## [v0.3.3] - 2026-11-30

### Fixes
- **Connection errors no longer appear in the backend's Chinese source text**: Messages the backend builds with `format!` (for example `切换失败：未检测到 cloudflared，请先安装；原连接恢复失败，请检查运行日志`) matched no UI key and were shown verbatim. `diagnostic()` now recognizes those templates and translates nested errors recursively, and 186 backend messages gained English, Japanese, and Korean entries. `scripts/check-messages.mjs` runs during `pnpm build` and fails when a backend message has no catalog entry.
- **Clear guidance and one-click install when cloudflared is missing**: Switching the connection method now checks the required CLI first. When it is missing, the app no longer saves the new provider and reports a rollback error; the setup guide shows "cloudflared is not installed" with a winget one-click install (new `install_tool` command), the official download page, and "Check again".
- **Fixed "Open the Tailscale authorization page" landing on Not found**: The Tailscale admin console has no `/admin/settings/funnel` page, so the fallback 404'd whenever the CLI's node-level authorization link could not be read. The fallback is now the real Settings → Features page (Funnel toggle); links must pass validation (https, `tailscale.com` host, `/f/funnel` with a 4–64 character alphanumeric `node`), ANSI color codes are stripped from CLI output, and a node-level link obtained from a failed start is kept for later status polls instead of being replaced by the fallback.

### Docs
- **README connection-flow demo GIF** (Korean / English / 日本語 / 简体中文): Tailscale Funnel authorization prompt → switching to the sign-up-free test connection → the resulting public address.

## [v0.3.2] - 2026-11-30

### PickleLink fork
- **Rebranded for Pickle**: The app, window title, tray, installer names, and all UI copy now read PickleLink / Pickle. Internal names (crate and package `muse-connector`, executable name, the `~/.muse-bridge` data folder, `MUSE_CONNECTOR_*` variables) are unchanged for compatibility with upstream MuseLink; the app identifier is now separate (see the next entry).
- **Repository name and app identifier changed**: The repository is now `cheapbutsimilar/PickleLink`; README, issue templates, the security advisory link, update checks, and changelog links all point at the new address. The app identifier changed from `io.github.aenvo.muselink` to `io.github.cheapbutsimilar.picklelink`, so the Windows app registration and install entry no longer overlap with upstream MuseLink. The data folder is still shared with upstream, so the two apps share settings and tokens on the same PC and cannot run at the same time. After the identifier change, local UI state (such as setup guide progress) resets once and macOS asks for Files & Folders / Full Disk Access again; exported logs now default to `picklelink-logs-*` file names.
- **Official Pickle app icon**: The window, taskbar, tray, installers, and READMEs now use the official Pickle app icon (green blob with black eyes) in place of the old ghost mascot; the icon also appears in the app header.
- **Modern dark UI**: The interface moved to a CSS-variable-based dark palette with Pickle green as the accent (primary buttons, the active tab, the connected state). The header now combines the icon, name, connection status badge, language switcher, and a settings shortcut; cards, inputs, buttons, the activity chart, the log list, approval dialogs, and toasts share consistent radii, spacing, and states. Features, page structure, and copy are unchanged.
- **Korean UI**: Added a full Korean (`ko`) translation for the interface, tray menu, window title, and native dialogs. Korean is now the default language when none has been saved; English, Simplified Chinese, and Japanese remain available under **Settings → General**. The in-app changelog falls back to English for Korean.
- **Pickle connection instructions**: **Copy connection instructions** on the Connection page now copies a snippet written for the Pickle chat: device name, tunnel HTTPS URL, a `<PICKLELINK_TOKEN>` placeholder with token-handling rules (the token itself is never included), an endpoint summary, and ready-to-run `curl` / Python examples. The rename instructions were rewritten the same way.
- **New `GET /agent/v1/health` endpoint**: Authenticated with the dedicated token like every other `/agent/v1` route; returns `ok`, `service`, `version`, and whether search, read, and write are granted, without exposing aliases or paths.
- **Update source and links**: Update checks, release links, and the synced changelog now point at this fork's repository instead of upstream, so a PickleLink build is never replaced by an upstream MuseLink release.
- **Own updater signing key**: the Minisign public key in `muse-connector/src-tauri/tauri.conf.json` is now a key pair generated for this fork (public key ID `75F0A6572BEAD7C8`) instead of upstream's, with the private key stored as the repository secret `TAURI_SIGNING_PRIVATE_KEY`. Releases from `v0.3.1` on are signed with it, so in-app update verification works.
- **Docs**: `README.md` is now the Korean main document, with `README.en.md`, `README.zh-CN.md`, and `README.ja.md` updated for PickleLink and crediting the original MIT-licensed project.
- **Cloudflare Quick Tunnel (test connection)**: a third connection method, `cloudflare_quick`, that needs no sign-up and no domain (`cloudflared tunnel --url`). Tailscale Funnel stays the default. When it starts, the `https://*.trycloudflare.com` address is parsed from cloudflared's output into the tunnel status, and the `cloudflared` child process is cleaned up on pause, stop, and exit; development mode still uses the simulated provider. The settings page and setup guide warn that the address changes whenever the app or PC restarts and Pickle needs the new one.
- **Funnel authorization no longer blocks the guide**: the official enable link from `tailscale funnel` output is parsed (falling back to the Tailscale admin console's Funnel settings page) and the setup guide shows a three-step "open page → enable Funnel → retry" path with a one-click "skip setup and use the test connection" switch next to it.
- **UI**: all four interface languages (Korean, English, Simplified Chinese, Japanese) cover the new option, with unit tests for quick-tunnel and Funnel link parsing plus tunnel state observation.

### Security & Stability
- **Expanded default read protection**: `.npmrc` and `.pypirc` are promoted from write-only protection to full protection (read / search / write). Added default protection for `.docker`, `.kube`, `.azure`, gcloud credential directories, and per-platform browser credential stores (Windows: Chrome / Edge `User Data` and Firefox `Profiles`; macOS: Chrome / Edge / Firefox under Application Support alongside existing `~/Library/Keychains` protection; Linux: `google-chrome` / `chromium` / `microsoft-edge` and `.mozilla/firefox`), so tokens and login data cannot be read even under disk-wide or home-folder grants.

## [v0.3.1] - 2026-11-27

### Fixes & Cross-Platform Adaptation
- **Fixed "Copy dedicated token" always failing on macOS / Linux and transiently failing on Windows**:
  - **Native macOS secret pasteboard**: Implemented token copying via AppKit `NSPasteboard` with `org.nspasteboard.ConcealedType`, `org.nspasteboard.TransientType`, and `CurrentHostOnly` to keep credentials out of clipboard managers and Universal Clipboard sync.
  - **Linux clipboard support**: Added stdin-based clipboard writing via `wl-copy`, `xclip`, or `xsel` (never passing tokens on the command line and detaching stdio so background clipboard daemons never hang).
  - **Windows clipboard retry & privacy flags**: Added short backoff retries around `OpenClipboard` to handle brief contention from Clipboard History or third-party monitors right after copying setup instructions, and standardized 4-byte `DWORD(0)` markers for `ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory`, and `CanUploadClipboardData`.
  - **Actionable failure diagnostics**: Surfaced localized failure reasons (ZH/EN/JA) in both the setup guide and connection card while keeping the **Locate token file** fallback.
- **Fixed macOS / Linux "Manage local drives (full access)" returning HTTP 403 for Desktop and all requests**:
  - **Unix local root discovery & validation**: Implemented `fixed_local_roots()` on macOS and Linux to expose the system root (`root` -> `/`), updated disk alias validation and the disk picker UI (`System root (/)`), and failed closed when no local roots exist—fixing empty `/agent/v1/roots` and HTTP 403 responses from `/agent/v1/locations/desktop` and file operations.
  - **macOS / Linux sensitive-path protection & safe search exclusions**: Added read/search/write protection for macOS `~/Library/Keychains`, default write protection for macOS/Linux system directories, login/autostart paths (`~/Library/LaunchAgents`, `~/.config/autostart`), login shell profiles (`.zprofile`, `.zshenv`, `.bash_profile`), and `.app` bundles; excluded macOS `/System`, `/Library`, `/Applications`, `/usr`, `/bin`, `/sbin`, `/private`, `~/Library` (preventing delayed iCloud Drive / app-container TCC prompt storms), the Photos library, `/dev`, and non-local `/Volumes/*` mounts (and Linux `/proc`, `/sys`, `/dev`, `/run`) from background filename scanning without blocking explicit direct reads.
  - **macOS privacy permission (TCC) UX & API error clarity**: Primed Desktop, Documents, and Downloads upfront before recursive indexing so permission prompts appear immediately rather than straggling; added a one-click **Open Full Disk Access settings** button in full-access mode on macOS; made Desktop/search wording platform-neutral in trilingual connector instructions; and mapped OS `PermissionDenied` errors to actionable HTTP 403 responses.

## [v0.3.0] - 2026-11-27

### Added
- **In-app auto-updater & synced changelog dialog**:
  - **Check & restart-to-update (Windows installer & Linux AppImage)**: Adds silent startup update checks and a manual **Check for updates** button on the **About** page backed by static GitHub Releases `latest.json` manifests and a compile-time pinned Minisign public key (avoiding anonymous REST API rate limits). New versions surface in a dismissible bottom-right card; downloads display a live green progress bar while keeping active connections uninterrupted; installing cleanly stops services (including managed `Everything.exe` on Windows) and restarts into the new build automatically. Portable Windows builds, Linux `.deb`, and macOS/source builds check the same static `latest.json` via SemVer so they still receive update alerts, release notes, and direct download links.
  - **In-app synced changelog & release notes modals**: Updates **About** actions to ghost-style **Changelog**, **GitHub**, and **Check for updates**. Both **Changelog** and **Release notes** open in-app modals that follow the UI language (Japanese falls back to the English changelog), hide `[Unreleased]` and header chrome, render instantly from the bundled copy, silently sync from GitHub (with `latest.json` notes fallback), and include a header link icon to GitHub.
  - **Cross-platform automated release workflow**: Adds `.github/workflows/release.yml` and `generate-updater-manifest.ps1` to run tests and build signed Windows (portable ZIP + NSIS), signed Linux (Ubuntu 22.04 AppImage + `.deb`), and macOS Universal (`.dmg` + `.app.zip`) packages in parallel on `v*` tags, assembling the updater `latest.json` and full `SHA256SUMS.txt` onto a draft GitHub Release.
- **Linux support**: MuseLink now builds and runs on Linux, covering the file API (list / read / write / mkdir) and Tailscale / Cloudflare tunnel setup. Sandboxed command execution remains Windows-only.
- **macOS support**: MuseLink now builds and runs on macOS (Apple Silicon & Intel), covering the file API (list / read / write / mkdir) and Tailscale / Cloudflare tunnel setup (discovers the Tailscale app bundle and Homebrew installs), with prebuilt Universal `.dmg` and `.app.zip` packages. Sandboxed command execution remains Windows-only; macOS packages are ad-hoc signed and not notarized (allow under **System Settings → Privacy & Security** on first launch).
- **Japanese localization**: Added a Japanese (`ja`) locale covering the full UI (including updater and changelog modals), system tray, and Muse setup instructions, selectable under **Settings → General**, along with a Japanese README and preview screenshots.

## [v0.2.2] - 2026-11-27

### Improvements & Added
- **Higher `/agent/v1/read` limit, chunked reading, and raw binary download (fixes #4)**:
  - **Raised whole-file JSON read limit to 10 MiB**: Increased from 2 MiB to 10 MiB (matching the write limit) so existing connectors can read high-resolution photos without prompt updates; oversized requests return HTTP `413` with structured `size`, `max_bytes`, `chunked_supported`, `recommended_limit`, `raw_supported`, and `recommended_raw_limit` fields. Legacy `/api/read` keeps the 2 MiB v0.3 limit.
  - **Added `offset` / `limit` chunked reads (no hard total file size limit)**: Seeks and reads directly from the verified OS file handle; JSON chunks default to 2 MiB (max 4 MiB) and return `offset`, `bytes_read`, `total_size`, `next_offset`, `has_more`, and `etag`. Supports `if_match` query param or `If-Match` header (accepting both quoted and unquoted `ETag` values) and returns HTTP `409` if the file changes mid-read.
  - **Added `raw=1` raw binary streaming**: Streams raw bytes with detected `Content-Type` and no 33% Base64 overhead (~40% faster over tunnels, up to 32 MiB per request, combinable with `offset`/`limit`), exposing `ETag` and `X-File-*` metadata headers.
  - **Updated Muse connection instructions (Prompt)**: Updated bilingual setup instructions to guide Muse to prefer `raw=1` for binary/image files, use 4 MiB raw chunks (or 2 MiB JSON chunks) for large files, pass `if_match`, and retry individual chunks on transient connection drops.

## [v0.2.1] - 2026-11-25

### Improvements & Added
- **Full UI/UX redesign & information architecture refresh**:
  - **Component polish**: Updated active `Switch` track color to `#48C52C` with white thumb; switched `Input`, `Select`, and the Overview endpoint URL box to transparent outline-only styling with brighter hover borders; added an inline search icon input on the Logs page; highlighted destructive actions (Revoke token, Revoke session grants) in semantic red; calibrated card and form spacing across all pages.
  - **Connection page & setup guide overhaul**: Added a dedicated top **Setup guide** card, streamlined **Device** name to an inline row, moved **Muse connection instructions** (copy instructions / copy token) into the Connection page, unified primary/secondary button hierarchy, and placed **Copy instructions** and **Copy dedicated token** side by side inside step 3 of the setup guide.
  - **Focused File Access page**: Moved **Save permissions** to the card header, relocated index and token maintenance into Settings, and kept focus strictly on authorized folders/drives and local command execution.
  - **Streamlined Logs page**: Promoted the time-window filter to the primary single-row filter bar alongside result, scope, and icon search input, with a single **Pause sync / Resume sync** action button.
  - **Settings reorganized into General & Data**: Consolidated local data folder, local file index (status, disk usage, clear/rebuild, open index folder), log data (disk usage, clear logs, filterable export, open folder), and local token (revoke, rotate, open folder) under **Data**.
  - **Improved startup & tray behavior**: Autostart is off by default and launches silently to the tray via `--autostart` when enabled; manual launches always open the main window; replaced the startup-minimized toggle with **Minimize to tray on close** (enabled by default; disabling it lets closing the window exit cleanly).
- **Removed Cloudflare quick tunnel**: Removed the `trycloudflare.com` quick tunnel option from both UI and Rust backend after confirming it is unreliable with Muse; MuseLink now focuses on Tailscale Funnel and Cloudflare named tunnels (with automatic fallback to Tailscale Funnel when loading legacy `cloudflare_quick` configs).
- **Real-time long-polling for command approvals and execution status**: `GET /agent/v1/exec/{job_id}` now supports an optional `?wait_ms=` query parameter (defaults to `0` for full compatibility, capped at `25000` ms, recommended `20000` ms). Waiting runs asynchronously without holding request slots or access locks, waking immediately when you click **Allow** or **Deny**, when approval expires, or when the job finishes—no need to reply in chat after approving on Windows.
- **Updated Muse connection instructions (Prompt)**: Updated both English and Chinese connector instructions so Muse keeps polling `GET /agent/v1/exec/<job_id>?wait_ms=20000` continuously until a terminal state instead of stopping for a manual reply, with clear handling for `expired` / `denied` and bounded polling caps (existing users can re-copy and send the updated instructions to Muse).
- **Prevent stale clicks at approval expiry**: Disables approval dialog buttons once the countdown reaches 0 seconds.
- **Filterable log export & log folder shortcut**: Added **Clear logs**, an **Export logs** dialog, and **Open folder** under **Settings → Data → Log data**. Filter by log scope (All / Files / Command execution / All access / Runtime), result, time range, and keyword, then export chronologically as `JSONL` or `CSV` (with UTF-8 BOM and redundant token redaction) through the native save dialog, or jump straight to the rotated 10 MiB log files on disk.
- **MIT open-source license & notices**: Added repository-root [LICENSE](LICENSE) (MIT License), synced `package.json`, `Cargo.toml`, bilingual READMEs, third-party notices, and bundled `LICENSE` in release packages.

### Fixes
- **Fixed jobs hanging in `running` when a detached grandchild holds stdio pipes**: Terminates and drops the per-job Windows `JobObject` right after the primary command exits and before joining the stdout/stderr reader threads, preventing inherited pipe write handles from blocking EOF indefinitely.

## [v0.2.0] - 2026-11-25

### Added
- **Controlled local command execution (off by default)**: Added a toggle with risk confirmation under **File Access → Muse file tools**. When enabled, Muse can run developer tools (`direct` mode) and controlled `powershell` / `cmd` commands inside authorized project subfolders via `/agent/v1/exec`, `/agent/v1/exec/{job_id}`, and `/agent/v1/exec/{job_id}/cancel` (bare drive roots are rejected).
- **Per-workspace Windows write-restricted sandbox**: Uses `CreateRestrictedToken(WRITE_RESTRICTED)` with a unique SHA-256-derived SID per canonical workspace path so writes are restricted strictly to the targeted project subfolder and an isolated per-job temp directory (sibling and parent folders cannot write into each other). Enforces `JobObject` memory, process-count, and timeout limits and fails closed without falling back to unsandboxed execution.
- **3-tier risk model & auto-elevated approval dialog**:
  - Standard read-only and project build/test commands run automatically and return HTTP 200 directly when fast; pure read-only direct commands skip workspace write ACL updates completely.
  - First-time shell usage, dependency mutations, or `git push` in a project wakes and temporarily elevates a local approval dialog (120-second timeout defaults to deny) with **Allow once** or 4-hour per-project **Allow project this session** (revocable anytime under **File Access → Revoke session grants**).
  - Sensitive paths, parent-directory traversal (`..`), force push, recursive/forced deletion, system admin tools, obfuscated scripts, and `unsandboxed` requests always require a single confirmation.
- **Device naming & rename receipts**: Configure distinct device names under **Connection** for multi-computer setups, with copyable rename instructions and Muse confirmation receipts.
- **Execution log filter & in-app Changelog button**: Added **Command execution** filter to the Logs page and a **Changelog** button next to **Open GitHub** on the **About** page.

### Security & Stability
- **Handle-verified file operations**: Reads and atomic writes verify real object paths and attributes through open Windows handles, supporting Windows short-path aliases while defending against symlink/junction escapes and TOCTOU swaps.
- **Layered sensitive-path protection**: Excludes credential directories (`~/.muse-bridge`, `~/.ssh`, `~/.aws`, `~/.gnupg`) by default and write-protects system directories, Startup folders, shell profiles, `.gitconfig`, and the app directory.
- **Clean child process-tree teardown**: Attaches managed `Everything.exe`, `cloudflared`, and command child processes to Windows `JobObject`s so exiting or disabling execution terminates entire process trees with zero orphans.
- **Log redaction & permission preservation**: Automatically redacts `mfa_` tokens in audit/runtime logs; includes `/agent/v1/*` endpoints in default **Files** logs; preserves existing grants when switching between folder and drive modes; enforces the 10 MiB limit on base64 writes; tightens CSP; bumps `url` to address `RUSTSEC-2026-0592`.
- **Structured disabled error code**: Returns HTTP 403 with `{"error": "exec_disabled", "message": "command execution is disabled"}` when command execution is disabled.

### Engineering & CI
- Added Windows GitHub Actions build and test workflow covering formatting, frontend build, Rust tests, symlink/junction escape coverage, and real Windows kernel sandbox tests.

## [v0.1.0] - 2026-11-24

### Initial Release
- **Guided setup & file permissions**: Authorize specific folders or local fixed drives with background Everything filename indexing and on-demand index rebuild.
- **Dedicated Muse token & file API**: Separate `/agent/v1` endpoints and dedicated `agent-token` (issue, copy, reveal, rotate, revoke) supporting search, list, read, write, and mkdir.
- **Public tunnels & tray controls**: Tailscale Funnel by default plus Cloudflare quick and named tunnels, tray start/stop controls, access stats and logs, and English / Simplified Chinese UI.
- **Windows distribution**: Portable ZIP archive, NSIS installer, and `SHA256SUMS.txt`.
