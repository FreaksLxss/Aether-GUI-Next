import { z } from "zod";
import type { ConnectionProfile } from "@/types/connection";
import { defaultConnectionProfile, supportsFirewallMark } from "./profile-defaults";


export const hostPortRegex = /^\S+:\d+$/;
export const hostRegex = /^\S+$/;

function isValidOctet(s: string): boolean {
  if (!/^\d+$/.test(s)) return false;
  const n = Number(s);
  return n >= 0 && n <= 255 && String(n) === s;
}

export function isValidIPv4(host: string): boolean {
  const parts = host.split(".");
  if (parts.length !== 4) return false;
  return parts.every(isValidOctet);
}

export function isValidPort(p: string): boolean {
  if (!/^\d+$/.test(p)) return false;
  const n = Number(p);
  return n >= 1 && n <= 65535;
}

function hostHasSpaces(s: string): boolean {
  return /\s/.test(s);
}

function canonicalIp(host: string): string | null {
  if (isValidIPv4(host)) return host;
  if (!host.startsWith("[") || !host.endsWith("]") || !host.includes(":")) return null;
  if (!/^\[[0-9a-fA-F:.]+\]$/.test(host)) return null;
  if (host.includes(".") && !isValidIPv4(host.slice(host.lastIndexOf(":") + 1, -1))) return null;
  try {
    const ip = new URL(`http://${host}/`).hostname;
    const mapped = ip.match(/^\[::ffff:([0-9a-f]+):([0-9a-f]+)\]$/);
    if (mapped) {
      const high = parseInt(mapped[1], 16), low = parseInt(mapped[2], 16);
      return `${high >> 8}.${high & 255}.${low >> 8}.${low & 255}`;
    }
    return ip;
  } catch { return null; }
}

export function numericSocket(value: string): { ip: string; port: number } | null {
  const v = value.trim();
  const match = v.match(/^(\[[^\]]+\]|[^:]+):(\d+)$/);
  if (!match || !isValidPort(match[2])) return null;
  const ip = canonicalIp(match[1]);
  return ip ? { ip, port: Number(match[2]) } : null;
}

function validPeers(value: string | null, allowAuto: boolean): boolean {
  const v = value?.trim();
  if (!v || (allowAuto && v.toLowerCase() === "auto")) return true;
  const entries = v.split(",").map(numericSocket);
  return entries.length <= 2 && entries.every((e) => e !== null)
    && new Set(entries.map((e) => e?.ip)).size === entries.length;
}

const socketMessage = "Use numeric IP:port (bracket IPv6), port 1–65535";
export const bindAddressSchema = z.string().refine((v) => numericSocket(v) !== null, socketMessage);
export const httpProxyAddressSchema = z.string().nullable().refine(
  (v) => !v?.trim() || numericSocket(v) !== null, socketMessage,
);

export const upstreamSchema = z
  .string()
  .nullable()
  .refine(
    (v) => {
      if (v == null || v === "") return true;
      if (hostHasSpaces(v)) return false;
      let rest = v;
      const schemeMatch = rest.match(/^(socks5h?:\/\/|https?:\/\/)/i);
      if (schemeMatch) rest = rest.slice(schemeMatch[0].length);
      const atIdx = rest.lastIndexOf("@");
      if (atIdx !== -1) rest = rest.slice(atIdx + 1);
      if (!rest) return false;
      if (rest.startsWith("[")) {
        const close = rest.indexOf("]");
        if (close === -1) return false;
        const portPart = rest.slice(close + 1);
        if (portPart && !/^:\d+$/.test(portPart)) return false;
        if (portPart && !isValidPort(portPart.slice(1))) return false;
        return true;
      }
      const colon = rest.lastIndexOf(":");
      if (colon !== -1) {
        const host = rest.slice(0, colon);
        const port = rest.slice(colon + 1);
        if (!host) return false;
        if (!isValidPort(port)) return false;
      } else {
        if (!rest) return false;
      }
      return true;
    },
    { message: "Invalid upstream proxy" },
  );

export const wiwPeersSchema = z.string().nullable().refine(
  (v) => validPeers(v, false),
  "Provide one or two numeric IP:port endpoints with different IP addresses",
);

export const dnsServersSchema = z
  .string()
  .nullable()
  .refine(
    (v) => {
      if (v == null || v === "") return true;
      const tokens = v.split(",").map((s) => s.trim());
      for (const t of tokens) {
        if (t === "") continue;
        if (hostHasSpaces(t)) return false;
      }
      return true;
    },
    { message: "DNS entries must not contain spaces" },
  );

export const routeRuleSchema = z
  .string()
  .min(1, "Rule must not be empty")
  .refine((v) => !/\s/.test(v), {
    message: "Rules can't contain spaces — separate entries with commas or new lines.",
  });

export const ztTeamSchema = z
  .string()
  .nullable()
  .refine(
    (v) => {
      if (v == null || v === "") return true;
      return !hostHasSpaces(v);
    },
    { message: "Team name must not contain spaces" },
  );

export const mimPeersSchema = z.string().nullable().refine(
  (v) => validPeers(v, true),
  "Use 'auto' or one or two numeric IP:port endpoints with different IP addresses",
);

export const fwMarkSchema = z
  .string()
  .nullable()
  .refine(
    (v) => {
      if (v == null || v === "") return true;
      const t = v.trim();
      if (/^0x[0-9a-f]+$/i.test(t)) {
        try { const n = parseInt(t.slice(2), 16); return n >= 0 && n <= 0xffffffff; } catch { return false; }
      }
      if (!/^\d+$/.test(t)) return false;
      const n = Number(t);
      return Number.isInteger(n) && n >= 0 && n <= 4294967295;
    },
    { message: "Mark must be 0..4294967295 or 0x hex" },
  );

export const engineTorBindSchema = httpProxyAddressSchema;

export const countrySchema = z
  .string()
  .nullable()
  .refine(
    (v) => {
      if (v == null || v === "") return true;
      return /^[A-Za-z]{2}$/.test(v.trim());
    },
    { message: "Country must be 2-letter code" },
  );


export function validateBindAddress(v: string): string | null {
  const res = bindAddressSchema.safeParse(v);
  if (res.success) return null;
  return res.error.issues[0]?.message ?? "Invalid bind address";
}

export function validateUpstream(v: string | null): string | null {
  const res = upstreamSchema.safeParse(v);
  if (res.success) return null;
  return res.error.issues[0]?.message ?? "Invalid upstream proxy";
}

export function validateWiwPeers(v: string | null): string | null {
  const res = wiwPeersSchema.safeParse(v);
  if (res.success) return null;
  return res.error.issues[0]?.message ?? "Invalid WARP-in-WARP peers";
}

export function validateDnsServers(v: string | null): string | null {
  const res = dnsServersSchema.safeParse(v);
  if (res.success) return null;
  return res.error.issues[0]?.message ?? "Invalid DNS servers";
}

export function validateHttpProxyAddress(v: string | null): string | null {
  const res = httpProxyAddressSchema.safeParse(v);
  if (res.success) return null;
  return res.error.issues[0]?.message ?? "Invalid HTTP proxy address";
}

export function validateRouteRules(rules: string[]): string | null {
  for (const r of rules) {
    const res = routeRuleSchema.safeParse(r);
    if (!res.success) return res.error.issues[0]?.message ?? `"${r}" is invalid`;
  }
  return null;
}

export function validateZtTeam(v: string | null): string | null {
  const res = ztTeamSchema.safeParse(v);
  if (res.success) return null;
  return res.error.issues[0]?.message ?? "Invalid team name";
}

export function validateRouteSniffMs(v: number | null): string | null {
  if (v == null) return null;
  if (!Number.isInteger(v)) return "Must be an integer";
  if (v < 0) return "Must be ≥ 0";
  if (v > 10000) return "Must be ≤ 10000";
  return null;
}

export function validateMimPeers(v: string | null): string | null {
  const res = mimPeersSchema.safeParse(v);
  if (res.success) return null;
  return res.error.issues[0]?.message ?? "Invalid MiM peers";
}
export function validateFwMark(v: string | null): string | null {
  const res = fwMarkSchema.safeParse(v);
  if (res.success) return null;
  return res.error.issues[0]?.message ?? "Invalid mark";
}
export function validateEngineTorBind(v: string | null): string | null {
  const res = engineTorBindSchema.safeParse(v);
  if (res.success) return null;
  return res.error.issues[0]?.message ?? "Invalid Tor bind address";
}
export function validateCountry(v: string | null): string | null {
  const res = countrySchema.safeParse(v);
  if (res.success) return null;
  return res.error.issues[0]?.message ?? "Invalid country";
}

export function isDomainName(value: string): boolean {
  const name = value.endsWith(".") ? value.slice(0, -1) : value;
  if (!name || name.length > 253) return false;
  if (canonicalIp(name) !== null || canonicalIp(`[${name}]`) !== null) return false;
  if (/^\d+(\.\d+){3}$/.test(name)) return false;
  return name.split(".").every((label) =>
    label.length > 0 && label.length <= 63 && /^[A-Za-z0-9_-]+$/.test(label));
}

function hostPortOk(value: string, requirePort: boolean): boolean {
  const v = value.trim();
  if (!v) return !requirePort;
  if (v.startsWith("[")) {
    const close = v.indexOf("]");
    if (close === -1) return false;
    if (canonicalIp(v.slice(0, close + 1)) === null) return false;
    const rest = v.slice(close + 1);
    if (!rest) return !requirePort;
    return /^:\d+$/.test(rest) && isValidPort(rest.slice(1));
  }
  const colon = v.lastIndexOf(":");
  if (colon !== -1) {
    const host = v.slice(0, colon);
    const port = v.slice(colon + 1);
    if (host.includes(":")) return false;
    if (!(isDomainName(host) || isValidIPv4(host))) return false;
    return isValidPort(port);
  }
  return !requirePort && (isDomainName(v) || isValidIPv4(v));
}

function proxyUrlOk(value: string): boolean {
  const v = value.trim();
  if (!v || /\s/.test(v)) return false;
  let rest = v;
  const scheme = v.match(/^(socks5h?:\/\/|https?:\/\/)/i);
  if (scheme) {
    if (/^https:\/\//i.test(scheme[0])) return false;
    rest = v.slice(scheme[0].length);
  } else if (v.includes("://")) {
    return false;
  }
  const at = rest.lastIndexOf("@");
  if (at !== -1) rest = rest.slice(at + 1);
  return hostPortOk(rest, true);
}

export function validateMasqueSni(v: string | null): string | null {
  const t = v?.trim();
  if (!t || t.toLowerCase() === "auto") return null;
  const entries = t.split(",").map((s) => s.trim());
  if (entries.some((e) => !e || e.toLowerCase() === "auto" || !isDomainName(e))) {
    return "Use auto, one domain name, or a comma list of domain names";
  }
  return null;
}

export function validateNat64(v: string | null): string | null {
  const t = v?.trim();
  if (!t || t.toLowerCase() === "auto" || t.toLowerCase() === "off") return null;
  const ok = t.split(",").every((raw) => {
    const item = raw.trim();
    if (/^[A-Za-z]{2}$/.test(item)) return ["NL", "GB", "FI", "US"].includes(item.toUpperCase());
    const slash = item.indexOf("/");
    if (slash === -1) return false;
    const addr = item.slice(0, slash).replace(/^\[|\]$/g, "");
    return item.slice(slash + 1).trim() === "96" && canonicalIp(`[${addr}]`) !== null;
  });
  return ok ? null : "Use auto, off, NL/GB/FI/US countries, or IPv6 /96 prefixes";
}

export function validateEch(v: string | null): string | null {
  const t = v?.trim();
  if (!t || t.toLowerCase() === "auto") return null;
  return /^[A-Za-z0-9+/]+={0,2}$/.test(t) && t.length % 4 === 0
    ? null : "Use auto or a base64 ECHConfigList";
}

export function validateEchDns(v: string | null): string | null {
  const t = v?.trim();
  if (!t) return null;
  const at = t.indexOf("@");
  const base = at === -1 ? t : t.slice(0, at);
  const params = at === -1 ? null : t.slice(at + 1);
  const rest = base.replace(/^(udp|tcp|https):\/\//, "");
  if (rest === base || !rest || /\s/.test(rest)) {
    return "Use udp://ip[:port], tcp://ip[:port], or https://url with optional @address= and @sni=";
  }
  if (params !== null) {
    for (const part of params.split("@")) {
      if (part.startsWith("address=")) {
        if (!part.slice(8)) return "address= needs a value";
      } else if (part.startsWith("sni=")) {
        if (!isDomainName(part.slice(4))) return "sni= needs a domain name";
      } else {
        return "Use @address= and @sni= after the URL";
      }
    }
  }
  return null;
}

export function validateDomainName(v: string | null): string | null {
  const t = v?.trim();
  if (!t) return null;
  return isDomainName(t) ? null : "Use a domain name";
}

export function validateHandshakeVia(v: string | null): string | null {
  const t = v?.trim();
  if (!t) return null;
  if (/^[A-Za-z]{2}$/.test(t)) return null;
  return proxyUrlOk(t)
    ? null : "Use a two-letter region such as DE, or a socks5:// or http:// proxy URL";
}

export function validateFragmentRange(v: string | null): string | null {
  const t = v?.trim();
  if (!t) return null;
  const num = (s: string) => /^\d+$/.test(s.trim()) ? Number(s.trim()) : null;
  const dash = t.indexOf("-");
  if (dash === -1) {
    const n = num(t);
    return n !== null && n > 0 ? null : "Use a number or a range such as 8-16";
  }
  const lo = num(t.slice(0, dash));
  const hi = num(t.slice(dash + 1));
  return lo !== null && hi !== null && lo > 0 && hi >= lo
    ? null : "Use a number or a range such as 8-16";
}

export function validateColonList(v: string | null): string | null {
  const t = v?.trim();
  if (!t) return null;
  return t.split(":").every((part) => part.length > 0 && !/\s/.test(part))
    ? null : "Use colon-separated names with no spaces";
}

export function validateSigalgs(v: string | null): string | null {
  const t = v?.trim();
  if (!t) return null;
  return t.split(":").every((part) => /^[A-Za-z0-9_]+$/.test(part))
    ? null : "Use colon-separated BoringSSL signature algorithm names";
}

export function validateCertCompression(v: string | null): string | null {
  const t = v?.trim();
  if (!t) return null;
  const seen: string[] = [];
  for (const part of t.split(":")) {
    if (!["zlib", "brotli", "zstd"].includes(part) || seen.includes(part)) {
      return "Use zlib, brotli and zstd, each once, separated by :";
    }
    seen.push(part);
  }
  return null;
}

export function validateTrustAnchors(v: string | null): string | null {
  const t = v?.trim();
  if (!t) return null;
  return t.split(":").every((id) => id.length > 0 && id.split(".").every((p) => /^\d+$/.test(p)))
    ? null : "Use colon-separated dotted-decimal IDs such as 11129.9.1";
}

export function validateApiAddress(v: string | null): string | null {
  const t = v?.trim();
  if (!t) return null;
  return hostPortOk(t, false)
    ? null : "Use an IP address or domain name, with or without a port";
}

export function validateServerPadding(v: number | null): string | null {
  if (v === null) return null;
  return Number.isInteger(v) && v >= 0 && v <= 65535
    ? null : "Must be an integer from 0 to 65535";
}

export function validateMtu(v: number | null): string | null {
  if (v === null) return null;
  return Number.isInteger(v) && v >= 576 && v <= 1500
    ? null : "Must be an integer from 576 to 1500";
}

export function validatePort(v: number | null): string | null {
  if (v === null) return null;
  return Number.isInteger(v) && v >= 1 && v <= 65535
    ? null : "Must be an integer from 1 to 65535";
}

export function validateCdnSets(v: string | null): string | null {
  const t = v?.trim();
  if (!t) return null;
  const allowed = ["cloudflare", "fastly", "cloudfront", "psiphon-akamai", "psiphon-bunny",
    "vercel", "github", "curated-fronting", "legacy-android-overrides"];
  const parts = t.split(/[\s,;]+/).filter(Boolean);
  return parts.every((p) => allowed.includes(p.toLowerCase()))
    ? null : "Use cloudflare, fastly, cloudfront, psiphon-akamai, psiphon-bunny, vercel, github, curated-fronting or legacy-android-overrides";
}

export function validateTorCheck(v: string | null): string | null {
  const t = v?.trim();
  if (!t) return null;
  return hostPortOk(t, true) ? null : "Use host:port";
}

export function validateTorLog(v: string | null): string | null {
  const t = v?.trim();
  if (!t) return null;
  return ["info", "debug", "trace"].includes(t) ? null : "Use info, debug or trace";
}

export function validateSocketField(v: string | null): string | null {
  const t = v?.trim();
  if (!t) return null;
  return numericSocket(t) !== null ? null : socketMessage;
}


const profileShape = z
  .object({
    protocol: z.enum(["auto", "masque", "wireguard", "gool"]),
    scan_mode: z.enum(["turbo", "balanced", "thorough", "verified", "ironclad", "stealth"])
      .transform((v) => v === "stealth" ? "verified" as const : v),
    ip_version: z.enum(["v4", "v6", "both"]),
    quick_reconnect: z.boolean(),
    masque_http2: z.boolean(),
    masque_noize: z.enum(["firewall", "gfw", "balanced", "aggressive", "light", "off"]),
    wg_noize: z.enum(["balanced", "aggressive", "firewall", "gfw", "light", "off"]),
    bind_address: z.string(),
    http_proxy_address: z.string().nullable(),
    upstream_proxy: z.string().nullable(),
    wiw_peers: z.string().nullable(),
    log_level: z.enum(["error", "warn", "info", "debug", "trace"]).nullable(),
    perf: z.enum(["low", "medium", "high"]).nullable(),
    capture_mode: z.enum(["proxy", "tun", "both"]),
    dns_mode: z.enum(["forward", "direct"]),
    tun_address: z.string(),
    tun_dns: z.string(),
    dns_servers: z.string().nullable(),
    route_block: z.array(z.string()),
    route_direct: z.array(z.string()),
    route_sniff: z.boolean(),
    route_sniff_ms: z.number().nullable(),
    auto_reprovision: z.boolean(),
    zt_team: z.string().nullable(),
    zt_access_email: z.string().nullable(),
    zt_access_id: z.string().nullable(),
    zt_access_secret: z.string().nullable(),
    zt_access_token: z.string().nullable(),
    zt_gateway: z.boolean(),
    mim: z.boolean(),
    mim_peers: z.string().nullable(),
    quic_v2: z.boolean(),
    fw_mark: z.string().nullable(),
    engine_tor_mode: z.enum(["disabled", "tor", "tor-reverse", "tor-only", "tor_reverse", "tor_only"])
      .transform((v) => v === "tor_reverse" ? "tor-reverse" as const : v === "tor_only" ? "tor-only" as const : v),
    engine_tor_bind: z.string().nullable(),
    engine_tor_dir: z.string().nullable(),
    engine_tor_bridges: z.array(z.string()),
    engine_tor_force_bridges: z.boolean(),
    engine_tor_bridges_file: z.string().nullable(),
    engine_tor_no_bridges: z.boolean(),
    engine_tor_pt: z.string().nullable(),
    engine_tor_pt_dir: z.string().nullable(),
    engine_tor_country: z.string().nullable(),
    engine_tor_direct_secs: z.number().nullable(),
    engine_tor_stall_secs: z.number().nullable(),
    engine_psiphon_mode: z.enum(["disabled", "psiphon", "psiphon-reverse", "psiphon-only", "psiphon_reverse", "psiphon_only"])
      .transform((v) => v === "psiphon_reverse" ? "psiphon-reverse" as const : v === "psiphon_only" ? "psiphon-only" as const : v),
    engine_psiphon_bind: z.string().nullable(),
    psiphon_shape: z.enum(["auto", "cdn", "direct"]),
    psiphon_region: z.string().nullable(),
    engine_tor_relays: z.string().nullable(),
    engine_tor_relay_ports: z.enum(["web", "any"]).nullable(),
    exit_loc: z.string().nullable(),
    exit_loc_secs: z.number().nullable(),
    stats: z.boolean(),
    stats_secs: z.number().nullable(),
    max_clients: z.number().nullable(),
    half_close_secs: z.number().nullable(),
    tcp_keepalive_secs: z.number().nullable(),
    tcp_connect_secs: z.number().nullable(),
    gool_classic: z.boolean(),
    gool_peer: z.string().nullable(),
    nat64: z.string().nullable(),
    peer: z.string().nullable(),
    wg_peer: z.string().nullable(),
    handshake_via: z.string().nullable(),
    opener: z.enum(["auto", "stun", "quic-v2", "off"]).nullable(),
    h2_peer: z.string().nullable(),
    masque_sni: z.string().nullable(),
    ech: z.string().nullable(),
    ech_dns: z.string().nullable(),
    ech_domain: z.string().nullable(),
    fragment: z.boolean(),
    fragment_size: z.string().nullable(),
    fragment_delay: z.string().nullable(),
    no_data_check: z.boolean(),
    validate_secs: z.number().nullable(),
    startup_secs: z.number().nullable(),
    reconnect_secs: z.number().nullable(),
    tls_verify: z.boolean(),
    insecure: z.boolean(),
    tls_ciphers: z.string().nullable(),
    tls13_ciphers: z.string().nullable(),
    tls_groups: z.string().nullable(),
    tls_key_shares: z.string().nullable(),
    disable_grease: z.boolean(),
    enable_grease_sigalgs: z.boolean(),
    tls_sigalgs: z.string().nullable(),
    tls_cert_compression: z.string().nullable(),
    tls_alps: z.enum(["new", "old"]).nullable(),
    tls_trust_anchors: z.string().nullable(),
    tls_server_padding: z.number().nullable(),
    enable_ech_grease: z.boolean(),
    disable_ocsp_stapling: z.boolean(),
    disable_sct: z.boolean(),
    disable_session_ticket: z.boolean(),
    disable_extension_permutation: z.boolean(),
    api_address: z.string().nullable(),
    api_sni: z.string().nullable(),
    api_host: z.string().nullable(),
    config_path: z.string().nullable(),
    wg_config_path: z.string().nullable(),
    masque_config_path: z.string().nullable(),
    routes_file: z.string().nullable(),
    wg_keepalive: z.number().nullable(),
    wg_no_profile_retry: z.boolean(),
    wg_endpoint_cooldown_secs: z.number().nullable(),
    wg_stale_secs: z.number().nullable(),
    h2_keepalive_secs: z.number().nullable(),
    h2_keepalive_timeout_secs: z.number().nullable(),
    ironclad_port: z.number().nullable(),
    masque_mtu: z.number().nullable(),
    engine_tor_http: z.string().nullable(),
    engine_tor_bridge_secs: z.number().nullable(),
    engine_tor_check: z.string().nullable(),
    engine_tor_log: z.string().nullable(),
    engine_psiphon_http: z.string().nullable(),
    psiphon_config: z.string().nullable(),
    psiphon_cdn_ips: z.string().nullable(),
    psiphon_cdn_sni: z.string().nullable(),
    psiphon_cdn_sets: z.string().nullable(),
    psiphon_dir: z.string().nullable(),
    psiphon_bin: z.string().nullable(),
    psiphon_server_entries: z.string().nullable(),
    native_lib_dir: z.string().nullable(),
    psiphon_ready_secs: z.number().nullable(),
  })
  .passthrough();

export const connectionProfileSchema = z.preprocess((value) => {
  if (!value || typeof value !== "object" || Array.isArray(value)) return value;
  const { protocol: _protocol, scan_mode: _scan, ip_version: _ip, ...defaults } = defaultConnectionProfile();
  void _protocol; void _scan; void _ip;
  return { ...defaults, ...value };
}, profileShape);

export function validateUint32(value: number | null): string | null {
  return value === null || (Number.isInteger(value) && value >= 0 && value <= 0xffffffff)
    ? null : "Must be an integer from 0 to 4294967295";
}

function exitLocOk(value: string): boolean {
  if (!value.trim()) return false;
  return value.split(",").every((raw) => /^[A-Za-z]{2}$/.test(raw.trim().replace(/^!/, "")));
}

export function validateActiveProfile(p: ConnectionProfile): string | null {
  const listeners: [string, string][] = [["bind_address", p.bind_address]];
  if (p.http_proxy_address?.trim()) listeners.push(["http_proxy_address", p.http_proxy_address]);
  if (p.engine_tor_mode === "tor" || p.engine_tor_mode === "tor-reverse") {
    listeners.push(["engine_tor_bind", p.engine_tor_bind?.trim() || "127.0.0.1:1820"]);
    if (p.engine_tor_http?.trim()) listeners.push(["engine_tor_http", p.engine_tor_http]);
  }
  if (p.engine_psiphon_mode === "psiphon" || p.engine_psiphon_mode === "psiphon-reverse") {
    listeners.push(["engine_psiphon_bind", p.engine_psiphon_bind?.trim() || "127.0.0.1:1821"]);
    if (p.engine_psiphon_http?.trim()) listeners.push(["engine_psiphon_http", p.engine_psiphon_http]);
  }
  const parsed: { name: string; ip: string; port: number }[] = [];
  for (const [name, value] of listeners) {
    const addr = numericSocket(value);
    if (!addr) return `${name}: ${socketMessage}`;
    for (const other of parsed) {
      const sameFamily = addr.ip.startsWith("[") === other.ip.startsWith("[");
      if (addr.port === other.port && (addr.ip === other.ip
        || addr.ip === "[::]" || other.ip === "[::]"
        || (sameFamily && (addr.ip === "0.0.0.0" || other.ip === "0.0.0.0")))) {
        return `${name} conflicts with ${other.name}; choose separate listener addresses/ports`;
      }
    }
    parsed.push({ name, ...addr });
  }
  const warp = p.engine_tor_mode !== "tor-only" && p.engine_psiphon_mode !== "psiphon-only";
  const masque = p.protocol === "auto" || p.protocol === "masque";
  const needsUdp = p.protocol === "wireguard" || (p.protocol === "gool" && p.gool_classic);
  if (p.engine_tor_mode === "tor-reverse" && needsUdp) {
    return "tor-reverse requires MASQUE (forces HTTP/2, incompatible with WireGuard/gool-classic)";
  }
  if (p.engine_psiphon_mode === "psiphon-reverse" && needsUdp) {
    return "psiphon-reverse requires MASQUE (forces HTTP/2, incompatible with WireGuard/gool-classic)";
  }
  if (p.engine_psiphon_mode === "psiphon-only" && p.engine_tor_mode !== "disabled") {
    return "psiphon-only cannot be combined with engine Tor — both claim the primary listener";
  }
  if (p.engine_tor_mode === "tor-only" && p.engine_psiphon_mode !== "disabled") {
    return "tor-only cannot be combined with engine Psiphon — both claim the primary listener";
  }
  if (p.engine_tor_mode === "tor-reverse" && p.engine_psiphon_mode === "psiphon-reverse") {
    return "tor-reverse and psiphon-reverse cannot both run — each needs MASQUE as its sole outer tunnel";
  }
  const via = p.handshake_via?.trim() ?? "";
  if (via) {
    if (validateHandshakeVia(via)) {
      return "handshake_via: use a two-letter region such as DE, or a socks5:// or http:// proxy URL";
    }
    if (p.masque_http2) {
      return "handshake_via hands an HTTP/3 connection over to this line, so it does not work with HTTP/2";
    }
    if (p.ip_version === "v6") {
      return "handshake_via needs IPv4 gateways, so it does not work with IPv6-only";
    }
    if (!/^[A-Za-z]{2}$/.test(via) && p.upstream_proxy?.trim()) {
      return "handshake_via with a proxy does not combine with an upstream proxy";
    }
    if (needsUdp) {
      return "handshake_via works with MASQUE, gool over MASQUE or MiM, not WireGuard or classic gool";
    }
    if (p.engine_tor_mode === "tor-reverse" || p.engine_psiphon_mode === "psiphon-reverse") {
      return "handshake_via does not work with tor-reverse or psiphon-reverse";
    }
  }
  const fieldChecks: [string, string | null][] = [
    ["wiw_peers", warp && p.protocol === "gool" && p.gool_classic ? validateWiwPeers(p.wiw_peers) : null],
    ["gool_peer", warp && p.protocol === "gool" && !p.gool_classic ? validateSocketField(p.gool_peer) : null],
    ["nat64", warp && p.protocol === "gool" && !p.gool_classic ? validateNat64(p.nat64) : null],
    ["mim_peers", warp && masque && p.mim ? validateMimPeers(p.mim_peers) : null],
    ["peer", validateSocketField(p.peer)],
    ["wg_peer", validateSocketField(p.wg_peer)],
    ["h2_peer", validateSocketField(p.h2_peer)],
    ["masque_sni", validateMasqueSni(p.masque_sni)],
    ["ech", validateEch(p.ech)],
    ["ech_dns", validateEchDns(p.ech_dns)],
    ["ech_domain", validateDomainName(p.ech_domain)],
    ["fragment_size", validateFragmentRange(p.fragment_size)],
    ["fragment_delay", validateFragmentRange(p.fragment_delay)],
    ["api_address", validateApiAddress(p.api_address)],
    ["api_sni", validateDomainName(p.api_sni)],
    ["api_host", validateDomainName(p.api_host)],
    ["tls_ciphers", validateColonList(p.tls_ciphers)],
    ["tls13_ciphers", validateColonList(p.tls13_ciphers)],
    ["tls_groups", validateColonList(p.tls_groups)],
    ["tls_key_shares", validateColonList(p.tls_key_shares)],
    ["tls_sigalgs", validateSigalgs(p.tls_sigalgs)],
    ["tls_cert_compression", validateCertCompression(p.tls_cert_compression)],
    ["tls_trust_anchors", validateTrustAnchors(p.tls_trust_anchors)],
    ["tls_server_padding", validateServerPadding(p.tls_server_padding)],
    ["masque_mtu", validateMtu(p.masque_mtu)],
    ["ironclad_port", validatePort(p.ironclad_port)],
    ["fw_mark", supportsFirewallMark() ? validateFwMark(p.fw_mark) : null],
    ["route_sniff_ms", p.route_sniff ? validateRouteSniffMs(p.route_sniff_ms) : null],
  ];
  if (p.capture_mode !== "proxy") {
    const [ip, prefix, extra] = p.tun_address.split("/");
    const validIp = canonicalIp(ip.includes(":") ? `[${ip}]` : ip);
    if (!validIp || extra !== undefined || !/^\d+$/.test(prefix ?? "") || Number(prefix) > (ip.includes(":") ? 128 : 32)) {
      return "tun_address: use a valid IP/prefix";
    }
    if (!canonicalIp(p.tun_dns.includes(":") ? `[${p.tun_dns}]` : p.tun_dns)) return "tun_dns: invalid IP";
  }
  if (p.engine_tor_mode !== "disabled") {
    const manual = p.engine_tor_bridges.some((s) => s.trim()) || !!p.engine_tor_bridges_file?.trim();
    if ((p.engine_tor_force_bridges && (manual || p.engine_tor_no_bridges)) || (manual && p.engine_tor_no_bridges)) {
      return "Tor bridge policies conflict: choose automatic fallback, force automatic, manual lines, or disabled";
    }
    fieldChecks.push(["engine_tor_country", validateCountry(p.engine_tor_country)]);
    fieldChecks.push(["engine_tor_check", validateTorCheck(p.engine_tor_check)]);
    fieldChecks.push(["engine_tor_log", validateTorLog(p.engine_tor_log)]);
    const relays = p.engine_tor_relays?.trim().toLowerCase();
    if (relays && relays !== "auto" && relays !== "only" && relays !== "off" && !/^\d+$/.test(relays)) {
      return "engine_tor_relays: use auto, only, off, or a number";
    }
  }
  if (p.engine_psiphon_mode !== "disabled") {
    fieldChecks.push(["psiphon_region", validateCountry(p.psiphon_region)]);
    fieldChecks.push(["psiphon_cdn_sets", validateCdnSets(p.psiphon_cdn_sets)]);
  }
  if (p.exit_loc?.trim() && !exitLocOk(p.exit_loc)) {
    return 'exit_loc: comma-separated two-letter country codes, optional leading ! (e.g. "DE,SE,!IR")';
  }
  for (const key of ["route_sniff_ms", "engine_tor_direct_secs", "engine_tor_stall_secs", "engine_tor_bridge_secs", "exit_loc_secs", "stats_secs", "max_clients", "half_close_secs", "tcp_keepalive_secs", "tcp_connect_secs", "validate_secs", "startup_secs", "reconnect_secs", "wg_keepalive", "wg_endpoint_cooldown_secs", "wg_stale_secs", "h2_keepalive_secs", "h2_keepalive_timeout_secs", "psiphon_ready_secs"] as const) {
    fieldChecks.push([key, validateUint32(p[key])]);
  }
  const failed = fieldChecks.find(([, error]) => error);
  return failed ? `${failed[0]}: ${failed[1]}` : null;
}

export function validateProfile(profile: unknown): string | null {
  const res = connectionProfileSchema.safeParse(profile);
  if (res.success) return validateActiveProfile(res.data);
  return res.error.issues.map((i) => `${i.path.join(".")}: ${i.message}`).join("; ");
}
