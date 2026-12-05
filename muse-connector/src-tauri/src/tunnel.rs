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
    /// 本机自查（经公网地址回连）的结果。只在界面里作为参考显示：家宽路由器的
    /// hairpin NAT 限制会让它失败，而外部访问依旧正常。
    pub public_verified: Option<bool>,
    pub agent_public_verified: Option<bool>,
    /// 公网入口已在本机确认：本地文件服务健康，且隧道映射（Tailscale Funnel 的
    /// `AllowFunnel` + 443 HTTPS 转发 / Cloudflare 隧道）指向本应用端口。
    /// 首次配置的「准备公网连接」以它为准，不再依赖自测外链。
    pub entry_ready: bool,
    /// 本机自查因网络层失败（连接 / 超时 / DNS），常见于共享器回环限制；
    /// 界面只给提示，不当作入口故障。
    pub loopback_limited: bool,
    /// 当前故障可以通过打开这个页面解决时给出的链接（例如 Tailscale Funnel 启用页）。
    pub action_url: Option<String>,
    /// Tailscale Funnel 尚未授权，界面据此给出“打开授权页 / 改用测试连接”的引导。
    pub funnel_authorization_required: bool,
    /// `tailscale status --json` 的 `Self.CapMap` 等字段给出的 Funnel 前置条件；
    /// 拿不到时为空，界面退回旧的单一授权提示。
    pub funnel_diagnostics: Option<FunnelDiagnostics>,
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
            entry_ready: false,
            loopback_limited: false,
            action_url: None,
            funnel_authorization_required: false,
            funnel_diagnostics: None,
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
    pub funnel_diagnostics: Option<FunnelDiagnostics>,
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
    /// 有诊断结果时按第一项缺失条件给出说明，避免把 ACL / HTTPS 问题说成“去授权页”。
    pub(crate) fn funnel_authorization(
        action_url: Option<String>,
        diagnostics: Option<FunnelDiagnostics>,
    ) -> Self {
        let note = diagnostics
            .as_ref()
            .and_then(|d| d.missing.first().copied())
            .map(funnel_block_note)
            .unwrap_or("Funnel 未启用：需要在 Tailscale 管理台启用 Funnel");
        Self {
            configured: false,
            online: false,
            url: None,
            note: note.into(),
            action_url,
            funnel_authorization_required: true,
            funnel_diagnostics: diagnostics,
        }
    }
}

/// Funnel 能工作前必须满足的条件，按用户应当处理的先后排列。
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum FunnelPrerequisite {
    /// `BackendState` 不是 `Running`，或没有 `Self`。
    NotSignedIn,
    /// `Self.Online == false`。
    NodeOffline,
    /// 策略文件缺少 `nodeAttrs` 的 `funnel` 属性。
    AclMissing,
    /// tailnet 未启用 HTTPS 证书。
    HttpsMissing,
    /// `CurrentTailnet.MagicDNSEnabled == false`。
    MagicDnsDisabled,
    /// `funnel-ports` 不含 443。
    PortNotAllowed,
    /// 能力齐全，但 `AllowFunnel[<节点>:443]` 不是 `true`：需要节点级授权。
    NodeConsentRequired,
}

/// 由 `tailscale status --json`（与可选的 `funnel status --json`）得出的诊断。
/// `None` 表示 CLI 没给出该字段，不当作缺失。
#[derive(Debug, Clone, Serialize, Default, PartialEq, Eq)]
pub struct FunnelDiagnostics {
    pub signed_in: Option<bool>,
    pub node_online: Option<bool>,
    pub funnel_capability: Option<bool>,
    pub https_capability: Option<bool>,
    pub magic_dns: Option<bool>,
    pub magic_dns_suffix: Option<String>,
    pub allowed_ports: Vec<u16>,
    pub node_funnel_allowed: Option<bool>,
    /// 按 `FunnelPrerequisite` 顺序排列、不重复。
    pub missing: Vec<FunnelPrerequisite>,
    /// 原始 `CapMap` / `Capabilities` 键，只用于调试日志（不含值）。
    #[serde(skip)]
    pub capability_keys: Vec<String>,
}

impl FunnelDiagnostics {
    /// 能力都已确认（funnel、https 为真且 443 允许）：此时 CLI 仍报 Funnel 未启用，
    /// 只可能是节点级授权。
    fn capabilities_confirmed(&self) -> bool {
        self.funnel_capability == Some(true)
            && self.https_capability == Some(true)
            && self.allowed_ports.contains(&443)
    }

    /// CLI 是否给出了 `CapMap` / `Capabilities`：没有时只能退回文字推测。
    pub(crate) fn capabilities_known(&self) -> bool {
        self.funnel_capability.is_some() || self.https_capability.is_some()
    }

    fn push(&mut self, item: FunnelPrerequisite) {
        if !self.missing.contains(&item) {
            self.missing.push(item);
            self.missing.sort();
        }
    }
}

/// 每种缺失条件对应的一句话状态说明（界面与运行日志使用）。
pub(crate) fn funnel_block_note(item: FunnelPrerequisite) -> &'static str {
    match item {
        FunnelPrerequisite::NotSignedIn => "Tailscale 未登录或未运行",
        FunnelPrerequisite::NodeOffline => "Tailscale 节点未在线",
        FunnelPrerequisite::NodeConsentRequired => {
            "Funnel 未启用：请在 Tailscale 管理台启用 Funnel，或改用测试连接"
        }
        _ => "Funnel 前置条件未满足：请按清单在 Tailscale 管理台完成设置",
    }
}

/// 识别的能力种类。键既可能是短名（`funnel`、`https`），也可能是完整 URL
/// （`https://tailscale.com/cap/funnel-ports?ports=443,8443,10000`）。
#[derive(Debug, PartialEq, Eq)]
enum Capability {
    Funnel,
    Https,
    FunnelPorts(Vec<u16>),
}

fn parse_capability(key: &str) -> Option<Capability> {
    let key = key.trim().to_ascii_lowercase();
    let (base, query) = match key.split_once('?') {
        Some((base, query)) => (base, Some(query)),
        None => (key.as_str(), None),
    };
    let base = base
        .strip_prefix("https://tailscale.com/cap/")
        .unwrap_or(base)
        .trim_end_matches('/');
    match base {
        "funnel" => Some(Capability::Funnel),
        "https" => Some(Capability::Https),
        "funnel-ports" => {
            let ports = query
                .into_iter()
                .flat_map(|q| q.split('&'))
                .filter_map(|pair| pair.strip_prefix("ports="))
                .flat_map(|list| list.split(','))
                .filter_map(|port| port.trim().parse::<u16>().ok())
                .collect();
            Some(Capability::FunnelPorts(ports))
        }
        _ => None,
    }
}

/// 从 `tailscale status --json`（`node`）与 `tailscale funnel status --json`（`serve`）
/// 得出 Funnel 前置条件。字段缺失记为未知，不让整个诊断失败。
pub(crate) fn diagnose_funnel(node: &Value, serve: Option<&Value>) -> FunnelDiagnostics {
    let mut diag = FunnelDiagnostics::default();
    let me = node.get("Self").filter(|v| v.is_object());
    let backend = node.get("BackendState").and_then(Value::as_str);
    diag.signed_in = match (backend, me) {
        (Some(state), _) => Some(state == "Running" && me.is_some()),
        (None, None) if node.is_object() => Some(false),
        _ => None,
    };
    if diag.signed_in == Some(false) {
        // 未登录或已停止时 CapMap 可能是旧的，其余条件不作判断。
        diag.push(FunnelPrerequisite::NotSignedIn);
        return diag;
    }
    let tailnet = node.get("CurrentTailnet");
    diag.magic_dns = tailnet
        .and_then(|t| t.get("MagicDNSEnabled"))
        .and_then(Value::as_bool);
    diag.magic_dns_suffix = tailnet
        .and_then(|t| t.get("MagicDNSSuffix"))
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let Some(me) = me else {
        return diag;
    };
    diag.node_online = me.get("Online").and_then(Value::as_bool);

    let cap_map = me.get("CapMap").and_then(Value::as_object);
    let cap_list = me.get("Capabilities").and_then(Value::as_array);
    if cap_map.is_some() || cap_list.is_some() {
        let keys: Vec<String> = cap_map
            .into_iter()
            .flat_map(|m| m.keys().cloned())
            .chain(
                cap_list
                    .into_iter()
                    .flatten()
                    .filter_map(|v| v.as_str().map(str::to_owned)),
            )
            .collect();
        let mut funnel = false;
        let mut https = false;
        let mut ports = vec![];
        for key in &keys {
            match parse_capability(key) {
                Some(Capability::Funnel) => funnel = true,
                Some(Capability::Https) => https = true,
                Some(Capability::FunnelPorts(list)) => ports.extend(list),
                None => {}
            }
        }
        ports.sort_unstable();
        ports.dedup();
        diag.funnel_capability = Some(funnel);
        diag.https_capability = Some(https);
        diag.allowed_ports = ports;
        diag.capability_keys = keys;
    }

    // 节点级授权：看本机 DNS 名对应的 443 入口是否已被允许 Funnel。
    let host = me
        .get("DNSName")
        .and_then(Value::as_str)
        .map(|name| name.trim_end_matches('.'))
        .filter(|name| !name.is_empty());
    if let (Some(serve), Some(host)) = (serve, host) {
        let key = format!("{host}:443");
        diag.node_funnel_allowed = match serve["AllowFunnel"].get(&key) {
            Some(Value::Bool(allowed)) => Some(*allowed),
            _ if serve["Web"].get(&key).is_some() => Some(false),
            _ => None,
        };
    }

    if diag.node_online == Some(false) {
        diag.push(FunnelPrerequisite::NodeOffline);
    }
    if diag.funnel_capability == Some(false) {
        diag.push(FunnelPrerequisite::AclMissing);
    }
    if diag.https_capability == Some(false) {
        diag.push(FunnelPrerequisite::HttpsMissing);
    }
    if diag.magic_dns == Some(false) {
        diag.push(FunnelPrerequisite::MagicDnsDisabled);
    }
    // 没有 funnel 属性时端口列表必然为空，只报 ACL 缺失，不重复提示端口。
    if diag.funnel_capability == Some(true) && !diag.allowed_ports.contains(&443) {
        diag.push(FunnelPrerequisite::PortNotAllowed);
    }
    // ACL 缺失时先修 ACL：节点授权页解决不了策略文件问题。
    if diag.funnel_capability != Some(false) && diag.node_funnel_allowed == Some(false) {
        diag.push(FunnelPrerequisite::NodeConsentRequired);
    }
    diag
}

/// Tailscale 管理台的「功能」页，可在这里为整个 tailnet 打开 Funnel；
/// 拿不到 CLI 输出的节点级授权链接时作为兜底。管理台并不存在
/// `/admin/settings/funnel` 页面，用它兜底会落到 404。
pub const FUNNEL_ADMIN_URL: &str = "https://login.tailscale.com/admin/settings/features";
/// 管理台的 DNS 页：Funnel 需要先为 tailnet 启用 HTTPS 证书。
pub const HTTPS_ADMIN_URL: &str = "https://login.tailscale.com/admin/dns";
/// 管理台的机器页：需要逐台编辑节点或调整 ACL 时的入口。
pub const MACHINES_ADMIN_URL: &str = "https://login.tailscale.com/admin/machines";
/// 管理台的 Access controls 页（含 JSON editor 标签）：在策略文件里加 `nodeAttrs`。
pub const ACLS_ADMIN_URL: &str = "https://login.tailscale.com/admin/acls";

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
        "/admin/acls" => Some(ACLS_ADMIN_URL.to_owned()),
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

/// Tailscale 首次为节点签发 HTTPS 证书时会打印等待提示，可能持续数十秒；
/// 这不是授权失败。
pub(crate) fn cert_wait_seen(text: &str) -> bool {
    let lower = text.to_lowercase();
    let cert = lower.contains("certificate") || lower.contains("cert ") || lower.contains("acme");
    cert && [
        "waiting",
        "provision",
        "obtaining",
        "issuing",
        "fetching",
        "requesting",
        "generating",
        "may take",
    ]
    .iter()
    .any(|marker| lower.contains(marker))
}

/// 判断 CLI 输出是否表示“Funnel（或 HTTPS 证书）尚未开通”，需要用户去管理台授权。
///
/// 这只是拿不到 `CapMap` 诊断时的兜底推测；证书签发等待不算授权失败。
pub(crate) fn needs_funnel_authorization(text: &str) -> bool {
    if cert_wait_seen(text) && !funnel_prompt_seen(text) {
        return false;
    }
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
    run_cli_capture_with(exe, args, limit, stop, None).await
}

/// 输出出现 `extend.0` 认可的内容时，把总等待上限放宽到 `extend.1`（从启动起算）。
/// 用于首次签发证书这类合法但较慢的阶段。
pub async fn run_cli_capture_with(
    exe: &std::path::Path,
    args: &[&str],
    limit: Duration,
    stop: Option<fn(&str) -> bool>,
    extend: Option<(fn(&str) -> bool, Duration)>,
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
    let started = tokio::time::Instant::now();
    let mut deadline = started + limit;
    let mut extended = false;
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
                let text = output.combined();
                if let Some((seen, longer)) = extend
                    && !extended
                    && seen(&text)
                {
                    extended = true;
                    deadline = deadline.max(started + longer);
                }
                if let Some(stop) = stop {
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
    /// 启动失败时读到的 Funnel 前置条件诊断。
    funnel_diag: Option<FunnelDiagnostics>,
    /// `funnel --bg` 正在等待首次签发证书时超时：入口可能稍后才可用，不算授权失败。
    cert_pending: bool,
}
/// Quick Tunnel 从启动到拿到地址的等待上限。
const QUICK_TUNNEL_TIMEOUT_SECS: u64 = 45;
/// `tailscale funnel --bg` 的常规等待上限。
const FUNNEL_APPLY_TIMEOUT_SECS: u64 = 20;
/// 看到证书签发等待提示后放宽到的上限：首次签发可能需要数十秒。
const FUNNEL_CERT_TIMEOUT_SECS: u64 = 60;
/// 证书签发中的状态说明。
const CERT_PENDING_NOTE: &str = "正在等待 Tailscale 签发 HTTPS 证书，首次连接可能需要数十秒";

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
            funnel_diag: None,
            cert_pending: false,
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
                self.cert_pending = false;
                let status = run_cli_capture(&exe, &["funnel", "status", "--json"]).await?;
                if !status.success() {
                    return Err(self.note_funnel_block(&exe, status, None).await);
                }
                let cfg: Value = serde_json::from_str(&status.stdout)
                    .map_err(|_| "无法解析 Tailscale 配置，未改变入口")?;
                ensure_exclusive_mapping(&cfg, port)?;
                self.remember(settings, port)?;
                // 先记归属再执行：超时/崩溃后可以识别本次未完成操作。
                self.current = settings.clone();
                self.port = port;
                self.owned = true;
                let applied = run_cli_capture_with(
                    &exe,
                    &["funnel", "--bg", "--https=443", &port.to_string()],
                    Duration::from_secs(FUNNEL_APPLY_TIMEOUT_SECS),
                    Some(funnel_prompt_seen),
                    Some((
                        cert_wait_seen,
                        Duration::from_secs(FUNNEL_CERT_TIMEOUT_SECS),
                    )),
                )
                .await?;
                let combined = applied.combined();
                if applied.timed_out && cert_wait_seen(&combined) && !funnel_prompt_seen(&combined)
                {
                    // 证书仍在签发：不当作授权失败，交给后续状态轮询确认入口。
                    self.cert_pending = true;
                } else if !applied.success() {
                    return Err(self.note_funnel_block(&exe, applied, Some(&cfg)).await);
                }
                self.funnel_required = false;
                self.funnel_url = None;
                self.funnel_diag = None;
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
                self.funnel_diag = None;
                self.cert_pending = false;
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
                self.funnel_required = false;
                self.funnel_url = None;
                self.funnel_diag = None;
                self.cert_pending = false;
            }
        }
        self.observe().await
    }
    /// Funnel 启动失败时读取 `CapMap` 诊断，记录官方启用链接，并返回给上层的一句话说明。
    ///
    /// 诊断能确认缺失条件时以诊断为准；诊断拿不到结论时才按 CLI 文字推测。
    async fn note_funnel_block(
        &mut self,
        exe: &std::path::Path,
        output: CliOutput,
        serve: Option<&Value>,
    ) -> String {
        let text = output.combined();
        let mut diag = match run_cli(exe, &["status", "--json"]).await {
            Ok(raw) => serde_json::from_str::<Value>(&raw)
                .ok()
                .map(|node| diagnose_funnel(&node, serve)),
            Err(_) => None,
        };
        let guessed = needs_funnel_authorization(&text);
        if let Some(found) = diag.as_mut()
            && found.missing.is_empty()
            && guessed
            && found.capabilities_confirmed()
        {
            // 能力齐全而 CLI 仍提示启用 Funnel：只剩节点级授权。
            found.push(FunnelPrerequisite::NodeConsentRequired);
        }
        let first = diag.as_ref().and_then(|d| d.missing.first().copied());
        if first.is_none() && !guessed {
            self.funnel_diag = diag;
            return output.error_summary();
        }
        self.funnel_required = true;
        self.funnel_url = Some(funnel_enable_url(&text).unwrap_or_else(|| FUNNEL_ADMIN_URL.into()));
        self.funnel_diag = diag;
        first
            .map(funnel_block_note)
            .unwrap_or("Funnel 未启用：请在 Tailscale 管理台启用 Funnel，或改用测试连接")
            .into()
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
        self.funnel_diag = None;
        self.cert_pending = false;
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
                let mut observed = observe_tailscale(self.port, self.funnel_url.as_deref()).await?;
                if self.cert_pending {
                    if observed.configured && observed.online {
                        self.cert_pending = false;
                    } else if !observed.funnel_authorization_required {
                        observed.note = CERT_PENDING_NOTE.into();
                    }
                }
                Ok(observed)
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
    /// 最近一次 Funnel 启动失败时的前置条件诊断。
    pub(crate) fn funnel_diagnostics(&self) -> Option<FunnelDiagnostics> {
        self.funnel_diag.clone()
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
    let node: Value = serde_json::from_str(&run_cli(&exe, &["status", "--json"]).await?)
        .map_err(|_| "节点状态解析失败")?;
    let online = node["BackendState"] == "Running" && node["Self"]["Online"] == true;
    // 同一份 status 输出里读出 CapMap 等前置条件，不额外调用 CLI。
    let diagnostics = diagnose_funnel(&node, Some(&cfg));
    // 映射已指向本应用但 Funnel 未允许：正常状态查询不会报错，所以单独判定。
    // 能确认缺失条件时以诊断为准，否则退回旧的映射判定。
    let blocked =
        !configured && (!diagnostics.missing.is_empty() || funnel_not_allowed(&cfg, port));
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
        note: if let Some(first) = diagnostics.missing.first().filter(|_| blocked) {
            funnel_block_note(*first).into()
        } else if !online {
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
        funnel_diagnostics: Some(diagnostics),
    })
}

/// 只读地重新诊断 Funnel 前置条件（`probe_funnel` 使用）：不改变任何入口。
pub(crate) async fn probe_funnel_prerequisites() -> Result<FunnelDiagnostics, String> {
    let exe = discover_executable(&exe_file_name("tailscale")).ok_or("尚未安装 Tailscale")?;
    let node: Value = serde_json::from_str(&run_cli(&exe, &["status", "--json"]).await?)
        .map_err(|_| "节点状态解析失败")?;
    // funnel status 失败（例如未登录）时只用节点状态诊断。
    let serve = run_cli(&exe, &["funnel", "status", "--json"])
        .await
        .ok()
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok());
    Ok(diagnose_funnel(&node, serve.as_ref()))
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
    use FunnelPrerequisite::*;

    /// 复制到策略文件（HuJSON）里的 `nodeAttrs` 片段：界面（`?raw` 导入）与此处读取同一个文件。
    const FUNNEL_NODE_ATTRS_SNIPPET: &str =
        include_str!("../../src/lib/tailscale-funnel-node-attrs.hujson");

    /// `tailscale status --json` 的最小形状：已登录、在线、MagicDNS 开启。
    fn node_with(caps: Value) -> Value {
        let mut node = json!({
            "BackendState": "Running",
            "CurrentTailnet": {"Name": "example.com", "MagicDNSSuffix": "tail1234.ts.net", "MagicDNSEnabled": true},
            "Self": {"DNSName": "desk.tail1234.ts.net.", "Online": true},
        });
        if !caps.is_null() {
            node["Self"]["CapMap"] = caps;
        }
        node
    }

    #[test]
    fn capmap_with_full_url_keys_is_complete() {
        // ① 完整 URL 键
        let node = node_with(json!({
            "https://tailscale.com/cap/funnel": null,
            "https://tailscale.com/cap/https": null,
            "https://tailscale.com/cap/funnel-ports?ports=443,8443,10000": null,
        }));
        let diag = diagnose_funnel(&node, None);
        assert_eq!(diag.signed_in, Some(true));
        assert_eq!(diag.node_online, Some(true));
        assert_eq!(diag.funnel_capability, Some(true));
        assert_eq!(diag.https_capability, Some(true));
        assert_eq!(diag.magic_dns, Some(true));
        assert_eq!(diag.magic_dns_suffix.as_deref(), Some("tail1234.ts.net"));
        assert_eq!(diag.allowed_ports, vec![443, 8443, 10000]);
        assert_eq!(diag.node_funnel_allowed, None);
        assert!(diag.missing.is_empty());
        assert!(diag.capabilities_confirmed());
    }

    #[test]
    fn capmap_with_short_keys_matches_real_device() {
        // ② 1.104.7 实机：funnel / https 为短名，端口为完整 URL；大小写不敏感。
        let node = node_with(json!({
            "funnel": null,
            "HTTPS": [],
            "https://tailscale.com/cap/funnel-ports?ports=443,8443,10000": null,
            "https://tailscale.com/cap/file-sharing": null,
        }));
        let diag = diagnose_funnel(&node, None);
        assert_eq!(diag.funnel_capability, Some(true));
        assert_eq!(diag.https_capability, Some(true));
        assert_eq!(diag.allowed_ports, vec![443, 8443, 10000]);
        assert!(diag.missing.is_empty());
        assert_eq!(diag.capability_keys.len(), 4);
        // 短名 funnel-ports 也接受；旧版 Capabilities 数组同样读取。
        let mut legacy = node_with(Value::Null);
        legacy["Self"]["Capabilities"] = json!(["funnel", "https", "funnel-ports?ports=443"]);
        let diag = diagnose_funnel(&legacy, None);
        assert_eq!(diag.allowed_ports, vec![443]);
        assert!(diag.missing.is_empty());
    }

    #[test]
    fn capmap_without_funnel_and_https_reports_both() {
        // ③ 问题报告中的状态：ACL nodeAttrs 与 HTTPS 证书同时缺失。
        let node = node_with(json!({"https://tailscale.com/cap/file-sharing": null}));
        let serve = json!({});
        let diag = diagnose_funnel(&node, Some(&serve));
        assert_eq!(diag.funnel_capability, Some(false));
        assert_eq!(diag.https_capability, Some(false));
        assert_eq!(diag.missing, vec![AclMissing, HttpsMissing]);
        // ACL 缺失时不先把用户送去节点授权页，也不重复报端口。
        let serve_only = json!({"Web":{"desk.tail1234.ts.net:443":{"Handlers":{"/":{"Proxy":"http://127.0.0.1:18790"}}}}});
        let diag = diagnose_funnel(&node, Some(&serve_only));
        assert_eq!(diag.node_funnel_allowed, Some(false));
        assert_eq!(diag.missing, vec![AclMissing, HttpsMissing]);
        // MagicDNS 关闭时一并列出，顺序固定。
        let mut no_dns = node.clone();
        no_dns["CurrentTailnet"]["MagicDNSEnabled"] = json!(false);
        assert_eq!(
            diagnose_funnel(&no_dns, None).missing,
            vec![AclMissing, HttpsMissing, MagicDnsDisabled]
        );
    }

    #[test]
    fn funnel_ports_without_443_is_reported() {
        // ④ funnel-ports 不含 443
        let node = node_with(json!({
            "funnel": null,
            "https": null,
            "https://tailscale.com/cap/funnel-ports?ports=8443,10000": null,
        }));
        let diag = diagnose_funnel(&node, None);
        assert_eq!(diag.allowed_ports, vec![8443, 10000]);
        assert_eq!(diag.missing, vec![PortNotAllowed]);
        // 完全没有 funnel-ports 键同样视为未允许 443。
        let node = node_with(json!({"funnel": null, "https": null}));
        assert_eq!(diagnose_funnel(&node, None).missing, vec![PortNotAllowed]);
    }

    #[test]
    fn missing_self_means_not_signed_in() {
        // ⑤ 没有 Self
        let node = json!({"BackendState": "NeedsLogin"});
        let diag = diagnose_funnel(&node, None);
        assert_eq!(diag.signed_in, Some(false));
        assert_eq!(diag.missing, vec![NotSignedIn]);
        let node = json!({"BackendState": "Running"});
        assert_eq!(diagnose_funnel(&node, None).missing, vec![NotSignedIn]);
        // 连 BackendState 都没有的空对象也算未登录；非对象则完全未知。
        assert_eq!(diagnose_funnel(&json!({}), None).missing, vec![NotSignedIn]);
        let unknown = diagnose_funnel(&Value::Null, None);
        assert_eq!(unknown.signed_in, None);
        assert!(unknown.missing.is_empty());
    }

    #[test]
    fn stopped_backend_means_not_signed_in() {
        // ⑥ BackendState: "Stopped"（tailscale down 之后）：其余条件不作判断。
        let mut node = node_with(json!({"https://tailscale.com/cap/file-sharing": null}));
        node["BackendState"] = json!("Stopped");
        node["Self"]["Online"] = json!(false);
        let diag = diagnose_funnel(&node, None);
        assert_eq!(diag.signed_in, Some(false));
        assert_eq!(diag.funnel_capability, None);
        assert_eq!(diag.node_online, None);
        assert_eq!(diag.missing, vec![NotSignedIn]);
    }

    #[test]
    fn absent_capmap_leaves_capabilities_unknown() {
        // ⑦ CapMap 字段本身不存在：能力未知，不报 ACL / HTTPS / 端口缺失。
        let node = node_with(Value::Null);
        let diag = diagnose_funnel(&node, None);
        assert_eq!(diag.funnel_capability, None);
        assert_eq!(diag.https_capability, None);
        assert!(diag.allowed_ports.is_empty());
        assert!(diag.missing.is_empty());
        assert!(!diag.capabilities_known());
        // 能力未知但映射存在且 AllowFunnel 未允许：沿用节点授权判定。
        let serve = json!({"Web":{"desk.tail1234.ts.net:443":{"Handlers":{"/":{"Proxy":"http://127.0.0.1:18790"}}}},"AllowFunnel":{"desk.tail1234.ts.net:443":false}});
        assert_eq!(
            diagnose_funnel(&node, Some(&serve)).missing,
            vec![NodeConsentRequired]
        );
        // 离线节点
        let mut offline = node.clone();
        offline["Self"]["Online"] = json!(false);
        assert_eq!(diagnose_funnel(&offline, None).missing, vec![NodeOffline]);
    }

    #[test]
    fn node_consent_is_reported_only_when_capabilities_exist() {
        let node = node_with(json!({
            "funnel": null,
            "https": null,
            "https://tailscale.com/cap/funnel-ports?ports=443": null,
        }));
        let pending = json!({"Web":{"desk.tail1234.ts.net:443":{"Handlers":{"/":{"Proxy":"http://127.0.0.1:18790"}}}},"AllowFunnel":{"desk.tail1234.ts.net:443":false}});
        let diag = diagnose_funnel(&node, Some(&pending));
        assert_eq!(diag.node_funnel_allowed, Some(false));
        assert_eq!(diag.missing, vec![NodeConsentRequired]);
        let allowed = json!({"AllowFunnel":{"desk.tail1234.ts.net:443":true}});
        let diag = diagnose_funnel(&node, Some(&allowed));
        assert_eq!(diag.node_funnel_allowed, Some(true));
        assert!(diag.missing.is_empty());
    }

    #[test]
    fn diagnostics_serialize_with_snake_case_prerequisites() {
        let node = node_with(json!({}));
        let value = serde_json::to_value(diagnose_funnel(&node, None)).unwrap();
        assert_eq!(value["missing"], json!(["acl_missing", "https_missing"]));
        // 调试用的原始键不发送给界面。
        assert!(value.get("capability_keys").is_none());
        let value = serde_json::to_value([
            NotSignedIn,
            NodeOffline,
            MagicDnsDisabled,
            PortNotAllowed,
            NodeConsentRequired,
        ])
        .unwrap();
        assert_eq!(
            value,
            json!([
                "not_signed_in",
                "node_offline",
                "magic_dns_disabled",
                "port_not_allowed",
                "node_consent_required"
            ])
        );
    }

    #[test]
    fn capability_keys_parse_short_and_full_forms() {
        assert_eq!(parse_capability("funnel"), Some(Capability::Funnel));
        assert_eq!(
            parse_capability("https://tailscale.com/cap/funnel"),
            Some(Capability::Funnel)
        );
        assert_eq!(parse_capability("HTTPS"), Some(Capability::Https));
        assert_eq!(
            parse_capability("https://tailscale.com/cap/https"),
            Some(Capability::Https)
        );
        assert_eq!(
            parse_capability("https://tailscale.com/cap/funnel-ports?ports=443,8443,10000"),
            Some(Capability::FunnelPorts(vec![443, 8443, 10000]))
        );
        assert_eq!(
            parse_capability("funnel-ports?ports=443,abc,70000"),
            Some(Capability::FunnelPorts(vec![443]))
        );
        assert_eq!(
            parse_capability("https://tailscale.com/cap/file-sharing"),
            None
        );
        assert_eq!(parse_capability("https://example.com/cap/funnel"), None);
        assert_eq!(parse_capability("funnelx"), None);
    }

    /// 去掉 HuJSON 里数组 / 对象结尾前的尾随逗号，交给严格 JSON 解析器检查结构。
    fn strip_trailing_commas(text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let chars: Vec<char> = text.chars().collect();
        for (index, c) in chars.iter().enumerate() {
            if *c == ',' {
                let next = chars[index + 1..].iter().find(|c| !c.is_whitespace());
                // 结尾括号用转义写出，避免 scripts/check-messages.mjs 的括号计数失衡。
                if matches!(next, Some('\u{5d}') | Some('\u{7d}')) {
                    continue;
                }
            }
            out.push(*c);
        }
        out
    }

    #[test]
    fn node_attrs_snippet_matches_docs_and_lands_at_top_level() {
        // Windows 检出可能把文件换成 CRLF：比较前统一成 LF，与平台无关。
        let lf = |text: &str| text.replace("\r\n", "\n");
        let documented = "\"nodeAttrs\": [\n\t{\n\t\t\"target\": [\"autogroup:member\"],\n\t\t\"attr\":   [\"funnel\"],\n\t},\n],";
        let snippet = lf(FUNNEL_NODE_ATTRS_SNIPPET);
        assert_eq!(snippet.trim_end(), lf(documented));
        // 四份 README 的排障章节使用同一段文本。
        for (name, readme) in [
            ("README.md", include_str!("../../../README.md")),
            ("README.en.md", include_str!("../../../README.en.md")),
            ("README.zh-CN.md", include_str!("../../../README.zh-CN.md")),
            ("README.ja.md", include_str!("../../../README.ja.md")),
        ] {
            assert!(lf(readme).contains(&lf(documented)), "{name}");
        }
        // 粘到策略文件 grants 后面：nodeAttrs 应位于最外层。
        let policy = format!(
            "{{\n\"grants\": [\n\t{{\"src\": [\"*\"], \"dst\": [\"*\"], \"ip\": [\"*\"]}},\n],\n{}\n}}",
            snippet.trim_end()
        );
        let parsed: Value = serde_json::from_str(&strip_trailing_commas(&policy)).unwrap();
        assert_eq!(
            parsed["nodeAttrs"],
            json!([{"target": ["autogroup:member"], "attr": ["funnel"]}])
        );
        assert!(parsed["grants"].is_array());
    }

    #[test]
    fn acl_editor_link_is_allowed_but_other_admin_pages_are_not() {
        assert_eq!(ACLS_ADMIN_URL, "https://login.tailscale.com/admin/acls");
        assert_eq!(
            normalize_funnel_url("https://login.tailscale.com/admin/acls").as_deref(),
            Some(ACLS_ADMIN_URL)
        );
        assert_eq!(
            normalize_funnel_url("https://console.tailscale.com/admin/acls").as_deref(),
            Some(ACLS_ADMIN_URL)
        );
        for rejected in [
            "https://login.tailscale.com/admin/acls/../users",
            "https://login.tailscale.com/admin/acls/file",
            "https://login.tailscale.com/admin/users",
            "https://login.tailscale.com/admin/settings/keys",
            "http://login.tailscale.com/admin/acls",
            "https://example.com/admin/acls",
            "https://user@login.tailscale.com/admin/acls",
        ] {
            assert_ne!(
                normalize_funnel_url(rejected).as_deref(),
                Some(ACLS_ADMIN_URL),
                "{rejected}"
            );
        }
        assert_eq!(
            normalize_funnel_url("https://login.tailscale.com/admin/users"),
            None
        );
    }

    #[test]
    fn certificate_wait_is_not_an_authorization_failure() {
        let waiting = "Waiting for Tailscale to provision a TLS certificate for desk.tail1234.ts.net...\nThis may take up to a minute.";
        assert!(cert_wait_seen(waiting));
        assert!(!needs_funnel_authorization(waiting));
        assert!(!funnel_prompt_seen(waiting));
        assert!(cert_wait_seen("obtaining certificate via ACME"));
        // 证书提示与 Funnel 未启用同时出现时仍按授权问题处理。
        let both = "Funnel is not enabled on your tailnet.\nWaiting for certificate...";
        assert!(needs_funnel_authorization(both));
        // HTTPS 证书未启用不是“等待签发”。
        assert!(!cert_wait_seen(
            "Funnel not available; HTTPS must be enabled."
        ));
        assert!(needs_funnel_authorization(
            "Funnel not available; HTTPS must be enabled."
        ));
    }

    #[test]
    fn block_notes_follow_the_first_missing_prerequisite() {
        let diag = FunnelDiagnostics {
            missing: vec![AclMissing, HttpsMissing],
            ..Default::default()
        };
        let observed = TunnelObservation::funnel_authorization(None, Some(diag.clone()));
        assert_eq!(
            observed.note,
            "Funnel 前置条件未满足：请按清单在 Tailscale 管理台完成设置"
        );
        assert_eq!(observed.funnel_diagnostics, Some(diag));
        let consent = FunnelDiagnostics {
            missing: vec![NodeConsentRequired],
            ..Default::default()
        };
        assert_eq!(
            TunnelObservation::funnel_authorization(None, Some(consent)).note,
            "Funnel 未启用：请在 Tailscale 管理台启用 Funnel，或改用测试连接"
        );
        assert_eq!(funnel_block_note(NotSignedIn), "Tailscale 未登录或未运行");
        assert_eq!(funnel_block_note(NodeOffline), "Tailscale 节点未在线");
        assert_eq!(
            TunnelObservation::funnel_authorization(None, None).note,
            "Funnel 未启用：需要在 Tailscale 管理台启用 Funnel"
        );
    }

    #[test]
    fn funnel_authorization_observation_carries_action_link() {
        let observed =
            TunnelObservation::funnel_authorization(Some(FUNNEL_ADMIN_URL.to_owned()), None);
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
