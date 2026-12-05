import type { Snapshot } from "@/lib/use-bridge";

export type SetupVerification = { scope: string; alias: string; address: string; read: boolean };

export function setupStorageKey(snapshot: Pick<Snapshot, "profile" | "home">) {
  return `muse-connector:setup:${snapshot.profile}:${snapshot.home}`;
}

export function readSetupVerification(key: string): SetupVerification | null {
  try {
    const stored = JSON.parse(localStorage.getItem(`${key}:verification`) ?? "null");
    if (typeof stored?.scope === "string" && typeof stored.alias === "string" && typeof stored.address === "string" && typeof stored.read === "boolean") {
      return stored;
    }
  } catch {
    // 损坏或不可用的前端记录不影响连接配置。
  }
  return null;
}

export function saveSetupVerification(key: string, value: SetupVerification | null) {
  try {
    if (value) localStorage.setItem(`${key}:verification`, JSON.stringify(value));
    else localStorage.removeItem(`${key}:verification`);
  } catch {
    // 浏览器存储不可用时，保留本次会话内的结果。
  }
}

export function providerToolAvailable(snapshot: Snapshot) {
  return snapshot.desktop.provider.kind === "tailscale"
    ? snapshot.dependencies.tailscale : snapshot.dependencies.cloudflared;
}

/** 测试隧道每次都拿到新地址，需要提醒用户把新地址重新告诉 Pickle。 */
export function providerAddressIsTemporary(kind: Snapshot["desktop"]["provider"]["kind"]) {
  return kind === "cloudflare_quick";
}

export function publicAddress(snapshot: Snapshot) {
  const { api_up, funnel_up, url } = snapshot.status;
  if (snapshot.profile === "development" || !api_up || !funnel_up || !url) return null;
  try {
    const address = new URL(url);
    if (address.protocol === "https:" && !address.username && !address.password
      && address.pathname === "/" && !address.search && !address.hash) return address.origin;
  } catch {
    // 地址解析失败时等待连接器报告有效入口。
  }
  return null;
}

/**
 * 公网入口已在本机确认：本地文件服务健康，且隧道映射（Tailscale Funnel 的
 * AllowFunnel + 443 转发）指向本机端口。
 *
 * 家用路由器的 hairpin NAT 限制会让「本机回连自己的公网地址」失败，而外部访问
 * 完全正常，所以首次配置以这个本机确认为准，不拿自测外链当门槛。
 */
export function publicEntryReady(snapshot: Snapshot) {
  return publicAddress(snapshot) !== null && snapshot.status.entry_ready !== false;
}

/** 真正经隧道进来的已鉴权请求数；大于 0 表示外部客户端（如 Pickle）已经接入。 */
export function publicEntryRequests(snapshot: Snapshot) {
  return snapshot.stats.public_entry?.requests ?? 0;
}

export function setupRootTarget(alias: string) {
  return `setup-root-${encodeURIComponent(alias)}`;
}
