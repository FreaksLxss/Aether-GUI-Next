import type { ConnectionProfile } from "@/types/connection";

export function defaultConnectionProfile(): ConnectionProfile {
  return {
    protocol: "auto", scan_mode: "turbo", ip_version: "v4",
    quick_reconnect: true, masque_http2: false, masque_noize: "firewall", wg_noize: "balanced",
    bind_address: "127.0.0.1:1819", http_proxy_address: null, upstream_proxy: null, wiw_peers: null,
    log_level: null, perf: null, capture_mode: "proxy", dns_mode: "forward",
    tun_address: "10.0.0.2/24", tun_dns: "8.8.8.8", dns_servers: null,
    route_block: [], route_direct: [], route_sniff: true, route_sniff_ms: null, auto_reprovision: true,
    zt_team: null, zt_access_email: null, zt_access_id: null, zt_access_secret: null, zt_access_token: null, zt_gateway: false,
    mim: false, mim_peers: null, quic_v2: true, fw_mark: null,
    engine_tor_mode: "disabled", engine_tor_bind: null, engine_tor_dir: null,
    engine_tor_bridges: [], engine_tor_force_bridges: false, engine_tor_bridges_file: null,
    engine_tor_no_bridges: false, engine_tor_pt: null, engine_tor_pt_dir: null,
    engine_tor_country: null, engine_tor_direct_secs: null, engine_tor_stall_secs: null,
    engine_psiphon_mode: "disabled", engine_psiphon_bind: null, psiphon_shape: "auto",
    psiphon_region: null, engine_tor_relays: null, engine_tor_relay_ports: null,
    exit_loc: null, exit_loc_secs: null, stats: false, stats_secs: null,
    max_clients: null, half_close_secs: null, tcp_keepalive_secs: null, tcp_connect_secs: null,
    gool_classic: false, gool_peer: null, nat64: null, peer: null, wg_peer: null,
    handshake_via: null, opener: null, h2_peer: null, masque_sni: null,
    ech: null, ech_dns: null, ech_domain: null,
    fragment: false, fragment_size: null, fragment_delay: null, no_data_check: false,
    validate_secs: null, startup_secs: null, reconnect_secs: null,
    tls_verify: false, insecure: false,
    tls_ciphers: null, tls13_ciphers: null, tls_groups: null, tls_key_shares: null,
    disable_grease: false, enable_grease_sigalgs: false, tls_sigalgs: null,
    tls_cert_compression: null, tls_alps: null, tls_trust_anchors: null, tls_server_padding: null,
    enable_ech_grease: false, disable_ocsp_stapling: false, disable_sct: false,
    disable_session_ticket: false, disable_extension_permutation: false,
    api_address: null, api_sni: null, api_host: null,
    config_path: null, wg_config_path: null, masque_config_path: null, routes_file: null,
    wg_keepalive: null, wg_no_profile_retry: false,
    wg_endpoint_cooldown_secs: null, wg_stale_secs: null,
    h2_keepalive_secs: null, h2_keepalive_timeout_secs: null,
    ironclad_port: null, masque_mtu: null,
    engine_tor_http: null, engine_tor_bridge_secs: null, engine_tor_check: null, engine_tor_log: null,
    engine_psiphon_http: null, psiphon_config: null, psiphon_cdn_ips: null, psiphon_cdn_sni: null,
    psiphon_cdn_sets: null, psiphon_dir: null, psiphon_bin: null, psiphon_server_entries: null,
    native_lib_dir: null, psiphon_ready_secs: null,
  };
}

export function supportsFirewallMark(): boolean {
  return typeof navigator !== "undefined"
    && (/linux/i.test(navigator.platform) || /android/i.test(navigator.userAgent));
}
