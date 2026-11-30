//! 隧道适配器。开发 profile 不调用真实工具；只撤销本应用拥有的入口。
use crate::profile::{ProviderKind, ProviderSettings, RuntimeProfile};
use serde::{Deserialize, Serialize};
use serde_json::Value;
#[cfg(test)]
use serde_json::json;
use std::path::PathBuf;
use std::time::Duration;
use tokio::process::{Child, Command};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub enum Health {
    Up,
    Degraded,
    Down,
    Paused,
    Unknown,
    Starting,
    Stopping,
    Conflict,
}
#[derive(Debug, Clone, Serialize)]
pub struct TunnelStatus {
    pub health: Health,
    pub api_up: bool,
    pub funnel_up: bool,
    pub url: Option<String>,
    pub enabled: bool,
    pub last_check: String,
    pub note: String,
    pub api_port: u16,
    pub public_verified: Option<bool>,
    pub agent_public_verified: Option<bool>,
    /// 当前故障可以通过打开这个页面解决时给出的链接（例如 Tailscale Funnel 启用页）。
    pub action_url: Option<String>,
    /// Tailscale Funnel 尚未授权，界面据此给出“打开授权页 / 改用测试连接”的引导。
    pub funnel_authorization_required: bool,
}
impl Default for TunnelStatus {
    fn default() -> Self {
        Self {
            health: Health::Unknown,
            api_up: false,
            funnel_up: false,
            url: None,
            enabled: false,
            last_check: String::new(),
            note: "尚未探测".into(),
            api_port: 0,
            public_verified: None,
            agent_public_verified: None,
            action_url: None,
            funnel_authorization_required: false,
        }
    }
}
#[derive(Debug, Clone, Serialize, Default)]
pub struct TunnelObservation {
    pub configured: bool,
    pub online: bool,
    pub url: Option<String>,
    pub note: String,
    pub action_url: Option<String>,
    pub funnel_authorization_required: bool,
}

impl TunnelObservation {
    pub(crate) fn simulated(owned: bool) -> Self {
        Self {
            configured: owned,
            online: owned,
            url: None,
            note: "开发模拟连接，不创建公网入口".into(),
            ..Default::default()
        }
    }

    /// 需要用户在 Tailscale 管理台完成授权时的观察结果：本地 API 正常，入口未建立。
    pub(crate) fn funnel_authorization(action_url: Option<String>) -> Self {
        Self {
            configured: false,
            online: false,
            url: None,
            note: "Funnel 未启用：需要在 Tailscale 管理台启用 Funnel".into(),
            action_url,
            funnel_authorization_required: true,
        }
    }
}

/// Tailscale 管理台的「功能」页，可在这里为整个 tailnet 打开 Funnel；
/// 拿不到 CLI 输出的节点级授权链接时作为兜底。管理台并不存在
/// `/admin/settings/funnel` 页面，用它兜底会落到 404。
pub const FUNNEL_ADMIN_URL: &str = "https://login.tailscale.com/admin/settings/features";
/// 管理台的 DNS 页：Funnel 需要先为 tailnet 启用 HTTPS 证书。
pub const HTTPS_ADMIN_URL: &str = "https://login.tailscale.com/admin/dns";
/// 管理台的机器页：需要逐台编辑节点或调整 ACL 时的入口。
pub const MACHINES_ADMIN_URL: &str = "https://login.tailscale.com/admin/machines";

fn host_of(url: &str) -> &str {
    url.trim_start_matches("https://")
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
}

/// 去掉终端颜色与光标控制序列：CLI 在 Windows 上输出链接时可能夹带 ANSI 转义，
/// 直接拼进 URL 会让浏览器打开一个带控制字符的 404 地址。
pub(crate) fn strip_ansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            out.push(c);
            continue;
        }
        match chars.peek() {
            // CSI：ESC [ 参数 终止字节(0x40..=0x7e)
            Some('[') => {
                chars.next();
                for next in chars.by_ref() {
                    if ('\u{40}'..='\u{7e}').contains(&next) {
                        break;
                    }
                }
            }
            // OSC：ESC ] ... BEL 或 ESC \\
            Some(']') => {
                chars.next();
                while let Some(next) = chars.next() {
                    if next == '\u{7}' {
                        break;
                    }
                    if next == '\u{1b}' {
                        if chars.peek() == Some(&'\\') {
                            chars.next();
                        }
                        break;
                    }
                }
            }
            _ => {
                // 单字符转义：只丢掉 ESC 本身。
            }
        }
    }
    out
}

/// 从任意 CLI 输出里取出 `https://` 链接，去掉尾部标点与框线。
fn urls_in(text: &str) -> Vec<String> {
    let cleaned = strip_ansi(text);
    let mut found = vec![];
    for token in cleaned.split(|c: char| {
        c.is_whitespace()
            || matches!(
                c,
                '"' | '\'' | '|' | '<' | '>' | '(' | ')' | '`' | '[' | ']'
            )
    }) {
        let Some(start) = token.find("https://") else {
            continue;
        };
        let mut url = token[start..].to_owned();
        while url.ends_with(['.', ',', ';', ':', '!', '?', '}', '\u{3002}', '\u{3001}']) {
            url.pop();
        }
        if url.len() > "https://".len() && host_of(&url).contains('.') {
            found.push(url);
        }
    }
    found
}

/// Cloudflare Quick Tunnel 分配的临时地址（`https://<slug>.trycloudflare.com`）。
pub(crate) fn find_quick_tunnel_url(text: &str) -> Option<String> {
    for url in urls_in(text) {
        let host = host_of(&url);
        let Some(slug) = host.strip_suffix(".trycloudflare.com") else {
            continue;
        };
        let valid = !slug.is_empty()
            && slug.len() <= 63
            && slug.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
        // 只要根路径：带路径的同域链接不是隧道入口。
        if !valid || url.trim_end_matches('/') != format!("https://{host}") {
            continue;
        }
        return Some(format!("https://{host}"));
    }
    None
}

/// 校验 Tailscale 管理端链接，返回可以安全打开的规范地址。
///
/// 只接受两种形式：CLI 打印的节点级授权短链
/// `https://login.tailscale.com/f/funnel?node=<节点ID>`（`node` 必须是字母数字，
/// 空值或夹带控制字符会让管理台回 404），以及确实存在的管理台页面。
pub(crate) fn normalize_funnel_url(raw: &str) -> Option<String> {
    let url = reqwest::Url::parse(raw.trim()).ok()?;
    if url.scheme() != "https" || !url.username().is_empty() || url.password().is_some() {
        return None;
    }
    let host = url.host_str()?;
    if host != "tailscale.com" && !host.ends_with(".tailscale.com") {
        return None;
    }
    if url.path() == "/f/funnel" {
        let mut nodes = url
            .query_pairs()
            .filter(|(key, _)| key == "node")
            .map(|(_, value)| value.into_owned());
        let node = nodes.next()?;
        let valid =
            (4..=64).contains(&node.len()) && node.chars().all(|c| c.is_ascii_alphanumeric());
        if !valid || nodes.next().is_some() {
            return None;
        }
        return Some(format!("https://login.tailscale.com/f/funnel?node={node}"));
    }
    match url.path() {
        "/admin/settings/features" => Some(FUNNEL_ADMIN_URL.to_owned()),
        "/admin/dns" => Some(HTTPS_ADMIN_URL.to_owned()),
        "/admin/machines" => Some(MACHINES_ADMIN_URL.to_owned()),
        _ => None,
    }
}

/// Tailscale 在 Funnel 未授权时打印的官方启用链接。
///
/// 优先取节点级短链；只有确实存在的管理台页面才作为备选，
/// 其他 tailscale.com 页面（帮助文档等）不当作授权页。
pub(crate) fn funnel_enable_url(text: &str) -> Option<String> {
    let text = strip_ansi(text);
    let urls = urls_in(&text);
    urls.iter()
        .filter_map(|url| normalize_funnel_url(url))
        .find(|url| url.contains("/f/funnel"))
        .or_else(|| {
            urls.iter()
                .filter_map(|url| normalize_funnel_url(url))
                .next()
        })
}

/// Tailscale 在等待用户在管理台开通 Funnel 时会停在提示上，可以据此提前结束等待。
fn funnel_prompt_seen(text: &str) -> bool {
    let lower = text.to_lowercase();
    lower.contains("funnel is not enabled")
        || lower.contains("to enable funnel")
        || lower.contains("funnel not available")
        || lower.contains("funnel is disabled")
}

/// 判断 CLI 输出是否表示“Funnel（或 HTTPS 证书）尚未开通”，需要用户去管理台授权。
pub(crate) fn needs_funnel_authorization(text: &str) -> bool {
    let lower = text.to_lowercase();
    let funnel = lower.contains("funnel");
    let https = lower.contains("https") || lower.contains("certificate") || lower.contains("cert");
    let blocked = [
        "not enabled",
        "not available",
        "disabled",
        "enable",
        "permission",
        "not allowed",
        "denied",
        "does not support",
        "unsupported",
        "must be enabled",
        "not authorized",
    ]
    .iter()
    .any(|marker| lower.contains(marker));
    blocked && (funnel || https)
}

#[derive(Debug, Clone, Default)]
pub struct CliOutput {
    pub stdout: String,
    pub stderr: String,
    pub code: Option<i32>,
    /// 等待超时被强制结束：已收集到的输出仍然有效，可能是交互提示。
    pub timed_out: bool,
}

impl CliOutput {
    pub fn success(&self) -> bool {
        self.code == Some(0)
    }

    pub fn combined(&self) -> String {
        format!("{}\n{}", self.stdout, self.stderr)
    }

    pub fn error_summary(&self) -> String {
        let first = self
            .stderr
            .lines()
            .chain(self.stdout.lines())
            .find(|l| !l.trim().is_empty())
            .unwrap_or("请检查工具登录与权限");
        format!(
            "工具退出码 {:?}：{}",
            self.code,
            first.chars().take(300).collect::<String>()
        )
    }
}

/// Platform-specific CLI file name: Windows binaries carry `.exe`, Unix ones do not.
fn exe_file_name(base: &str) -> String {
    if cfg!(windows) {
        format!("{base}.exe")
    } else {
        base.to_owned()
    }
}

/// Normalize a caller-supplied executable name for the current platform.
/// Call sites may pass Windows-style `*.exe` names; strip the suffix on Unix.
fn platform_exe_name(name: &str) -> &str {
    if cfg!(windows) {
        name
    } else {
        name.strip_suffix(".exe").unwrap_or(name)
    }
}

/// CLI shipped inside the macOS Tailscale app bundle.
#[cfg(target_os = "macos")]
fn tailscale_app_bundle_exe() -> PathBuf {
    PathBuf::from("/Applications/Tailscale.app/Contents/MacOS/Tailscale")
}

pub fn discover_executable(name: &str) -> Option<PathBuf> {
    let name = platform_exe_name(name);
    if let Some(found) = std::env::var_os("PATH").and_then(|p| {
        std::env::split_paths(&p)
            .map(|d| d.join(name))
            .find(|p| p.is_file())
    }) {
        return Some(found);
    }
    let mut candidates = vec![];
    if name == "tailscale.exe" {
        candidates.push(PathBuf::from(r"C:\Program Files\Tailscale\tailscale.exe"));
    }
    if let Some(local) = dirs::data_local_dir() {
        candidates.push(local.join("Microsoft/WinGet/Links").join(name));
    }
    if let Some(program) = std::env::var_os("ProgramFiles") {
        let program = PathBuf::from(program);
        candidates.push(program.join("cloudflared").join(name));
        candidates.push(program.join("WinGet/Links").join(name));
        if name == "cloudflared.exe" {
            for base in [
                program.join("WinGet/Packages"),
                dirs::data_local_dir()
                    .unwrap_or_default()
                    .join("Microsoft/WinGet/Packages"),
            ] {
                if let Ok(entries) = std::fs::read_dir(base) {
                    for entry in entries.flatten().filter(|e| {
                        e.file_name()
                            .to_string_lossy()
                            .starts_with("Cloudflare.cloudflared_")
                    }) {
                        candidates.push(entry.path().join(name));
                    }
                }
            }
        }
    }
    if cfg!(unix) {
        candidates.push(PathBuf::from("/usr/local/bin").join(name));
        // Apple Silicon Homebrew lives here; GUI apps start with a minimal
        // PATH that does not include it, so PATH lookup alone misses brew
        // installs of tailscale / cloudflared.
        candidates.push(PathBuf::from("/opt/homebrew/bin").join(name));
        candidates.push(PathBuf::from("/usr/bin").join(name));
    }
    // The macOS Tailscale app keeps its CLI inside the bundle under a
    // capitalised file name; treat it like the Windows Program Files
    // special case above.
    #[cfg(target_os = "macos")]
    if name == "tailscale" {
        candidates.push(tailscale_app_bundle_exe());
    }
    candidates.into_iter().find(|p| p.is_file())
}
pub fn command(exe: &std::path::Path) -> Command {
    let mut native = std::process::Command::new(exe);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        native.creation_flags(0x08000000);
    }
    let mut cmd = Command::from(native);
    cmd.kill_on_drop(true);
    cmd
}
pub async fn run_cli(exe: &std::path::Path, args: &[&str]) -> Result<String, String> {
    let out = run_cli_capture(exe, args).await?;
    if out.timed_out {
        return Err("命令超时，子进程已取消".into());
    }
    if !out.success() {
        return Err(out.error_summary());
    }
    Ok(out.stdout)
}

/// 执行 CLI 并保留全部输出：Funnel 授权链接往往在错误的后续行里，
/// 而且 `funnel` 在需要授权时会先打印提示再等待，超时前的输出也必须留下。
pub async fn run_cli_capture(exe: &std::path::Path, args: &[&str]) -> Result<CliOutput, String> {
    run_cli_capture_until(exe, args, Duration::from_secs(12), None).await
}

/// 同 `run_cli_capture`，但遇到预期的提示行就提前结束，不必等到超时。
pub async fn run_cli_capture_until(
    exe: &std::path::Path,
    args: &[&str],
    limit: Duration,
    stop: Option<fn(&str) -> bool>,
) -> Result<CliOutput, String> {
    let mut cmd = command(exe);
    cmd.args(args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("工具启动失败：{}", e.kind()))?;
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<(bool, String)>();
    if let Some(out) = child.stdout.take() {
        stream_lines(out, tx.clone(), false);
    }
    if let Some(err) = child.stderr.take() {
        stream_lines(err, tx.clone(), true);
    }
    drop(tx);
    let mut output = CliOutput::default();
    let deadline = tokio::time::Instant::now() + limit;
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            let _ = child.start_kill();
            let _ = tokio::time::timeout(Duration::from_secs(3), child.wait()).await;
            output.timed_out = true;
            break;
        }
        match tokio::time::timeout(remaining, rx.recv()).await {
            Err(_) => {
                let _ = child.start_kill();
                let _ = tokio::time::timeout(Duration::from_secs(3), child.wait()).await;
                output.timed_out = true;
                break;
            }
            // 两个输出流都关闭说明进程已结束。
            Ok(None) => break,
            Ok(Some((is_stderr, line))) => {
                let target = if is_stderr {
                    &mut output.stderr
                } else {
                    &mut output.stdout
                };
                target.push_str(&line);
                target.push('\n');
                if let Some(stop) = stop {
                    let text = output.combined();
                    if stop(&text) {
                        let _ = child.start_kill();
                        let _ = tokio::time::timeout(Duration::from_secs(3), child.wait()).await;
                        return Ok(output);
                    }
                }
            }
        }
    }
    if !output.timed_out {
        output.code = tokio::time::timeout(Duration::from_secs(2), child.wait())
            .await
            .ok()
            .and_then(|status| status.ok())
            .and_then(|status| status.code());
    }
    Ok(output)
}
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Owner {
    port: u16,
    provider: ProviderKind,
}

pub struct TunnelManager {
    profile: RuntimeProfile,
    child: Option<Child>,
    #[cfg(windows)]
    child_job: Option<crate::core::job::ChildJob>,
    owned: bool,
    port: u16,
    current: ProviderSettings,
    /// Cloudflare Quick Tunnel 分配的临时地址，进程重启后重新写入。
    quick_url: Option<String>,
    /// Tailscale Funnel 未授权时拿到的官方启用链接（或管理台兜底链接）。
    funnel_url: Option<String>,
    funnel_required: bool,
}
/// Quick Tunnel 从启动到拿到地址的等待上限。
const QUICK_TUNNEL_TIMEOUT_SECS: u64 = 45;

impl TunnelManager {
    pub fn new(profile: RuntimeProfile) -> Self {
        Self {
            profile,
            child: None,
            #[cfg(windows)]
            child_job: None,
            owned: false,
            port: 0,
            current: ProviderSettings::default(),
            quick_url: None,
            funnel_url: None,
            funnel_required: false,
        }
    }
    fn owner_path(&self) -> PathBuf {
        self.profile.home.join("tunnel-owner.json")
    }
    fn remember(&self, settings: &ProviderSettings, port: u16) -> Result<(), String> {
        crate::core::storage::atomic_write(
            &self.owner_path(),
            &serde_json::to_vec(&Owner {
                port,
                provider: settings.kind.clone(),
            })
            .map_err(|e| e.to_string())?,
        )
        .map_err(|_| "不能保存隧道归属，已拒绝修改入口".into())
    }
    pub async fn start(
        &mut self,
        settings: &ProviderSettings,
        port: u16,
    ) -> Result<TunnelObservation, String> {
        if self.profile.is_development() {
            self.current = settings.clone();
            self.port = port;
            self.owned = true;
            return self.observe().await;
        }
        match settings.kind {
            ProviderKind::Tailscale => {
                let exe =
                    discover_executable(&exe_file_name("tailscale")).ok_or("尚未安装 Tailscale")?;
                let status = run_cli_capture(&exe, &["funnel", "status", "--json"]).await?;
                if !status.success() {
                    return Err(self.note_funnel_block(status));
                }
                let cfg: Value = serde_json::from_str(&status.stdout)
                    .map_err(|_| "无法解析 Tailscale 配置，未改变入口")?;
                ensure_exclusive_mapping(&cfg, port)?;
                self.remember(settings, port)?;
                // 先记归属再执行：超时/崩溃后可以识别本次未完成操作。
                self.current = settings.clone();
                self.port = port;
                self.owned = true;
                let applied = run_cli_capture_until(
                    &exe,
                    &["funnel", "--bg", "--https=443", &port.to_string()],
                    Duration::from_secs(20),
                    Some(funnel_prompt_seen),
                )
                .await?;
                if !applied.success() {
                    return Err(self.note_funnel_block(applied));
                }
                self.funnel_required = false;
                self.funnel_url = None;
                self.quick_url = None;
            }
            ProviderKind::CloudflareQuick => {
                let exe = discover_executable(&exe_file_name("cloudflared"))
                    .ok_or("尚未安装 cloudflared")?;
                if self.child.is_some() {
                    self.stop_child().await;
                }
                let mut cmd = command(&exe);
                cmd.arg("tunnel")
                    .arg("--no-autoupdate")
                    .arg("--url")
                    .arg(format!("http://127.0.0.1:{port}"))
                    .stdout(std::process::Stdio::piped())
                    .stderr(std::process::Stdio::piped());
                let mut child = cmd
                    .spawn()
                    .map_err(|e| format!("cloudflared 启动失败：{}", e.kind()))?;
                let stdout = child.stdout.take();
                let stderr = child.stderr.take();
                #[cfg(windows)]
                {
                    self.child_job = Some(
                        crate::core::job::ChildJob::attach_tokio(&child)
                            .map_err(|_| "无法建立隧道子进程退出保护，已取消启动")?,
                    );
                }
                self.child = Some(child);
                self.current = settings.clone();
                self.port = port;
                self.owned = true;
                self.quick_url = None;
                self.funnel_required = false;
                self.funnel_url = None;
                match wait_for_quick_tunnel(
                    stdout,
                    stderr,
                    Duration::from_secs(QUICK_TUNNEL_TIMEOUT_SECS),
                )
                .await
                {
                    Ok(url) => self.quick_url = Some(url),
                    Err(error) => {
                        self.stop_child().await;
                        self.owned = false;
                        return Err(error);
                    }
                }
            }
            ProviderKind::CloudflareNamed => {
                let exe = discover_executable(&exe_file_name("cloudflared"))
                    .ok_or("尚未安装 cloudflared")?;
                validate_provider(settings)?;
                let mut cmd = command(&exe);
                cmd.arg("tunnel").arg("--no-autoupdate").args([
                    "--url",
                    &format!("http://127.0.0.1:{port}"),
                    "run",
                    &settings.tunnel_id,
                ]);
                cmd.stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null());
                let child = cmd
                    .spawn()
                    .map_err(|e| format!("cloudflared 启动失败：{}", e.kind()))?;
                #[cfg(windows)]
                {
                    self.child_job = Some(
                        crate::core::job::ChildJob::attach_tokio(&child)
                            .map_err(|_| "无法建立隧道子进程退出保护，已取消启动")?,
                    );
                }
                self.child = Some(child);
                self.current = settings.clone();
                self.port = port;
                self.owned = true;
                self.quick_url = None;
            }
        }
        self.observe().await
    }
    /// Funnel 未授权时记录官方启用链接，并返回给上层的一句话说明。
    fn note_funnel_block(&mut self, output: CliOutput) -> String {
        let text = output.combined();
        if !needs_funnel_authorization(&text) {
            return output.error_summary();
        }
        self.funnel_required = true;
        self.funnel_url = Some(funnel_enable_url(&text).unwrap_or_else(|| FUNNEL_ADMIN_URL.into()));
        "Funnel 未启用：请在 Tailscale 管理台启用 Funnel，或改用测试连接".into()
    }
    async fn stop_child(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.start_kill();
            let _ = tokio::time::timeout(Duration::from_secs(3), child.wait()).await;
        }
        #[cfg(windows)]
        {
            self.child_job.take();
        }
        self.quick_url = None;
    }
    pub async fn stop(&mut self) -> Result<(), String> {
        if self.profile.is_development() {
            self.owned = false;
            return Ok(());
        }
        if let Some(mut child) = self.child.take() {
            let _ = child.start_kill();
            if tokio::time::timeout(Duration::from_secs(3), child.wait())
                .await
                .is_err()
            {
                self.child = Some(child);
                return Err("隧道子进程停止超时，文件服务将单独停止".into());
            }
        }
        #[cfg(windows)]
        {
            self.child_job.take();
        }
        self.quick_url = None;
        if self.owned && self.current.kind == ProviderKind::Tailscale {
            let exe = discover_executable(&exe_file_name("tailscale"))
                .ok_or("Tailscale 工具不可用，无法清理入口")?;
            let raw = run_cli(&exe, &["funnel", "status", "--json"]).await?;
            let cfg: Value =
                serde_json::from_str(&raw).map_err(|_| "无法确认隧道归属，未撤销入口")?;
            ensure_exclusive_mapping(&cfg, self.port)?;
            if has_mapping(&cfg, self.port) {
                run_cli(&exe, &["funnel", "--https=443", "off"]).await?;
            }
        }
        let was_owned = self.owned;
        self.owned = false;
        self.funnel_required = false;
        self.funnel_url = None;
        if was_owned && self.owner_path().exists() {
            std::fs::remove_file(self.owner_path())
                .map_err(|_| "入口已停止，但归属记录清理失败")?;
        }
        Ok(())
    }
    pub async fn observe(&mut self) -> Result<TunnelObservation, String> {
        if self.profile.is_development() {
            return Ok(TunnelObservation::simulated(self.owned));
        }
        match self.current.kind {
            ProviderKind::Tailscale => {
                observe_tailscale(self.port, self.funnel_url.as_deref()).await
            }
            ProviderKind::CloudflareQuick => {
                let running = match self.child.as_mut() {
                    Some(child) => child
                        .try_wait()
                        .map_err(|_| "无法检查 cloudflared 进程")?
                        .is_none(),
                    None => false,
                };
                let url = if running {
                    self.quick_url.clone()
                } else {
                    None
                };
                let configured = running && url.is_some();
                Ok(TunnelObservation {
                    configured,
                    online: configured,
                    url,
                    note: if !running {
                        "隧道进程已退出".into()
                    } else if configured {
                        "测试隧道运行中；公网来源尚未验证".into()
                    } else {
                        "测试隧道正在等待 Cloudflare 分配地址".into()
                    },
                    ..Default::default()
                })
            }
            ProviderKind::CloudflareNamed => {
                let running = match self.child.as_mut() {
                    Some(child) => child
                        .try_wait()
                        .map_err(|_| "无法检查 cloudflared 进程")?
                        .is_none(),
                    None => false,
                };
                let url = Some(format!("https://{}", self.current.hostname));
                Ok(TunnelObservation {
                    configured: running,
                    online: running,
                    url,
                    note: if running {
                        "隧道进程运行中；公网来源尚未验证".into()
                    } else {
                        "隧道进程已退出".into()
                    },
                    ..Default::default()
                })
            }
        }
    }
    pub fn adopt_pending_owner(&mut self, settings: &ProviderSettings, port: u16) {
        self.port = port;
        self.current = settings.clone();
        if let Ok(raw) = std::fs::read(self.owner_path())
            && let Ok(owner) = serde_json::from_slice::<Owner>(&raw)
            && owner.provider == settings.kind
            && owner.port == port
        {
            self.owned = true;
            self.port = port;
            self.current = settings.clone();
        }
    }
    pub fn is_owned(&self) -> bool {
        self.owned
    }
    /// 当前隧道是否属于这个连接方式与端口；用于避免监督器反复重启已有的子进程。
    pub(crate) fn matches_owner(&self, kind: ProviderKind, port: u16) -> bool {
        self.owned && self.current.kind == kind && self.port == port
    }
    /// 需要用户手动授权时提供的链接（Funnel 启用页）。
    pub(crate) fn action_url(&self) -> Option<String> {
        self.funnel_url.clone()
    }
    pub(crate) fn funnel_required(&self) -> bool {
        self.funnel_required
    }
}

pub(crate) async fn observe_tailscale(
    port: u16,
    known_funnel_url: Option<&str>,
) -> Result<TunnelObservation, String> {
    let exe = discover_executable(&exe_file_name("tailscale")).ok_or("尚未安装 Tailscale")?;
    let raw = run_cli(&exe, &["funnel", "status", "--json"]).await?;
    let cfg: Value = serde_json::from_str(&raw).map_err(|_| "Tailscale 状态未知：配置解析失败")?;
    let configured = has_mapping(&cfg, port);
    // 映射已指向本应用但 Funnel 未允许：正常状态查询不会报错，所以单独判定。
    let blocked = funnel_not_allowed(&cfg, port);
    let node: Value = serde_json::from_str(&run_cli(&exe, &["status", "--json"]).await?)
        .map_err(|_| "节点状态解析失败")?;
    let online = node["BackendState"] == "Running" && node["Self"]["Online"] == true;
    let url = cfg["Web"].as_object().and_then(|web| {
        web.iter()
            .find(|(host, v)| {
                host.ends_with(":443")
                    && v["Handlers"]["/"]["Proxy"] == format!("http://127.0.0.1:{}", port)
            })
            .map(|(host, _)| format!("https://{}", host.trim_end_matches(":443")))
    });
    Ok(TunnelObservation {
        configured,
        online,
        url,
        note: if !online {
            "Tailscale 节点未在线".into()
        } else if !configured {
            "隧道映射与当前 API 不一致".into()
        } else {
            "隧道已配置；公网来源尚未验证".into()
        },
        // 优先沿用启动失败时 CLI 给出的节点级授权链接，之后才退回管理台页面。
        action_url: blocked.then(|| {
            known_funnel_url
                .and_then(normalize_funnel_url)
                .unwrap_or_else(|| FUNNEL_ADMIN_URL.to_owned())
        }),
        funnel_authorization_required: blocked,
    })
}

/// 已经有指向本应用的 443 转发，但 Tailscale 未允许该主机启用 Funnel。
fn funnel_not_allowed(cfg: &Value, port: u16) -> bool {
    cfg["Web"].as_object().is_some_and(|web| {
        web.iter().any(|(host, v)| {
            host.ends_with(":443")
                && v["Handlers"]["/"]["Proxy"] == format!("http://127.0.0.1:{port}")
                && cfg["AllowFunnel"][host] != true
        })
    })
}

/// 从 cloudflared 的 stdout/stderr 里等出 `https://<slug>.trycloudflare.com`。
async fn wait_for_quick_tunnel(
    stdout: Option<tokio::process::ChildStdout>,
    stderr: Option<tokio::process::ChildStderr>,
    limit: Duration,
) -> Result<String, String> {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<(bool, String)>();
    if let Some(out) = stdout {
        stream_lines(out, tx.clone(), false);
    }
    if let Some(err) = stderr {
        stream_lines(err, tx.clone(), true);
    }
    drop(tx);
    let deadline = tokio::time::Instant::now() + limit;
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            return Err("cloudflared 在超时前没有返回测试地址，请检查网络后重试".into());
        }
        let next = tokio::time::timeout(remaining, rx.recv()).await;
        match next {
            Err(_) => {
                return Err("cloudflared 在超时前没有返回测试地址，请检查网络后重试".into());
            }
            Ok(None) => return Err("cloudflared 在返回测试地址前退出，请检查网络".into()),
            Ok(Some((_, line))) => {
                if let Some(url) = find_quick_tunnel_url(&line) {
                    // 后台继续消费剩余输出，避免 cloudflared 因管道写满而退出。
                    tokio::spawn(async move { while rx.recv().await.is_some() {} });
                    return Ok(url);
                }
            }
        }
    }
}

/// 持续读取子进程输出：管道没人读会让 cloudflared 写满缓冲区而卡住。
/// 接收端即使已经不再需要内容也要读完，所以发送失败时不退出。
fn stream_lines<R>(
    reader: R,
    tx: tokio::sync::mpsc::UnboundedSender<(bool, String)>,
    is_stderr: bool,
) where
    R: tokio::io::AsyncRead + Unpin + Send + 'static,
{
    tokio::spawn(async move {
        use tokio::io::AsyncBufReadExt;
        let mut lines = tokio::io::BufReader::new(reader).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            let _ = tx.send((is_stderr, line));
        }
    });
}

pub fn validate_provider(settings: &ProviderSettings) -> Result<(), String> {
    if settings.kind == ProviderKind::CloudflareNamed {
        if settings.tunnel_id.is_empty()
            || settings.tunnel_id.len() > 100
            || !settings
                .tunnel_id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err("请输入有效的隧道 ID 或名称".into());
        }
        let hostname = &settings.hostname;
        if hostname.len() > 253
            || !hostname.contains('.')
            || !hostname.split('.').all(|s| {
                !s.is_empty()
                    && s.len() <= 63
                    && !s.starts_with('-')
                    && !s.ends_with('-')
                    && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            })
        {
            return Err("请输入不含协议、端口或路径的域名".into());
        }
    }
    Ok(())
}
fn has_mapping(cfg: &Value, port: u16) -> bool {
    cfg["TCP"]["443"]["HTTPS"] == true
        && cfg["Web"].as_object().is_some_and(|web| {
            web.iter().any(|(host, v)| {
                host.ends_with(":443")
                    && v["Handlers"]["/"]["Proxy"] == format!("http://127.0.0.1:{port}")
                    && cfg["AllowFunnel"][host] == true
            })
        })
}
pub(crate) fn ensure_exclusive_mapping(cfg: &Value, port: u16) -> Result<(), String> {
    let object = cfg
        .as_object()
        .ok_or("Tailscale 返回了未知结构，未改变转发")?;
    if !object.is_empty()
        && !["Web", "TCP", "AllowFunnel"]
            .iter()
            .any(|key| object.contains_key(*key))
    {
        return Err("Tailscale 配置结构未知，未改变转发".into());
    }
    if object.get("Web").is_some_and(|v| !v.is_object()) {
        return Err("Tailscale 路由结构无效".into());
    }
    if let Some(web) = cfg["Web"].as_object() {
        for (host, entry) in web {
            if !host.ends_with(":443") {
                continue;
            }
            if let Some(handlers) = entry["Handlers"].as_object() {
                for (path, handler) in handlers {
                    if path != "/" || handler["Proxy"] != format!("http://127.0.0.1:{port}") {
                        return Err("443 入口含其他应用的转发，已拒绝覆盖或撤销".into());
                    }
                }
            } else {
                return Err("443 路由结构未知，未改变转发".into());
            }
        }
    }
    if cfg["TCP"]["443"].get("TCPForward").is_some() {
        return Err("443 正被其他 TCP 转发使用".into());
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(target_os = "macos")]
    #[test]
    fn tailscale_bundle_path_points_into_the_app() {
        assert_eq!(
            tailscale_app_bundle_exe(),
            PathBuf::from("/Applications/Tailscale.app/Contents/MacOS/Tailscale")
        );
    }
    #[test]
    fn platform_exe_name_strips_exe_on_unix() {
        if cfg!(not(windows)) {
            assert_eq!(platform_exe_name("tailscale.exe"), "tailscale");
            assert_eq!(platform_exe_name("tailscale"), "tailscale");
            assert_eq!(platform_exe_name("cloudflared.exe"), "cloudflared");
        }
    }
    #[test]
    fn mapping_checks_target_and_rejects_foreign_handlers() {
        assert!(ensure_exclusive_mapping(&json!(null), 18790).is_err());
        assert!(ensure_exclusive_mapping(&json!({"unexpected":true}), 18790).is_err());
        assert!(ensure_exclusive_mapping(&json!({"Web":[]}), 18790).is_err());
        let cfg = json!({"TCP":{"443":{"HTTPS":true}},"Web":{"example.ts.net:443":{"Handlers":{"/":{"Proxy":"http://127.0.0.1:18790"}}}},"AllowFunnel":{"example.ts.net:443":true}});
        assert!(has_mapping(&cfg, 18790));
        assert!(!has_mapping(&cfg, 18795));
        assert!(ensure_exclusive_mapping(&cfg, 18795).is_err());
        let foreign = json!({"Web":{"example.ts.net:443":{"Handlers":{"/other":{"Proxy":"http://127.0.0.1:1234"}}}}});
        assert!(ensure_exclusive_mapping(&foreign, 18790).is_err());
    }
    #[test]
    fn quick_tunnel_url_is_read_from_cloudflared_output() {
        // cloudflared 把地址画在框里输出到 stderr。
        let banner = "2026-11-30T03:04:05Z INF +--------------------------------------------------------------------------------------------+\n2026-11-30T03:04:05Z INF |  https://early-plum-lamp-vegas.trycloudflare.com                                             |\n2026-11-30T03:04:05Z INF +--------------------------------------------------------------------------------------------+";
        assert_eq!(
            find_quick_tunnel_url(banner).as_deref(),
            Some("https://early-plum-lamp-vegas.trycloudflare.com")
        );
        assert_eq!(
            find_quick_tunnel_url("INF Your quick Tunnel has been created! Visit it at: https://plain-moon-zone.trycloudflare.com/")
                .as_deref(),
            Some("https://plain-moon-zone.trycloudflare.com")
        );
        assert_eq!(
            find_quick_tunnel_url("INF Registered tunnel connection"),
            None
        );
        assert_eq!(find_quick_tunnel_url("https://example.com"), None);
        assert_eq!(
            find_quick_tunnel_url("http://early-plum-lamp-vegas.trycloudflare.com"),
            None
        );
        assert_eq!(
            find_quick_tunnel_url("https://a.trycloudflare.com/path"),
            None
        );
    }
    #[test]
    fn funnel_enable_link_is_read_from_tailscale_error() {
        let text = "Funnel is not enabled on your tailnet.\n\nTo enable Funnel, visit:\n\n  https://login.tailscale.com/f/funnel?node=nXyZ1234\n";
        assert_eq!(
            funnel_enable_url(text).as_deref(),
            Some("https://login.tailscale.com/f/funnel?node=nXyZ1234")
        );
        // 终端颜色码不应该被拼进链接。
        let colored = "To give access to this node visit:\n\u{1b}[36mhttps://login.tailscale.com/f/funnel?node=nsKGo6k9ZF11CNTRL\u{1b}[0m\n";
        assert_eq!(
            funnel_enable_url(colored).as_deref(),
            Some("https://login.tailscale.com/f/funnel?node=nsKGo6k9ZF11CNTRL")
        );
        // 帮助文档不是授权页；取不到授权链接时交给固定的管理台兜底。
        assert_eq!(
            funnel_enable_url("See https://tailscale.com/kb/1153/enabling-https."),
            None
        );
        assert_eq!(funnel_enable_url("https://example.com/help"), None);
    }
    #[test]
    fn funnel_links_are_validated_before_opening() {
        assert_eq!(
            normalize_funnel_url("https://login.tailscale.com/f/funnel?node=nAbC1234").as_deref(),
            Some("https://login.tailscale.com/f/funnel?node=nAbC1234")
        );
        // 空 node、重复 node、非法字符、非 https 与外部域名都不应被打开。
        assert_eq!(
            normalize_funnel_url("https://login.tailscale.com/f/funnel"),
            None
        );
        assert_eq!(
            normalize_funnel_url("https://login.tailscale.com/f/funnel?node="),
            None
        );
        assert_eq!(
            normalize_funnel_url("https://login.tailscale.com/f/funnel?node=nXyZ&node=nAbC"),
            None
        );
        assert_eq!(
            normalize_funnel_url("https://login.tailscale.com/f/funnel?node=n%00xy"),
            None
        );
        assert_eq!(
            normalize_funnel_url("http://login.tailscale.com/f/funnel?node=nXyZ1234"),
            None
        );
        assert_eq!(
            normalize_funnel_url("https://example.com/f/funnel?node=nXyZ1234"),
            None
        );
        // 管理台页面：功能（Funnel 开关）、DNS（HTTPS 证书）、机器页可用，
        // 而 `/admin/settings/funnel` 并不存在，会回到 404。
        assert_eq!(
            normalize_funnel_url(FUNNEL_ADMIN_URL).as_deref(),
            Some(FUNNEL_ADMIN_URL)
        );
        assert_eq!(
            normalize_funnel_url(HTTPS_ADMIN_URL).as_deref(),
            Some(HTTPS_ADMIN_URL)
        );
        assert_eq!(
            normalize_funnel_url(MACHINES_ADMIN_URL).as_deref(),
            Some(MACHINES_ADMIN_URL)
        );
        assert_eq!(
            normalize_funnel_url("https://login.tailscale.com/admin/settings/funnel"),
            None
        );
    }
    #[test]
    fn funnel_admin_fallback_targets_an_existing_page() {
        assert_eq!(
            FUNNEL_ADMIN_URL,
            "https://login.tailscale.com/admin/settings/features"
        );
        assert_eq!(HTTPS_ADMIN_URL, "https://login.tailscale.com/admin/dns");
    }
    #[test]
    fn ansi_sequences_are_stripped_before_parsing_urls() {
        let raw =
            "\u{1b}[1mWARN\u{1b}[0m https://login.tailscale.com/f/funnel?node=nAbC1234\u{1b}[0m\r";
        assert_eq!(
            strip_ansi(raw),
            "WARN https://login.tailscale.com/f/funnel?node=nAbC1234\r"
        );
        assert_eq!(
            find_quick_tunnel_url(
                "\u{1b}[32mhttps://early-plum-lamp-vegas.trycloudflare.com\u{1b}[0m"
            )
            .as_deref(),
            Some("https://early-plum-lamp-vegas.trycloudflare.com")
        );
    }
    #[test]
    fn blocked_mapping_uses_the_known_node_link_before_the_fallback() {
        // observe_tailscale 的选择逻辑：已知节点链接 > 管理台页面。
        let known = "https://login.tailscale.com/f/funnel?node=nAbC1234";
        let chosen = Some(known)
            .and_then(normalize_funnel_url)
            .unwrap_or_else(|| FUNNEL_ADMIN_URL.to_owned());
        assert_eq!(chosen, known);
        assert_eq!(
            None::<&str>
                .and_then(normalize_funnel_url)
                .unwrap_or_else(|| FUNNEL_ADMIN_URL.to_owned()),
            FUNNEL_ADMIN_URL
        );
        assert_eq!(
            Some("https://login.tailscale.com/admin/settings/funnel")
                .and_then(normalize_funnel_url)
                .unwrap_or_else(|| FUNNEL_ADMIN_URL.to_owned()),
            FUNNEL_ADMIN_URL
        );
    }
    #[test]
    fn funnel_permission_failures_are_detected() {
        assert!(needs_funnel_authorization(
            "Funnel is not enabled on your tailnet. To enable Funnel, visit: https://login.tailscale.com/f/funnel"
        ));
        assert!(needs_funnel_authorization(
            "Funnel not available; HTTPS must be enabled. See https://tailscale.com/kb/1153/enabling-https"
        ));
        assert!(needs_funnel_authorization(
            "funnel access denied: your tailnet policy does not allow nodeAttrs funnel"
        ));
        // 登录失效之类的错误不应被当成 Funnel 授权问题。
        assert!(!needs_funnel_authorization(
            "failed to connect to local tailscaled; it doesn't appear to be running"
        ));
        assert!(!needs_funnel_authorization("not logged in"));
    }
    #[test]
    fn serve_mapping_without_funnel_allowance_is_reported() {
        let serve_only = json!({"TCP":{"443":{"HTTPS":true}},"Web":{"host.ts.net:443":{"Handlers":{"/":{"Proxy":"http://127.0.0.1:18790"}}}}});
        assert!(funnel_not_allowed(&serve_only, 18790));
        assert!(!funnel_not_allowed(&serve_only, 18795));
        let allowed = json!({"Web":{"host.ts.net:443":{"Handlers":{"/":{"Proxy":"http://127.0.0.1:18790"}}}},"AllowFunnel":{"host.ts.net:443":true}});
        assert!(!funnel_not_allowed(&allowed, 18790));
    }
    #[test]
    fn funnel_authorization_prompts_are_recognized_early() {
        assert!(funnel_prompt_seen(
            "Funnel is not enabled on your tailnet.\n\nTo enable Funnel, visit:\n  https://login.tailscale.com/f/funnel?node=nXyZ"
        ));
        assert!(funnel_prompt_seen(
            "Funnel not available; HTTPS must be enabled."
        ));
        assert!(funnel_prompt_seen("Funnel is disabled for this node."));
        assert!(!funnel_prompt_seen(
            "Available on the internet:\nhttps://host.tail1234.ts.net"
        ));
        assert!(!funnel_prompt_seen("Success."));
    }
    #[test]
    fn funnel_authorization_observation_carries_action_link() {
        let observed = TunnelObservation::funnel_authorization(Some(FUNNEL_ADMIN_URL.to_owned()));
        assert!(observed.funnel_authorization_required);
        assert_eq!(observed.action_url.as_deref(), Some(FUNNEL_ADMIN_URL));
        assert!(!observed.configured && !observed.online && observed.url.is_none());
        let simulated = TunnelObservation::simulated(true);
        assert!(!simulated.funnel_authorization_required);
        assert!(simulated.action_url.is_none());
    }
    #[cfg(windows)]
    #[tokio::test]
    async fn closing_our_job_terminates_our_child() {
        let system =
            PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32/ping.exe");
        let mut child = command(&system)
            .args(["-n", "120", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let job = crate::core::job::ChildJob::attach_tokio(&child).unwrap();
        assert!(child.try_wait().unwrap().is_none());
        drop(job);
        // Windows may use exit code 0 when closing a kill-on-close job.
        // A 120-second child finishing within this bound proves containment.
        let _result = tokio::time::timeout(Duration::from_secs(5), child.wait())
            .await
            .unwrap()
            .unwrap();
    }
}
