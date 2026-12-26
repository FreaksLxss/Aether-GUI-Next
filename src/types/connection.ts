
export type ConnectionStatus =
  | { state: "Idle" }
  | { state: "Launching" }
  | { state: "Connecting" }
  | { state: "Connected"; socks_addr: string; bridge_addr: string; connected_at_ms: number }
  | { state: "Reconnecting"; attempt: number; max_attempts: number }
  | { state: "Disconnecting" }
  | { state: "Error"; message: string; phase: string };

export type Protocol = "auto" | "masque" | "wireguard" | "gool";
export type ScanMode = "turbo" | "balanced" | "thorough" | "verified" | "ironclad";
export type IpVersion = "v4" | "v6" | "both";
export type MasqueNoize = "firewall" | "gfw" | "balanced" | "aggressive" | "light" | "off";
export type WgNoize = "balanced" | "aggressive" | "firewall" | "gfw" | "light" | "off";
export type LogLevel = "error" | "warn" | "info" | "debug" | "trace";
export type PerfLevel = "low" | "medium" | "high";
export type CaptureMode = "proxy" | "tun" | "both";
export type DnsMode = "forward" | "direct";
export type Opener = "auto" | "stun" | "quic-v2" | "off";
export type TlsAlps = "new" | "old";
export type RegisterKind = "masque" | "wg" | "gool" | "gool-classic" | "mim" | "all";

export type EngineTorMode = "disabled" | "tor" | "tor-reverse" | "tor-only";
export type EnginePsiphonMode = "disabled" | "psiphon" | "psiphon-reverse" | "psiphon-only";
export type PsiphonShape = "auto" | "cdn" | "direct";

export interface ConnectionProfile {
  protocol: Protocol;
  scan_mode: ScanMode;
  ip_version: IpVersion;
  quick_reconnect: boolean;
  masque_http2: boolean;
  masque_noize: MasqueNoize;
  wg_noize: WgNoize;
  bind_address: string;
  http_proxy_address: string | null;
  upstream_proxy: string | null;
  wiw_peers: string | null;
  log_level: LogLevel | null;
  perf: PerfLevel | null;
  capture_mode: CaptureMode;
  dns_mode: DnsMode;
  tun_address: string;
  tun_dns: string;
  dns_servers: string | null;
  route_block: string[];
  route_direct: string[];
  route_sniff: boolean;
  route_sniff_ms: number | null;
  auto_reprovision: boolean;
  zt_team: string | null;
  zt_access_email: string | null;
  zt_access_id: string | null;
  zt_access_secret: string | null;
  zt_access_token: string | null;
  zt_gateway: boolean;
  mim: boolean;
  mim_peers: string | null;
  quic_v2: boolean;
  fw_mark: string | null;
  engine_tor_mode: EngineTorMode;
  engine_tor_bind: string | null;
  engine_tor_dir: string | null;
  engine_tor_bridges: string[];
  engine_tor_force_bridges: boolean;
  engine_tor_bridges_file: string | null;
  engine_tor_no_bridges: boolean;
  engine_tor_pt: string | null;
  engine_tor_pt_dir: string | null;
  engine_tor_country: string | null;
  engine_tor_direct_secs: number | null;
  engine_tor_stall_secs: number | null;
  engine_psiphon_mode: EnginePsiphonMode;
  engine_psiphon_bind: string | null;
  psiphon_shape: PsiphonShape;
  psiphon_region: string | null;
  engine_tor_relays: string | null;
  engine_tor_relay_ports: "web" | "any" | null;
  exit_loc: string | null;
  exit_loc_secs: number | null;
  stats: boolean;
  stats_secs: number | null;
  max_clients: number | null;
  half_close_secs: number | null;
  tcp_keepalive_secs: number | null;
  tcp_connect_secs: number | null;
  gool_classic: boolean;
  gool_peer: string | null;
  nat64: string | null;
  peer: string | null;
  wg_peer: string | null;
  handshake_via: string | null;
  opener: Opener | null;
  h2_peer: string | null;
  masque_sni: string | null;
  ech: string | null;
  ech_dns: string | null;
  ech_domain: string | null;
  fragment: boolean;
  fragment_size: string | null;
  fragment_delay: string | null;
  no_data_check: boolean;
  validate_secs: number | null;
  startup_secs: number | null;
  reconnect_secs: number | null;
  tls_verify: boolean;
  insecure: boolean;
  tls_ciphers: string | null;
  tls13_ciphers: string | null;
  tls_groups: string | null;
  tls_key_shares: string | null;
  disable_grease: boolean;
  enable_grease_sigalgs: boolean;
  tls_sigalgs: string | null;
  tls_cert_compression: string | null;
  tls_alps: TlsAlps | null;
  tls_trust_anchors: string | null;
  tls_server_padding: number | null;
  enable_ech_grease: boolean;
  disable_ocsp_stapling: boolean;
  disable_sct: boolean;
  disable_session_ticket: boolean;
  disable_extension_permutation: boolean;
  api_address: string | null;
  api_sni: string | null;
  api_host: string | null;
  config_path: string | null;
  wg_config_path: string | null;
  masque_config_path: string | null;
  routes_file: string | null;
  wg_keepalive: number | null;
  wg_no_profile_retry: boolean;
  wg_endpoint_cooldown_secs: number | null;
  wg_stale_secs: number | null;
  h2_keepalive_secs: number | null;
  h2_keepalive_timeout_secs: number | null;
  ironclad_port: number | null;
  masque_mtu: number | null;
  engine_tor_http: string | null;
  engine_tor_bridge_secs: number | null;
  engine_tor_check: string | null;
  engine_tor_log: string | null;
  engine_psiphon_http: string | null;
  psiphon_config: string | null;
  psiphon_cdn_ips: string | null;
  psiphon_cdn_sni: string | null;
  psiphon_cdn_sets: string | null;
  psiphon_dir: string | null;
  psiphon_bin: string | null;
  psiphon_server_entries: string | null;
  native_lib_dir: string | null;
  psiphon_ready_secs: number | null;
}

export interface EngineTorStatus {
  enabled: boolean;
  ready: boolean;
  address: string | null;
}

export type EnginePsiphonStatus = EngineTorStatus;

export interface LogLine {
  line: string;
  timestamp: number;
}

export interface PublicInfo {
  ip: string;
  ip_version: "IPv4" | "IPv6";
  country_code: string | null;
  city: string | null;
  org: string | null;
}

export interface ConnectionHistoryEntry {
  protocol: string;
  scan_mode: string;
  timestamp: number;
  duration_secs: number;
  success: boolean;
}

export interface ActiveConn {
  pid: number;
  exe: string;
  local: string;
  remote: string;
  state: string;
  proto: string;
}

export interface TrafficStats {
  tx_bytes: number;
  rx_bytes: number;
  tx_rate: number;
  rx_rate: number;
}
