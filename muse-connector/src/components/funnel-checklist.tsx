import { useLanguage } from "@/lib/i18n";
import { useState, type ReactNode } from "react";
import { Check, Copy, ExternalLink, RefreshCw, X } from "lucide-react";
import { Button } from "@/components/ui/button";
import type { FunnelDiagnostics, FunnelPrerequisite } from "@/lib/use-bridge";
import nodeAttrsSnippet from "@/lib/tailscale-funnel-node-attrs.hujson?raw";

/** 管理台 DNS 页：HTTPS Certificates 与 MagicDNS 开关都在这里（后端校验后打开）。 */
const DNS_ADMIN_URL = "https://login.tailscale.com/admin/dns";
/** 复制到策略文件里的 `nodeAttrs` 片段，与 README 及 Rust 测试共用同一个文件。 */
const NODE_ATTRS_SNIPPET = nodeAttrsSnippet.trimEnd();

type RowState = "ok" | "missing" | "unknown";

type ChecklistProps = {
  diagnostics: FunnelDiagnostics;
  /** 节点级授权链接（`/f/funnel?node=…`），仅在缺少节点授权时使用。 */
  actionUrl: string | null;
  busy: boolean;
  probing: boolean;
  onProbe: () => void;
  onOpenSetup: (tool: string) => void;
  onOpenFunnel: (url: string | null) => void;
};

/** 已知仍缺少的设置用 ✗，已确认满足的用 ✓；CLI 没给出的字段不显示。 */
function rowState(diagnostics: FunnelDiagnostics, item: FunnelPrerequisite): RowState {
  if (diagnostics.missing.includes(item)) return "missing";
  const known: Record<FunnelPrerequisite, boolean | null> = {
    not_signed_in: diagnostics.signed_in,
    node_offline: diagnostics.node_online,
    acl_missing: diagnostics.funnel_capability,
    https_missing: diagnostics.https_capability,
    magic_dns_disabled: diagnostics.magic_dns,
    port_not_allowed: diagnostics.funnel_capability === true ? diagnostics.allowed_ports.includes(443) : null,
    node_consent_required: diagnostics.node_funnel_allowed,
  };
  return known[item] === true ? "ok" : "unknown";
}

const order: FunnelPrerequisite[] = [
  "not_signed_in", "node_offline", "acl_missing", "https_missing",
  "magic_dns_disabled", "port_not_allowed", "node_consent_required",
];

/** 初始设置 2/4：按 `CapMap` 诊断逐项列出 Funnel 前置条件与各自的处理入口。 */
export default function FunnelChecklist({ diagnostics, actionUrl, busy, probing, onProbe, onOpenSetup, onOpenFunnel }: ChecklistProps) {
  const { t } = useLanguage();
  const [copied, setCopied] = useState<boolean | null>(null);
  const copySnippet = async () => {
    try {
      await navigator.clipboard.writeText(NODE_ATTRS_SNIPPET);
      setCopied(true);
    } catch {
      setCopied(false);
    }
  };
  const openDns = () => onOpenFunnel(DNS_ADMIN_URL);
  const rows: Record<FunnelPrerequisite, { label: string; cause: string; detail?: ReactNode }> = {
    not_signed_in: {
      label: t("已登录 Tailscale"),
      cause: t("Tailscale 未登录或未运行。请在托盘登录并保持连接。"),
      detail: <Button size="sm" variant="outline" disabled={busy} onClick={() => onOpenSetup("tailscale_login")}>
        {t("Windows 登录说明")}<ExternalLink data-icon="inline-end" />
      </Button>,
    },
    node_offline: {
      label: t("此设备在线"),
      cause: t("此设备没有连上 tailnet。检查网络后在托盘重新连接。"),
    },
    acl_missing: {
      label: t("策略文件允许 Funnel（nodeAttrs）"),
      cause: t("策略文件缺少 funnel 节点属性。在 Access controls 的 JSON editor 里把下面这段加到最外层（例如 grants 后面）并保存。"),
      detail: <>
        <div className="flex flex-wrap gap-2">
          <Button size="sm" variant="outline" disabled={busy} onClick={() => onOpenSetup("tailscale_acls")}>
            <ExternalLink data-icon="inline-start" />{t("打开策略 JSON 编辑器")}
          </Button>
          <Button size="sm" variant="ghost" onClick={() => void copySnippet()}>
            <Copy data-icon="inline-start" />{copied ? t("已复制") : t("复制片段")}
          </Button>
        </div>
        <pre aria-label={t("nodeAttrs 片段")} className="select-text overflow-x-auto rounded-md border border-input bg-surface-field p-2 font-mono text-caption text-foreground [tab-size:2]">{NODE_ATTRS_SNIPPET}</pre>
        {copied === false ? <p role="status">{t("复制失败，请手动选择上面的片段。")}</p> : null}
        <p>{t("策略文件是 HuJSON 格式，末尾的逗号可以保留。")}</p>
      </>,
    },
    https_missing: {
      label: t("HTTPS 证书已启用"),
      cause: t("tailnet 的 HTTPS 证书未启用。"),
      detail: <>
        <p className="font-mono text-foreground">Network → DNS → HTTPS Certificates → Enable HTTPS</p>
        <Button className="self-start" size="sm" variant="outline" disabled={busy} onClick={openDns}>
          <ExternalLink data-icon="inline-start" />{t("打开 DNS 设置")}
        </Button>
      </>,
    },
    magic_dns_disabled: {
      label: t("MagicDNS 已开启"),
      cause: t("需要在 DNS 设置里开启 MagicDNS。"),
      detail: <Button className="self-start" size="sm" variant="outline" disabled={busy} onClick={openDns}>
        <ExternalLink data-icon="inline-start" />{t("打开 DNS 设置")}
      </Button>,
    },
    port_not_allowed: {
      label: t("Funnel 允许 443 端口"),
      cause: t("策略文件给这台设备的 Funnel 端口（ports）需要包含 443。"),
    },
    node_consent_required: {
      label: t("此设备已获准使用 Funnel"),
      cause: t("前面的设置都已就绪，只差允许这台设备使用 Funnel。"),
      detail: <>
        <Button className="self-start" size="sm" variant="outline" disabled={busy} onClick={() => onOpenFunnel(actionUrl)}>
          <ExternalLink data-icon="inline-start" />{t("打开节点授权页")}
        </Button>
        {actionUrl ? <p className="break-all">{actionUrl}</p> : null}
      </>,
    },
  };
  const visible = order.map(item => ({ item, state: rowState(diagnostics, item) })).filter(row => row.state !== "unknown");
  const ready = diagnostics.missing.length === 0;

  return <div className="flex flex-col gap-2 rounded-lg border border-input p-3">
    <p className="font-medium text-foreground">{t("Funnel 准备情况")}</p>
    <p>{ready ? t("Funnel 前置条件已全部满足。请按“重试开启连接”。") : t("Tailscale Funnel 还差标 ✗ 的设置。按顺序处理后点“再次检查”。")}</p>
    <ul className="flex flex-col gap-2">
      {visible.map(({ item, state }) => {
        const row = rows[item];
        const missing = state === "missing";
        return <li key={item} className="flex gap-2">
          {missing
            ? <X className="mt-0.5 size-4 shrink-0 text-status-warning" role="img" aria-label={t("需要处理")} />
            : <Check className="mt-0.5 size-4 shrink-0 text-status-success" role="img" aria-label={t("已满足")} />}
          <div className="flex min-w-0 flex-1 flex-col gap-1.5">
            <span className={missing ? "text-foreground" : undefined}>{row.label}</span>
            {missing ? <>
              <span>{row.cause}</span>
              {row.detail}
            </> : null}
          </div>
        </li>;
      })}
    </ul>
    <ul className="flex list-disc flex-col gap-1 pl-4">
      <li>{t("改了策略后，本机可能不会马上生效。必要时请自己在终端运行 tailscale down，再运行 tailscale up（连接会短暂中断，PickleLink 不会自动执行）。")}</li>
      <li>{t("第一次连接要签发 HTTPS 证书，可能需要几十秒。")}</li>
      <li>{t("Funnel 域名的 DNS 生效最多需要 10 分钟。")}</li>
    </ul>
    <Button className="self-start" size="sm" variant="ghost" disabled={busy || probing} onClick={onProbe}>
      <RefreshCw data-icon="inline-start" />{probing ? t("正在检测…") : t("再次检查")}
    </Button>
  </div>;
}
