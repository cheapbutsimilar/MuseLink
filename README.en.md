<p align="center">
  <img src="assets/picklelink-icon.png" alt="PickleLink app icon" width="128">
</p>

<h1 align="center">PickleLink — PC Connector for Pickle</h1>

<p align="center">
  Let Pickle search, read, and write authorized local files on Windows, Linux, and macOS, and optionally run project commands on Windows inside a write-restricted sandbox with local approval.
</p>

<p align="center">
  <a href="README.md">한국어</a> · <a href="README.en.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> ·
  <a href="https://github.com/cheapbutsimilar/PickleLink/releases/latest">Download latest</a> ·
  <a href="#quick-start">Quick start</a> · <a href="#build-from-source">Build from source</a> ·
  <a href="CHANGELOG.en.md">Changelog</a>
</p>

> **Fork notice:** PickleLink is a fork of [Aenvo/MuseLink](https://github.com/Aenvo/MuseLink) (MIT License, Copyright (c) 2026 Aenvo), rebranded and adapted for the Korean AI assistant app **Pickle**. The tunnel, search, file, sandbox, and approval core is upstream MuseLink; see [License and acknowledgments](#license-and-acknowledgments).

<p align="center">
  <img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-0078D4">
  <img alt="Linux x64" src="https://img.shields.io/badge/Linux-x64-FCC624?logo=linux&amp;logoColor=black">
  <img alt="macOS Universal" src="https://img.shields.io/badge/macOS-Universal-181717?logo=apple&amp;logoColor=white">
  <img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&amp;logoColor=white">
  <a href="./LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/License-MIT-green"></a>
</p>

![PickleLink overview showing connection status, the public endpoint, and file activity](assets/readme/en/overview.png)

<p align="center">
  <img src="assets/readme/en/demo.gif" alt="Demo switching from the Tailscale Funnel authorization prompt to the test connection and getting a public address" width="1000">
</p>

<p align="center"><sub><b>Connection demo</b> — the three-step Funnel authorization prompt, switching to the sign-up-free test connection, and the resulting public address.</sub></p>

## App preview

The setup guide in the lower-right corner walks you through granting file access, preparing a public connection, connecting Pickle, and testing it for the first time. Return to **File Access** to adjust authorized folders or drives and toggle local command execution, copy connection instructions and the dedicated token under **Connection**, or manage the local file index, logs, and token under **Settings → Data**.

<table>
  <tr>
    <td width="33%" align="center">
      <a href="assets/readme/en/setup-guide.png"><img src="assets/readme/en/setup-guide.png" alt="Connection tab with the first-time setup guide showing the Connect Pickle step and copy controls"></a><br>
      <sub>First-time setup · Connect Pickle</sub>
    </td>
    <td width="33%" align="center">
      <a href="assets/readme/en/file-access.png"><img src="assets/readme/en/file-access.png" alt="File Access tab showing authorized folders and the write-restricted command sandbox toggle"></a><br>
      <sub>File Access · Permissions &amp; command sandbox</sub>
    </td>
    <td width="33%" align="center">
      <a href="assets/readme/en/settings.png"><img src="assets/readme/en/settings.png" alt="Settings tab showing General startup/tray options and Data management"></a><br>
      <sub>Settings · General &amp; Data</sub>
    </td>
  </tr>
</table>

These screenshots come from PickleLink itself running in English, with the official Pickle icon and a dark theme using the Pickle green accent, plus a connection status badge, language switcher, and settings button in the header. Folder paths, the address, and file activity are sample data. The Korean, Japanese, and Chinese UI screenshots are in each language's README.

## Features

| Feature | What it does |
| --- | --- |
| File permissions | Authorize selected folders and their subfolders, or choose from local fixed drives, with built-in protection for credentials and sensitive system paths. |
| Local file tools | Let Pickle search by file name, list folders, read files, and write or create folders when needed. |
| Controlled command execution | Off by default; when enabled, lets Pickle run developer tools and controlled PowerShell/cmd inside authorized project subfolders under a per-workspace Windows write-restricted sandbox and 3-tier local approval dialog. |
| Public connection | Tailscale Funnel (fixed address, recommended) by default, plus a Cloudflare quick tunnel that needs no sign-up or domain for a quick test, and a Cloudflare named tunnel with your own domain. Quick tunnel addresses change every time the app restarts. |
| Dedicated token | Generate and copy Pickle connection instructions and the dedicated token under **Connection**; rotate, revoke, or locate the token under **Settings → Data**, with automatic token redaction in logs. |
| Desktop controls | Filter and search logs by time range, result, scope, and keyword; inspect disk usage, clear or export logs (`JSONL`/`CSV`), and manage the local file index under **Settings → Data**; supports in-app update checks, dismissible update notices, synced in-app changelog/release-notes modals, silent launch at startup, configurable minimize-to-tray on close, clean child-process teardown on exit, and Korean / English / Simplified Chinese / Japanese UI. |

## Download and install

Choose a Windows x64, Linux x64, or macOS Universal (Apple Silicon & Intel) build from [GitHub Releases](https://github.com/cheapbutsimilar/PickleLink/releases/latest) (Windows builds require WebView2).

| Build | Download and launch |
| --- | --- |
| Windows Portable | Download `PickleLink-<version>-windows-x64-portable.zip`, extract the entire archive, and run `muse-connector.exe` (supports update alerts with a direct download link). |
| Windows Installer | Download `PickleLink-<version>-windows-x64-setup.exe` and run the installer (supports Minisign-verified in-app updates with automatic restart under **About → Check for updates**). |
| Linux AppImage | Download `PickleLink-<version>-linux-x64.AppImage`, make it executable, and run it directly (supports Minisign-verified in-app updates with automatic restart). |
| Linux deb | Download `PickleLink-<version>-linux-x64.deb` and install via your package manager (supports update alerts, release notes, and direct download links). |
| macOS Installer (Universal) | Download `PickleLink-<version>-macos-universal.dmg`, open it, and drag `PickleLink.app` into `Applications` (Apple Silicon & Intel; supports update alerts and direct download links). |
| macOS Portable (Universal) | Download `PickleLink-<version>-macos-universal.app.zip` and extract `PickleLink.app` directly. |

Use `SHA256SUMS.txt` from the same release to verify your download. The PickleLink executables and installers are unsigned, so Windows may show an unknown publisher prompt.

> **Important note for macOS first launch:** Because macOS builds are currently ad-hoc signed and not notarized with an Apple Developer ID, Gatekeeper blocks browser-downloaded builds on first launch:
> 1. Try opening `PickleLink.app` once, then go to **System Settings → Privacy & Security**, scroll down to **Security**, and click **Open Anyway**.
> 2. If macOS Sequoia (15+) still reports that the app "is damaged and can't be opened", clear the download quarantine attribute once in Terminal:
>    ```bash
>    xattr -dr com.apple.quarantine /Applications/PickleLink.app
>    ```
> (You can also build locally from source — see [Build from source → Linux](#linux) / [macOS](#macos) below.)

## Quick start

For the default connection method, install [Tailscale](https://tailscale.com/download) and sign in.

1. On **Overview** or **Connection**, select **Start guide**.
2. Choose the folders or drives to authorize. All available local fixed drives are selected by default in drive mode. Open the menu to narrow the selection.
3. Generate a Pickle token. Follow the guide to authorize Funnel and start the connection; the app confirms the public entry from the local file service and the Funnel mapping alone. A router's hairpin NAT can make the optional self-check from this PC to its own public address fail without affecting outside access, and the real outside connection is confirmed automatically when Pickle first connects. If Funnel blocks you, follow the readiness checklist in the guide, which shows a separate fix for each ✗ item (policy file `nodeAttrs`, HTTPS certificates, MagicDNS, node approval; see [Troubleshooting](#troubleshooting)), or finish setup right away with a Cloudflare quick tunnel (no sign-up or domain; the address changes on restart).
4. Save a device name for this computer. Under **Connection**, select **Copy connection instructions** and paste the snippet into the Pickle chat. It contains the device name, the tunnel HTTPS URL, a `<PICKLELINK_TOKEN>` placeholder with token-handling rules, the endpoint summary, and ready-to-run `curl` / Python examples. It never contains the token itself.
5. When Pickle asks for the token, select **Copy Pickle token** and paste it. Pickle should call `GET /agent/v1/health` first.
6. Choose a non-sensitive file within the authorized scope and check the contents Pickle returns.

When connecting several computers, give each one a distinct device name, its own connection instructions, and its own token. Ask Pickle for the device by name, for example, “Find `hello.txt` on Laptop.” To rename a connected device, save the new name under **Connection**, then copy the rename instructions and paste them into Pickle. The pending status clears when Pickle sends its confirmation. You can also check the new name in Pickle and confirm it manually under **Connection**.

File indexing starts in the background after you first save permissions. Manage local data, file index usage/rebuilds, log cleanup/export, and token rotation/revocation under **Settings → Data**. Configure display language, silent startup launch, and minimize-to-tray on close under **Settings → General**.

## Troubleshooting

### Tailscale Funnel stops at setup step 2/4

Step 2/4, "Set up public access", reads `Self.CapMap` and related fields from `tailscale status --json` and shows what is missing as a ✓/✗ checklist. Fix only the ✗ items, top to bottom, then press **Check again**. Check again only reads status; it never changes the connection or your Tailscale settings.

| Item | Cause | Fix |
| --- | --- | --- |
| Signed in to Tailscale | Not signed in, or Tailscale isn't running | Sign in from the system tray and stay connected (**Windows sign-in instructions**). |
| This device is online | This PC isn't connected to the tailnet | Check the network and reconnect from the tray. |
| Policy file allows Funnel (nodeAttrs) | The policy file has no `funnel` node attribute | **Open the policy JSON editor** → in Access controls → JSON editor, paste the snippet below at the top level (for example after `grants`) and save. |
| HTTPS certificates enabled | HTTPS certificates are off for the tailnet | **Open DNS settings** → Network → DNS → HTTPS Certificates → Enable HTTPS |
| MagicDNS enabled | MagicDNS is off | Turn on MagicDNS from **Open DNS settings**. |
| Funnel allows port 443 | The Funnel ports granted to this device don't include 443 | Include 443 in the policy file's Funnel ports (`ports`). |
| This device is approved for Funnel | Everything above is ready, but this device isn't allowed to use Funnel yet | Allow it on **Open the node approval page** (`/f/funnel?node=…`). |

```json
"nodeAttrs": [
	{
		"target": ["autogroup:member"],
		"attr":   ["funnel"],
	},
],
```

- The policy file is HuJSON, so trailing commas are fine. The node approval page cannot fix a missing `nodeAttrs` entry or disabled HTTPS certificates, so open the page that matches each ✗ item.
- Policy changes may not reach this device right away. If needed, run `tailscale down` and then `tailscale up` in a terminal yourself. The connection drops briefly, so PickleLink never runs these for you.
- The first connection has to issue an HTTPS certificate and can take tens of seconds. The app shows this as waiting for the certificate, not as an authorization failure.
- DNS for the Funnel domain can take up to 10 minutes to propagate.
- If the public entry is ready but only the optional self-check from this PC to its own public address fails, it is almost always the router's hairpin NAT (loopback). Outside access still works, so go ahead and connect Pickle; the real check completes automatically when Pickle first connects.
- If you can't set this up right now, **Skip setup and use the test connection** gets you connected with a Cloudflare quick tunnel first.

## API quick reference

Every `/agent/v1` request needs `Authorization: Bearer <PICKLELINK_TOKEN>`. Requests without the dedicated token get HTTP 401.

| Endpoint | What it does |
| --- | --- |
| `GET /agent/v1/health` | Connection check: returns `ok`, `service`, `version`, and whether search / read / write are granted. |
| `GET /agent/v1/roots` | Lists the authorized aliases for each operation. |
| `POST /agent/v1/search` | File-name search (`{"name":"part of a name","limit":30}`), backed by Everything on Windows. |
| `GET /agent/v1/list` · `GET /agent/v1/read` | Lists a folder / reads a file (`root`, `path`; `raw=1` and `offset`/`limit` chunked streaming for large files). |
| `POST /agent/v1/write` · `POST /agent/v1/mkdir` | Atomic file write (up to 10 MiB) / folder creation. |
| `POST /agent/v1/exec` | Windows only and off by default: runs a command in the write-restricted sandbox with local approval. |

```bash
BASE="https://<your-tunnel-host>"
TOKEN="<PICKLELINK_TOKEN>"
curl -sS "$BASE/agent/v1/health" -H "Authorization: Bearer $TOKEN"
curl -sS -X POST "$BASE/agent/v1/search" -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" -d '{"name":"hello","limit":10}'
```

## Access and connection boundaries

- **File & sensitive-path protection**: Pickle's file operations follow the saved access scope and the current OS account's permissions. Credential directories, token-bearing configs, and browser credential stores (such as `~/.muse-bridge`, `~/.ssh`, `~/.aws`, `~/.gnupg`, `~/.docker`, `~/.kube`, `~/.azure`, gcloud, `~/.npmrc`, `~/.pypirc`, macOS `~/Library/Keychains`, and Chrome / Edge / Firefox credential containers) are excluded by default, and system folders, Startup/autostart folders, shell profiles, `.gitconfig`, and the app directory (including macOS `.app` bundles) are write-protected by default. Reads and atomic writes are verified through open OS handles.
- **Per-workspace write-restricted sandbox**: Local command execution is off by default and can be enabled under **File Access** (re-copy the setup instructions to Pickle after enabling). Commands run inside a Windows write-restricted sandbox (`CreateRestrictedToken(WRITE_RESTRICTED)` + `JobObject` memory and process-count hard limits; the execution timeout is enforced by runtime polling, not by a Job Object time limit) with a unique SHA-256-derived SID per workspace. Writes are restricted to the targeted project subfolder and an isolated per-job temp directory (bare drive roots are rejected, and sibling or parent folders cannot write into each other). Note, however, that the restricting token also includes the `Everyone` (S-1-1-0) and `RESTRICTED` (S-1-5-12) SIDs, so any location granting write access to those SIDs (such as world-writable shared folders or custom-ACL directories) remains writable too. The sandbox restricts writes only; reads are not isolated and run with the executing user's permissions. Internal environment variables are stripped, and sandbox initialization fails closed without silently falling back to unsandboxed execution.
- **3-tier risk model & auto-elevated approval dialog**:
  - **Auto-allowed**: Standard read-only and project build/test commands (such as `git status`/`diff`/`log`, `cargo test`/`check`, `pnpm build`, `pytest`) run without interrupting you and return HTTP 200 directly when they finish quickly; pure read-only direct commands skip workspace write ACLs entirely.
  - **Per-project session approval**: First-time `powershell`/`cmd` usage, package installs/updates, or `git push` in a project wakes the PickleLink window to the foreground (120-second timeout defaults to deny) with long-polling via `GET /agent/v1/exec/<job_id>?wait_ms=20000` so Pickle receives approvals and outputs immediately without waiting for a manual chat reply. Choose **Allow once** or **Allow project this session** (valid for 4 hours, strictly scoped per folder, revocable anytime via **Revoke session grants** in **File Access**).
  - **Always single confirmation**: Sensitive paths, parent-directory traversal (`..`), force push, recursive/forced deletion, system admin tools, obfuscated scripts, or `unsandboxed` requests always require a single-use approval with session grants disabled.
- **Kill switch, redaction, and clean teardown**: Disabling command execution, pausing the connection, or rotating/revoking the token immediately cancels running commands and pending approvals and terminates child process trees. Audit and runtime logs automatically redact `mfa_` tokens and can be filtered by **Files** or **Command execution**. Exiting PickleLink cleanly tears down managed `Everything.exe`, `cloudflared`, and command child processes via Windows JobObjects.
- **Permission changes & legacy compatibility**: When you first authorize files, Pickle can search, read, and write within that scope. Switching to selected folders preserves only the operations covered by your previous grant; switching from folders to drives requires confirming all operations on the selected drives. Legacy read-only File Bridge settings still apply to the legacy API.
- **Tokens & tunnels**: The connection instructions never include the token; copy the dedicated token separately and give it to Pickle only when it asks. Pause the connection or revoke the token to stop access, and give Pickle the new token after rotating it. Cloudflare named tunnels require an available domain in your account; update the URL in Pickle whenever switching providers changes the public endpoint.
- **File size limits & large-file reads**: `/agent/v1/read` supports whole-file JSON reads up to **10 MiB**, plus `offset`/`limit` chunked reading with **no hard total-file-size limit** (2 MiB default / 4 MiB max per JSON chunk, with `if_match` / `ETag` consistency checks) and `raw=1` raw binary streaming (no Base64 overhead, up to 32 MiB per request; 4 MiB chunks are recommended above 4 MiB for tunnel reliability). Single-file writes are limited to **10 MiB**, and legacy `/api/read` remains at **2 MiB** for v0.3 compatibility.

## Build from source

### Windows

You'll need Windows, WebView2, Node.js 22.12 or later, pnpm, the Rust MSVC toolchain, and Visual Studio C++ Build Tools. Run these commands from the repository root to start development.

```powershell
pnpm -C muse-connector install --frozen-lockfile
pnpm -C muse-connector tauri dev
```

Development mode uses separate local settings and a simulated connection. The following commands build the frontend, run the tests, and make an NSIS installer.

```powershell
pnpm -C muse-connector build
cargo test --manifest-path muse-connector/src-tauri/Cargo.toml --locked
pnpm -C muse-connector tauri build --bundles nsis
```

The installer is written to `muse-connector/src-tauri/target/release/bundle/nsis/`. Without `TAURI_SIGNING_PRIVATE_KEY`, append `--config '{\"bundle\":{\"createUpdaterArtifacts\":false}}'` for an unsigned local installer; or run `pnpm -C muse-connector tauri build --no-bundle` to produce just `muse-connector/src-tauri/target/release/muse-connector.exe`.

### Linux

You'll need a Rust toolchain, Node.js 22.12 or later, pnpm, and these system packages: `build-essential`, `pkg-config`, `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`, `libsoup-3.0-dev`, `libxdo-dev`, and `libssl-dev`. On Debian/Ubuntu:

```bash
sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev libgtk-3-dev \
  libayatana-appindicator3-dev librsvg2-dev libsoup-3.0-dev libxdo-dev libssl-dev
```

From the repository root:

```bash
pnpm -C muse-connector install --frozen-lockfile
pnpm -C muse-connector build
cargo test --manifest-path muse-connector/src-tauri/Cargo.toml --locked
pnpm -C muse-connector tauri build --no-bundle
```

The release binary is written to `muse-connector/src-tauri/target/release/muse-connector`. For local UI development, use `pnpm -C muse-connector tauri dev` (same isolated config as on Windows).

**Setup:** install Tailscale for Linux and run `sudo tailscale set --operator=$USER` once; otherwise the app cannot configure Funnel (serve config is denied).

**Limitation:** sandboxed command execution (`exec`) is Windows-only; on Linux it stays disabled and fails closed.

### macOS

You'll need a Rust toolchain, Node.js 22.12 or later, pnpm, and the Xcode Command Line Tools (`xcode-select --install`). From the repository root:

```bash
pnpm -C muse-connector install --frozen-lockfile
pnpm -C muse-connector build
cargo test --manifest-path muse-connector/src-tauri/Cargo.toml --locked
pnpm -C muse-connector tauri build --bundles app --config '{"bundle":{"createUpdaterArtifacts":false}}'
```

The app bundle is written to `muse-connector/src-tauri/target/release/bundle/macos/`. Run `pnpm -C muse-connector tauri build --no-bundle` to produce just the binary at `muse-connector/src-tauri/target/release/muse-connector`. For local UI development, use `pnpm -C muse-connector tauri dev` (same isolated config as on Windows).

**Setup:** install the Tailscale app from the website or the Mac App Store and sign in; the app discovers the CLI inside the app bundle (`/Applications/Tailscale.app/Contents/MacOS/Tailscale`) automatically, and Homebrew installs of `tailscale` / `cloudflared` (`/opt/homebrew/bin`) are discovered too. When using **Manage local drives (full access)** to access protected folders such as Desktop, Documents, or Downloads, allow the macOS system prompt or grant `PickleLink` access (or **Full Disk Access**) under **System Settings → Privacy & Security**.

**Limitation:** sandboxed command execution (`exec`) is Windows-only; on macOS it stays disabled and fails closed. macOS builds are currently unsigned and not notarized, intended for local build-from-source use; a browser-downloaded bundle may be blocked by Gatekeeper.

### Fork maintenance notes

- **Auto-update:** the update endpoint points at this fork's GitHub Releases (`latest.json`), and the Minisign public key in `muse-connector/src-tauri/tauri.conf.json` is this fork's own key (public key ID `75F0A6572BEAD7C8`; upstream MuseLink's public key is no longer used). The private key is stored as the repository secret `TAURI_SIGNING_PRIVATE_KEY`. To rotate it, generate a new key pair with `pnpm -C muse-connector tauri signer generate`, put the public key in `tauri.conf.json`, replace the secret, and publish a new version; losing the private key means later in-app update signatures cannot be produced.
- **Internal names:** the crate/package name (`muse-connector`), data folder (`~/.muse-bridge`), and `MUSE_CONNECTOR_*` environment variables are unchanged for upstream compatibility and test stability. Only the app identifier is separate (`io.github.cheapbutsimilar.picklelink`), so the Windows app registration and install entry no longer overlap with upstream MuseLink. The data folder is still shared, so installing PickleLink next to upstream MuseLink on the same PC makes them share settings and tokens, and they cannot run at the same time.

## Feedback

Bug reports, compatibility feedback, and feature suggestions for PickleLink are welcome through this repository's GitHub Issues. Please don't report PickleLink-specific issues to the upstream MuseLink project.

## License and acknowledgments

PickleLink is open-sourced under the [MIT License](./LICENSE). It is a fork of [Aenvo/MuseLink](https://github.com/Aenvo/MuseLink) and keeps the original copyright notice (Copyright (c) 2026 Aenvo) in `LICENSE`; all credit for the core connector goes to the upstream authors. PickleLink is a community fork and is not affiliated with or endorsed by the upstream project. The legacy file API is based on the [muse-file-bridge](https://github.com/TTNAN/muse-file-bridge) v0.3 protocol. See [THIRD_PARTY_NOTICES.md](./THIRD_PARTY_NOTICES.md) for third-party licenses and bundled binary notices.
