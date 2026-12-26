use serde::{Deserialize, Serialize};

pub const PROXY_ENV_KEYS: &[&str] = &[
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "ALL_PROXY",
    "FTP_PROXY",
    "http_proxy",
    "https_proxy",
    "all_proxy",
    "ftp_proxy",
];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CaptureMode {
    Proxy,
    Tun,
    Both,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DnsMode {
    Forward,
    Direct,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    Auto,
    Masque,
    Wireguard,
    Gool,
}

impl Protocol {
    pub fn as_menu_choice(&self) -> &'static str {
        match self {
            Protocol::Auto | Protocol::Masque => "1",
            Protocol::Wireguard => "2",
            Protocol::Gool => "3",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ScanMode {
    Turbo,
    Balanced,
    Thorough,
    #[serde(alias = "stealth")]
    Verified,
    Ironclad,
}

impl ScanMode {
    pub fn as_menu_choice(&self) -> &'static str {
        match self {
            ScanMode::Turbo => "1",
            ScanMode::Balanced => "2",
            ScanMode::Thorough => "3",
            ScanMode::Verified => "4",
            ScanMode::Ironclad => "5",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum IpVersion {
    V4,
    V6,
    Both,
}

impl IpVersion {
    pub fn as_menu_choice(&self) -> &'static str {
        match self {
            IpVersion::V4 => "1",
            IpVersion::V6 => "2",
            IpVersion::Both => "3",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum MasqueNoize {
    Firewall,
    Gfw,
    Balanced,
    Aggressive,
    Light,
    Off,
}

impl MasqueNoize {
    pub fn as_flag(&self) -> &'static str {
        match self {
            MasqueNoize::Firewall => "firewall",
            MasqueNoize::Gfw => "gfw",
            MasqueNoize::Balanced => "balanced",
            MasqueNoize::Aggressive => "aggressive",
            MasqueNoize::Light => "light",
            MasqueNoize::Off => "off",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum WgNoize {
    Balanced,
    Aggressive,
    Firewall,
    Gfw,
    Light,
    Off,
}

impl WgNoize {
    pub fn as_flag(&self) -> &'static str {
        match self {
            WgNoize::Balanced => "balanced",
            WgNoize::Aggressive => "aggressive",
            WgNoize::Firewall => "firewall",
            WgNoize::Gfw => "gfw",
            WgNoize::Light => "light",
            WgNoize::Off => "off",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Opener {
    #[default]
    Auto,
    Stun,
    #[serde(rename = "quic-v2", alias = "quic_v2")]
    QuicV2,
    Off,
}

impl Opener {
    pub fn as_flag(&self) -> &'static str {
        match self {
            Opener::Auto => "auto",
            Opener::Stun => "stun",
            Opener::QuicV2 => "quic-v2",
            Opener::Off => "off",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TlsAlps {
    New,
    Old,
}

impl TlsAlps {
    pub fn as_flag(&self) -> &'static str {
        match self {
            TlsAlps::New => "new",
            TlsAlps::Old => "old",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl LogLevel {
    pub fn as_flag(&self) -> &'static str {
        match self {
            LogLevel::Error => "error",
            LogLevel::Warn => "warn",
            LogLevel::Info => "info",
            LogLevel::Debug => "debug",
            LogLevel::Trace => "trace",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PerfLevel {
    Low,
    Medium,
    High,
}

impl PerfLevel {
    pub fn as_flag(&self) -> &'static str {
        match self {
            PerfLevel::Low => "low",
            PerfLevel::Medium => "medium",
            PerfLevel::High => "high",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum EngineTorMode {
    #[default]
    Disabled,
    Tor,
    #[serde(rename = "tor-reverse", alias = "tor_reverse")]
    TorReverse,
    #[serde(rename = "tor-only", alias = "tor_only")]
    TorOnly,
}

impl EngineTorMode {
    pub fn as_flag(&self) -> Option<&'static str> {
        match self {
            EngineTorMode::Disabled => None,
            EngineTorMode::Tor => Some("--tor"),
            EngineTorMode::TorReverse => Some("--tor-reverse"),
            EngineTorMode::TorOnly => Some("--tor-only"),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum EnginePsiphonMode {
    #[default]
    Disabled,
    Psiphon,
    #[serde(rename = "psiphon-reverse", alias = "psiphon_reverse")]
    PsiphonReverse,
    #[serde(rename = "psiphon-only", alias = "psiphon_only")]
    PsiphonOnly,
}

impl EnginePsiphonMode {
    pub fn as_flag(&self) -> Option<&'static str> {
        match self {
            EnginePsiphonMode::Disabled => None,
            EnginePsiphonMode::Psiphon => Some("--psiphon"),
            EnginePsiphonMode::PsiphonReverse => Some("--psiphon-reverse"),
            EnginePsiphonMode::PsiphonOnly => Some("--psiphon-only"),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum PsiphonShape {
    #[default]
    Auto,
    Cdn,
    Direct,
}

impl PsiphonShape {
    pub fn as_flag(&self) -> &'static str {
        match self {
            PsiphonShape::Auto => "auto",
            PsiphonShape::Cdn => "cdn",
            PsiphonShape::Direct => "direct",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ConnectionProfile {
    pub protocol: Protocol,
    pub scan_mode: ScanMode,
    pub ip_version: IpVersion,
    #[serde(default = "default_true")]
    pub quick_reconnect: bool,
    #[serde(default)]
    pub masque_http2: bool,
    #[serde(default = "default_masque_noize")]
    pub masque_noize: MasqueNoize,
    #[serde(default = "default_wg_noize")]
    pub wg_noize: WgNoize,
    #[serde(default = "default_bind_address")]
    pub bind_address: String,
    #[serde(default)]
    pub http_proxy_address: Option<String>,
    #[serde(default)]
    pub upstream_proxy: Option<String>,
    #[serde(default)]
    pub wiw_peers: Option<String>,
    #[serde(default)]
    pub log_level: Option<LogLevel>,
    #[serde(default)]
    pub perf: Option<PerfLevel>,
    #[serde(default = "default_capture_mode")]
    pub capture_mode: CaptureMode,
    #[serde(default = "default_dns_mode")]
    pub dns_mode: DnsMode,
    #[serde(default = "default_tun_address")]
    pub tun_address: String,
    #[serde(default = "default_tun_dns")]
    pub tun_dns: String,
    #[serde(default)]
    pub dns_servers: Option<String>,
    #[serde(default)]
    pub route_block: Vec<String>,
    #[serde(default)]
    pub route_direct: Vec<String>,
    #[serde(default = "default_true")]
    pub route_sniff: bool,
    #[serde(default)]
    pub route_sniff_ms: Option<u32>,
    #[serde(default = "default_true")]
    pub auto_reprovision: bool,
    #[serde(default)]
    pub zt_team: Option<String>,
    #[serde(default)]
    pub zt_access_email: Option<String>,
    #[serde(default)]
    pub zt_access_id: Option<String>,
    #[serde(default)]
    pub zt_access_secret: Option<String>,
    #[serde(default)]
    pub zt_access_token: Option<String>,
    #[serde(default)]
    pub zt_gateway: bool,
    #[serde(default)]
    pub mim: bool,
    #[serde(default)]
    pub mim_peers: Option<String>,
    #[serde(default = "default_true")]
    pub quic_v2: bool,
    #[serde(default)]
    pub fw_mark: Option<String>,
    #[serde(default)]
    pub engine_tor_mode: EngineTorMode,
    #[serde(default)]
    pub engine_tor_bind: Option<String>,
    #[serde(default)]
    pub engine_tor_dir: Option<String>,
    #[serde(default)]
    pub engine_tor_bridges: Vec<String>,
    #[serde(default)]
    pub engine_tor_force_bridges: bool,
    #[serde(default)]
    pub engine_tor_bridges_file: Option<String>,
    #[serde(default)]
    pub engine_tor_no_bridges: bool,
    #[serde(default)]
    pub engine_tor_pt: Option<String>,
    #[serde(default)]
    pub engine_tor_pt_dir: Option<String>,
    #[serde(default)]
    pub engine_tor_country: Option<String>,
    #[serde(default)]
    pub engine_tor_direct_secs: Option<u32>,
    #[serde(default)]
    pub engine_tor_stall_secs: Option<u32>,
    #[serde(default)]
    pub engine_psiphon_mode: EnginePsiphonMode,
    #[serde(default)]
    pub engine_psiphon_bind: Option<String>,
    #[serde(default)]
    pub psiphon_shape: PsiphonShape,
    #[serde(default)]
    pub psiphon_region: Option<String>,
    #[serde(default)]
    pub engine_tor_relays: Option<String>,
    #[serde(default)]
    pub engine_tor_relay_ports: Option<String>,
    #[serde(default)]
    pub exit_loc: Option<String>,
    #[serde(default)]
    pub exit_loc_secs: Option<u32>,
    #[serde(default)]
    pub stats: bool,
    #[serde(default)]
    pub stats_secs: Option<u32>,
    #[serde(default)]
    pub max_clients: Option<u32>,
    #[serde(default)]
    pub half_close_secs: Option<u32>,
    #[serde(default)]
    pub tcp_keepalive_secs: Option<u32>,
    #[serde(default)]
    pub tcp_connect_secs: Option<u32>,
    #[serde(default)]
    pub gool_classic: bool,
    #[serde(default)]
    pub gool_peer: Option<String>,
    #[serde(default)]
    pub nat64: Option<String>,
    #[serde(default)]
    pub peer: Option<String>,
    #[serde(default)]
    pub wg_peer: Option<String>,
    #[serde(default)]
    pub handshake_via: Option<String>,
    #[serde(default)]
    pub opener: Option<Opener>,
    #[serde(default)]
    pub h2_peer: Option<String>,
    #[serde(default)]
    pub masque_sni: Option<String>,
    #[serde(default)]
    pub ech: Option<String>,
    #[serde(default)]
    pub ech_dns: Option<String>,
    #[serde(default)]
    pub ech_domain: Option<String>,
    #[serde(default)]
    pub fragment: bool,
    #[serde(default)]
    pub fragment_size: Option<String>,
    #[serde(default)]
    pub fragment_delay: Option<String>,
    #[serde(default)]
    pub no_data_check: bool,
    #[serde(default)]
    pub validate_secs: Option<u32>,
    #[serde(default)]
    pub startup_secs: Option<u32>,
    #[serde(default)]
    pub reconnect_secs: Option<u32>,
    #[serde(default)]
    pub tls_verify: bool,
    #[serde(default)]
    pub insecure: bool,
    #[serde(default)]
    pub tls_ciphers: Option<String>,
    #[serde(default)]
    pub tls13_ciphers: Option<String>,
    #[serde(default)]
    pub tls_groups: Option<String>,
    #[serde(default)]
    pub tls_key_shares: Option<String>,
    #[serde(default)]
    pub disable_grease: bool,
    #[serde(default)]
    pub enable_grease_sigalgs: bool,
    #[serde(default)]
    pub tls_sigalgs: Option<String>,
    #[serde(default)]
    pub tls_cert_compression: Option<String>,
    #[serde(default)]
    pub tls_alps: Option<TlsAlps>,
    #[serde(default)]
    pub tls_trust_anchors: Option<String>,
    #[serde(default)]
    pub tls_server_padding: Option<u16>,
    #[serde(default)]
    pub enable_ech_grease: bool,
    #[serde(default)]
    pub disable_ocsp_stapling: bool,
    #[serde(default)]
    pub disable_sct: bool,
    #[serde(default)]
    pub disable_session_ticket: bool,
    #[serde(default)]
    pub disable_extension_permutation: bool,
    #[serde(default)]
    pub api_address: Option<String>,
    #[serde(default)]
    pub api_sni: Option<String>,
    #[serde(default)]
    pub api_host: Option<String>,
    #[serde(default)]
    pub config_path: Option<String>,
    #[serde(default)]
    pub wg_config_path: Option<String>,
    #[serde(default)]
    pub masque_config_path: Option<String>,
    #[serde(default)]
    pub routes_file: Option<String>,
    #[serde(default)]
    pub wg_keepalive: Option<u32>,
    #[serde(default)]
    pub wg_no_profile_retry: bool,
    #[serde(default)]
    pub wg_endpoint_cooldown_secs: Option<u32>,
    #[serde(default)]
    pub wg_stale_secs: Option<u32>,
    #[serde(default)]
    pub h2_keepalive_secs: Option<u32>,
    #[serde(default)]
    pub h2_keepalive_timeout_secs: Option<u32>,
    #[serde(default)]
    pub ironclad_port: Option<u16>,
    #[serde(default)]
    pub masque_mtu: Option<u16>,
    #[serde(default)]
    pub engine_tor_http: Option<String>,
    #[serde(default)]
    pub engine_tor_bridge_secs: Option<u32>,
    #[serde(default)]
    pub engine_tor_check: Option<String>,
    #[serde(default)]
    pub engine_tor_log: Option<String>,
    #[serde(default)]
    pub engine_psiphon_http: Option<String>,
    #[serde(default)]
    pub psiphon_config: Option<String>,
    #[serde(default)]
    pub psiphon_cdn_ips: Option<String>,
    #[serde(default)]
    pub psiphon_cdn_sni: Option<String>,
    #[serde(default)]
    pub psiphon_cdn_sets: Option<String>,
    #[serde(default)]
    pub psiphon_dir: Option<String>,
    #[serde(default)]
    pub psiphon_bin: Option<String>,
    #[serde(default)]
    pub psiphon_server_entries: Option<String>,
    #[serde(default)]
    pub native_lib_dir: Option<String>,
    #[serde(default)]
    pub psiphon_ready_secs: Option<u32>,
}

fn default_true() -> bool {
    true
}

fn default_masque_noize() -> MasqueNoize {
    MasqueNoize::Firewall
}

fn default_wg_noize() -> WgNoize {
    WgNoize::Balanced
}

fn default_bind_address() -> String {
    "127.0.0.1:1819".into()
}

fn default_capture_mode() -> CaptureMode {
    CaptureMode::Proxy
}

fn default_dns_mode() -> DnsMode {
    DnsMode::Forward
}

fn default_tun_address() -> String {
    "10.0.0.2/24".into()
}

fn default_tun_dns() -> String {
    "8.8.8.8".into()
}

impl ConnectionProfile {
    pub fn as_args(&self) -> Vec<String> {
        let mut args = Vec::with_capacity(24);
        match self.protocol {
            Protocol::Auto => {}
            Protocol::Masque => args.push("--masque".into()),
            Protocol::Wireguard => args.push("--wg".into()),
            Protocol::Gool => args.push(if self.gool_classic {
                "--gool-classic".into()
            } else {
                "--gool".into()
            }),
        }
        args.push(match self.scan_mode {
            ScanMode::Turbo => "--turbo".into(),
            ScanMode::Balanced => "--balanced".into(),
            ScanMode::Thorough => "--thorough".into(),
            ScanMode::Verified => "--verified".into(),
            ScanMode::Ironclad => "--ironclad".into(),
        });
        args.push(match self.ip_version {
            IpVersion::V4 => "-4".into(),
            IpVersion::V6 => "-6".into(),
            IpVersion::Both => "--dual".into(),
        });
        args.push(if self.quick_reconnect {
            "--quick-reconnect".into()
        } else {
            "--no-quick-reconnect".into()
        });
        args.push("--noize".into());
        args.push(
            match self.protocol {
                Protocol::Auto | Protocol::Masque => self.masque_noize.as_flag(),
                Protocol::Wireguard | Protocol::Gool => self.wg_noize.as_flag(),
            }
            .into(),
        );
        if self.bind_address.trim() != default_bind_address()
            && socket_address(&self.bind_address, "bind_address").is_ok()
        {
            args.push("--bind".into());
            args.push(self.bind_address.trim().into());
        }
        if let Some(ref up) = self.upstream_proxy {
            let up = up.trim();
            if !up.is_empty() {
                args.push("--upstream".into());
                args.push(up.into());
            }
        }
        if let Some(ref peer) = self.peer {
            let t = peer.trim();
            if !t.is_empty() && socket_address(t, "peer").is_ok() {
                args.push("--peer".into());
                args.push(t.into());
            }
        }
        if let Some(ref peer) = self.wg_peer {
            let t = peer.trim();
            if !t.is_empty() && socket_address(t, "wg_peer").is_ok() {
                args.push("--wg-peer".into());
                args.push(t.into());
            }
        }
        if self.protocol == Protocol::Gool {
            if self.gool_classic {
                if let Some(ref wiw) = self.wiw_peers {
                    let entries: Vec<&str> = wiw
                        .split(',')
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .collect();
                    if !wiw.trim().is_empty() && peer_list(wiw, "wiw_peers").is_ok() {
                        args.push("--wiw-peers".into());
                        args.push(entries.join(","));
                    }
                }
            } else {
                if let Some(ref gp) = self.gool_peer {
                    let t = gp.trim();
                    if !t.is_empty() && socket_address(t, "gool_peer").is_ok() {
                        args.push("--gool-peer".into());
                        args.push(t.into());
                    }
                }
                if let Some(ref n) = self.nat64 {
                    let t = n.trim();
                    if !t.is_empty() && nat64_tokens_ok(t) {
                        args.push("--nat64".into());
                        args.push(t.into());
                    }
                }
            }
        }
        if let Some(ref level) = self.log_level {
            args.push("--log-level".into());
            args.push(level.as_flag().into());
        }
        if let Some(ref perf) = self.perf {
            args.push("--perf".into());
            args.push(perf.as_flag().into());
        }
        if let Some(ref dns) = self.dns_servers {
            if !dns.trim().is_empty() {
                args.push("--dns".into());
                args.push(dns.trim().into());
            }
        }
        if !self.route_block.is_empty() {
            args.push("--route-block".into());
            args.push(self.route_block.join(","));
        }
        if !self.route_direct.is_empty() {
            args.push("--route-direct".into());
            args.push(self.route_direct.join(","));
        }
        if let Some(ref team) = self.zt_team {
            if !team.trim().is_empty() {
                args.push("--team".into());
                args.push(team.trim().into());
            }
        }
        if let Some(ref id) = self.zt_access_id {
            if !id.trim().is_empty() {
                args.push("--access-id".into());
                args.push(id.trim().into());
            }
        }
        if let Some(ref secret) = self.zt_access_secret {
            if !secret.trim().is_empty() {
                args.push("--access-secret".into());
                args.push(secret.trim().into());
            }
        }
        if let Some(ref email) = self.zt_access_email {
            if !email.trim().is_empty() {
                args.push("--access-email".into());
                args.push(email.trim().into());
            }
        }
        if let Some(ref token) = self.zt_access_token {
            if !token.trim().is_empty() {
                args.push("--access-token".into());
                args.push(token.trim().into());
            }
        }
        if self.zt_gateway {
            args.push("--gateway".into());
        }
        if self.mim && matches!(self.protocol, Protocol::Auto | Protocol::Masque) {
            args.push("--mim".into());
            if let Some(ref peers) = self.mim_peers {
                let v = peers.trim();
                if !v.is_empty() {
                    if v.eq_ignore_ascii_case("auto") {
                        args.push("--mim-peers".into());
                        args.push("auto".into());
                    } else {
                        let entries: Vec<&str> = v
                            .split(',')
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .collect();
                        if peer_list(v, "mim_peers").is_ok() {
                            args.push("--mim-peers".into());
                            args.push(entries.join(","));
                        }
                    }
                }
            }
        }
        let h3_capable = !self.masque_http2
            && match self.protocol {
                Protocol::Auto | Protocol::Masque => true,
                Protocol::Gool => !self.gool_classic,
                Protocol::Wireguard => false,
            }
            && !matches!(
                self.engine_tor_mode,
                EngineTorMode::TorReverse | EngineTorMode::TorOnly
            )
            && !matches!(
                self.engine_psiphon_mode,
                EnginePsiphonMode::PsiphonReverse | EnginePsiphonMode::PsiphonOnly
            );
        if !self.quic_v2 && h3_capable {
            args.push("--no-quic-v2".into());
        }
        if let Some(ref via) = self.handshake_via {
            let t = via.trim();
            if !t.is_empty() {
                args.push("--handshake-via".into());
                args.push(t.into());
            }
        }
        if let Some(opener) = self.opener {
            if opener != Opener::Auto {
                args.push("--opener".into());
                args.push(opener.as_flag().into());
            }
        }
        if let Some(ref peer) = self.h2_peer {
            let t = peer.trim();
            if !t.is_empty() && socket_address(t, "h2_peer").is_ok() {
                args.push("--h2-peer".into());
                args.push(t.into());
            }
        }
        if let Some(ref sni) = self.masque_sni {
            let t = sni.trim();
            if !t.is_empty() && masque_sni_ok(t) {
                args.push("--masque-sni".into());
                args.push(t.into());
            }
        }
        if let Some(ref ech) = self.ech {
            let t = ech.trim();
            if !t.is_empty() {
                args.push("--ech".into());
                args.push(t.into());
            }
        }
        if let Some(ref dns) = self.ech_dns {
            let t = dns.trim();
            if !t.is_empty() {
                args.push("--ech-dns".into());
                args.push(t.into());
            }
        }
        if let Some(ref domain) = self.ech_domain {
            let t = domain.trim();
            if !t.is_empty() {
                args.push("--ech-domain".into());
                args.push(t.into());
            }
        }
        if self.fragment {
            args.push("--fragment".into());
        }
        if let Some(ref size) = self.fragment_size {
            let t = size.trim();
            if !t.is_empty() && fragment_range_ok(t) {
                args.push("--fragment-size".into());
                args.push(t.into());
            }
        }
        if let Some(ref delay) = self.fragment_delay {
            let t = delay.trim();
            if !t.is_empty() && fragment_range_ok(t) {
                args.push("--fragment-delay".into());
                args.push(t.into());
            }
        }
        if self.no_data_check {
            args.push("--no-data-check".into());
        }
        if let Some(n) = self.validate_secs {
            args.push("--validate-secs".into());
            args.push(n.to_string());
        }
        if let Some(n) = self.startup_secs {
            args.push("--startup-secs".into());
            args.push(n.to_string());
        }
        if let Some(n) = self.reconnect_secs {
            args.push("--reconnect-secs".into());
            args.push(n.to_string());
        }
        if self.tls_verify {
            args.push("--tls-verify".into());
        }
        if self.insecure {
            args.push("--insecure".into());
        }
        if let Some(ref v) = self.tls_ciphers {
            let t = v.trim();
            if !t.is_empty() {
                args.push("--tls-ciphers".into());
                args.push(t.into());
            }
        }
        if let Some(ref v) = self.tls13_ciphers {
            let t = v.trim();
            if !t.is_empty() {
                args.push("--tls13-ciphers".into());
                args.push(t.into());
            }
        }
        if let Some(ref v) = self.tls_groups {
            let t = v.trim();
            if !t.is_empty() {
                args.push("--tls-groups".into());
                args.push(t.into());
            }
        }
        if let Some(ref v) = self.tls_key_shares {
            let t = v.trim();
            if !t.is_empty() {
                args.push("--tls-key-shares".into());
                args.push(t.into());
            }
        }
        if self.disable_grease {
            args.push("--disable-grease".into());
        }
        if self.enable_grease_sigalgs {
            args.push("--enable-grease-sigalgs".into());
        }
        if let Some(ref v) = self.tls_sigalgs {
            let t = v.trim();
            if !t.is_empty() {
                args.push("--tls-sigalgs".into());
                args.push(t.into());
            }
        }
        if let Some(ref v) = self.tls_cert_compression {
            let t = v.trim();
            if !t.is_empty() {
                args.push("--tls-cert-compression".into());
                args.push(t.into());
            }
        }
        if let Some(alps) = self.tls_alps {
            args.push("--tls-alps".into());
            args.push(alps.as_flag().into());
        }
        if let Some(ref v) = self.tls_trust_anchors {
            let t = v.trim();
            if !t.is_empty() {
                args.push("--tls-trust-anchors".into());
                args.push(t.into());
            }
        }
        if let Some(n) = self.tls_server_padding {
            args.push("--tls-server-padding".into());
            args.push(n.to_string());
        }
        if self.enable_ech_grease {
            args.push("--enable-ech-grease".into());
        }
        if self.disable_ocsp_stapling {
            args.push("--disable-ocsp-stapling".into());
        }
        if self.disable_sct {
            args.push("--disable-sct".into());
        }
        if self.disable_session_ticket {
            args.push("--disable-session-ticket".into());
        }
        if self.disable_extension_permutation {
            args.push("--disable-extension-permutation".into());
        }
        if let Some(ref v) = self.api_address {
            let t = v.trim();
            if !t.is_empty() {
                args.push("--api-address".into());
                args.push(t.into());
            }
        }
        if let Some(ref v) = self.api_sni {
            let t = v.trim();
            if !t.is_empty() {
                args.push("--api-sni".into());
                args.push(t.into());
            }
        }
        if let Some(ref v) = self.api_host {
            let t = v.trim();
            if !t.is_empty() {
                args.push("--api-host".into());
                args.push(t.into());
            }
        }
        if let Some(ref v) = self.config_path {
            let t = v.trim();
            if !t.is_empty() {
                args.push("--config".into());
                args.push(t.into());
            }
        }
        if let Some(ref v) = self.wg_config_path {
            let t = v.trim();
            if !t.is_empty() {
                args.push("--wg-config".into());
                args.push(t.into());
            }
        }
        if let Some(ref v) = self.masque_config_path {
            let t = v.trim();
            if !t.is_empty() {
                args.push("--masque-config".into());
                args.push(t.into());
            }
        }
        if let Some(ref v) = self.routes_file {
            let t = v.trim();
            if !t.is_empty() {
                args.push("--routes".into());
                args.push(t.into());
            }
        }
        if let Some(n) = self.wg_keepalive {
            args.push("--keepalive".into());
            args.push(n.to_string());
        }
        if self.wg_no_profile_retry {
            args.push("--no-profile-retry".into());
        }
        if let Some(ref loc) = self.exit_loc {
            let t = loc.trim();
            if !t.is_empty() && exit_loc_tokens_ok(t) {
                args.push("--exit-loc".into());
                args.push(t.into());
                if let Some(n) = self.exit_loc_secs {
                    args.push("--exit-loc-secs".into());
                    args.push(n.to_string());
                }
            }
        }
        if self.stats {
            args.push("--stats".into());
            if let Some(n) = self.stats_secs {
                args.push("--stats-secs".into());
                args.push(n.to_string());
            }
        }
        #[cfg(any(target_os = "linux", target_os = "android"))]
        {
            if let Some(ref m) = self.fw_mark {
                let t = m.trim();
                if !t.is_empty() && validate_mark(t).is_ok() {
                    args.push("--mark".into());
                    args.push(t.into());
                }
            }
        }
        if let Some(flag) = self.engine_tor_mode.as_flag() {
            args.push(flag.into());
            if let Some(ref b) = self.engine_tor_bind {
                let t = b.trim();
                if self.engine_tor_mode != EngineTorMode::TorOnly
                    && !t.is_empty()
                    && t.parse::<std::net::SocketAddr>().is_ok()
                {
                    args.push("--tor-bind".into());
                    args.push(t.into());
                }
            }
            if let Some(ref d) = self.engine_tor_dir {
                let t = d.trim();
                if !t.is_empty() {
                    args.push("--tor-dir".into());
                    args.push(t.into());
                }
            }
            for bridge in &self.engine_tor_bridges {
                let t = bridge.trim();
                if !t.is_empty() {
                    args.push("--tor-bridge".into());
                    args.push(t.into());
                }
            }
            if self.engine_tor_force_bridges {
                args.push("--tor-bridges".into());
            }
            if self.engine_tor_no_bridges {
                args.push("--no-tor-bridges".into());
            }
            if let Some(ref pt) = self.engine_tor_pt {
                let t = pt.trim();
                if !t.is_empty() {
                    args.push("--tor-pt".into());
                    args.push(t.into());
                }
            }
            if let Some(ref d) = self.engine_tor_pt_dir {
                let t = d.trim();
                if !t.is_empty() {
                    args.push("--tor-pt-dir".into());
                    args.push(t.into());
                }
            }
            if let Some(ref r) = self.engine_tor_relays {
                let t = r.trim().to_ascii_lowercase();
                if t == "auto" || t == "only" || t == "off" || t.parse::<u32>().is_ok() {
                    args.push("--tor-relays".into());
                    args.push(t);
                }
            }
            if let Some(ref rp) = self.engine_tor_relay_ports {
                if rp.trim() == "web" || rp.trim() == "any" {
                    args.push("--tor-relay-ports".into());
                    args.push(rp.trim().into());
                }
            }
            if let Some(ref bf) = self.engine_tor_bridges_file {
                let t = bf.trim();
                if !t.is_empty() {
                    args.push("--tor-bridge-file".into());
                    args.push(t.into());
                }
            }
            if let Some(ref http) = self.engine_tor_http {
                let t = http.trim();
                if !t.is_empty() && t.parse::<std::net::SocketAddr>().is_ok() {
                    args.push("--tor-http".into());
                    args.push(t.into());
                }
            }
        }
        if let Some(flag) = self.engine_psiphon_mode.as_flag() {
            args.push(flag.into());
            if self.engine_psiphon_mode != EnginePsiphonMode::PsiphonOnly {
                if let Some(ref b) = self.engine_psiphon_bind {
                    let t = b.trim();
                    if !t.is_empty() && t.parse::<std::net::SocketAddr>().is_ok() {
                        args.push("--psiphon-bind".into());
                        args.push(t.into());
                    }
                }
            }
            if self.psiphon_shape != PsiphonShape::Auto {
                args.push("--psiphon-mode".into());
                args.push(self.psiphon_shape.as_flag().into());
            }
            if let Some(ref r) = self.psiphon_region {
                let t = r.trim();
                if !t.is_empty() {
                    args.push("--psiphon-region".into());
                    args.push(t.into());
                }
            }
            if let Some(ref http) = self.engine_psiphon_http {
                let t = http.trim();
                if !t.is_empty() && t.parse::<std::net::SocketAddr>().is_ok() {
                    args.push("--psiphon-http".into());
                    args.push(t.into());
                }
            }
            if let Some(ref v) = self.psiphon_config {
                let t = v.trim();
                if !t.is_empty() {
                    args.push("--psiphon-config".into());
                    args.push(t.into());
                }
            }
            if let Some(ref v) = self.psiphon_cdn_ips {
                let t = v.trim();
                if !t.is_empty() {
                    args.push("--psiphon-cdn-ips".into());
                    args.push(t.into());
                }
            }
            if let Some(ref v) = self.psiphon_cdn_sni {
                let t = v.trim();
                if !t.is_empty() {
                    args.push("--psiphon-cdn-sni".into());
                    args.push(t.into());
                }
            }
            if let Some(ref v) = self.psiphon_cdn_sets {
                let t = v.trim();
                if !t.is_empty() {
                    args.push("--psiphon-cdn-sets".into());
                    args.push(t.into());
                }
            }
            if let Some(ref v) = self.psiphon_dir {
                let t = v.trim();
                if !t.is_empty() {
                    args.push("--psiphon-dir".into());
                    args.push(t.into());
                }
            }
            if let Some(ref v) = self.psiphon_bin {
                let t = v.trim();
                if !t.is_empty() {
                    args.push("--psiphon-bin".into());
                    args.push(t.into());
                }
            }
            if let Some(ref v) = self.psiphon_server_entries {
                let t = v.trim();
                if !t.is_empty() {
                    args.push("--psiphon-server-entries".into());
                    args.push(t.into());
                }
            }
            if let Some(ref v) = self.native_lib_dir {
                let t = v.trim();
                if !t.is_empty() {
                    args.push("--native-lib-dir".into());
                    args.push(t.into());
                }
            }
        }
        args
    }

    pub fn environment(&self) -> Vec<(String, String)> {
        let mut env: Vec<(String, String)> = Vec::new();
        let mut set = |k: &str, v: String| {
            if !env.iter().any(|(existing, _)| existing == k) {
                env.push((k.to_string(), v));
            }
        };
        set(
            "AETHER_MASQUE_HTTP2",
            if self.masque_http2 { "1" } else { "0" }.to_string(),
        );
        if !self.route_sniff {
            set("AETHER_ROUTE_SNIFF", "0".into());
        }
        if let Some(ms) = self.route_sniff_ms {
            set("AETHER_ROUTE_SNIFF_MS", ms.to_string());
        }
        if !self.auto_reprovision {
            set("AETHER_REPROVISION", "0".into());
        }
        if !self.quic_v2 {
            set("AETHER_QUIC_V2", "0".into());
        }
        if let Some(ref m) = self.fw_mark {
            let t = m.trim();
            if !t.is_empty() {
                set("AETHER_MARK", t.to_string());
            }
        }
        if let Some(v) = self.max_clients {
            set("AETHER_MAX_CLIENTS", v.to_string());
        }
        if let Some(v) = self.half_close_secs {
            set("AETHER_HALF_CLOSE_SECS", v.to_string());
        }
        if let Some(v) = self.tcp_keepalive_secs {
            set("AETHER_TCP_KEEPALIVE_SECS", v.to_string());
        }
        if let Some(v) = self.tcp_connect_secs {
            set("AETHER_TCP_CONNECT_SECS", v.to_string());
        }
        if let Some(v) = self.wg_endpoint_cooldown_secs {
            set("AETHER_WG_ENDPOINT_COOLDOWN_SECS", v.to_string());
        }
        if let Some(v) = self.wg_stale_secs {
            set("AETHER_WG_STALE_SECS", v.to_string());
        }
        if let Some(v) = self.h2_keepalive_secs {
            set("AETHER_MASQUE_H2_KEEPALIVE_SECS", v.to_string());
        }
        if let Some(v) = self.h2_keepalive_timeout_secs {
            set("AETHER_MASQUE_H2_KEEPALIVE_TIMEOUT_SECS", v.to_string());
        }
        if let Some(v) = self.ironclad_port {
            set("AETHER_IRONCLAD_PORT", v.to_string());
        }
        if let Some(v) = self.masque_mtu {
            set("AETHER_MASQUE_MTU", v.to_string());
        }
        if self.engine_tor_mode != EngineTorMode::Disabled {
            if let Some(ref cc) = self.engine_tor_country {
                let t = cc.trim();
                if !t.is_empty() {
                    set("AETHER_TOR_COUNTRY", t.to_string());
                }
            }
            if let Some(v) = self.engine_tor_direct_secs {
                set("AETHER_TOR_DIRECT_SECS", v.to_string());
            }
            if let Some(v) = self.engine_tor_stall_secs {
                set("AETHER_TOR_STALL_SECS", v.to_string());
            }
            if let Some(v) = self.engine_tor_bridge_secs {
                set("AETHER_TOR_BRIDGE_SECS", v.to_string());
            }
            if let Some(ref check) = self.engine_tor_check {
                let t = check.trim();
                if !t.is_empty() {
                    set("AETHER_TOR_CHECK", t.to_string());
                }
            }
            if let Some(ref level) = self.engine_tor_log {
                let t = level.trim();
                if !t.is_empty() {
                    set("AETHER_TOR_LOG", t.to_string());
                }
            }
        }
        if self.engine_psiphon_mode != EnginePsiphonMode::Disabled {
            if let Some(v) = self.psiphon_ready_secs {
                set("AETHER_PSIPHON_READY_SECS", v.to_string());
            }
        }
        env
    }
}

#[cfg(any(target_os = "linux", target_os = "android", test))]
fn validate_mark(s: &str) -> Result<u32, String> {
    let t = s.trim();
    if t.is_empty() {
        return Err("empty mark".into());
    }
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        u32::from_str_radix(hex, 16).map_err(|_| format!("invalid fw_mark hex: {s}"))
    } else {
        t.parse::<u32>()
            .map_err(|_| format!("invalid fw_mark: {s}"))
    }
}

impl Default for ConnectionProfile {
    fn default() -> Self {
        Self {
            protocol: Protocol::Auto,
            scan_mode: ScanMode::Turbo,
            ip_version: IpVersion::V4,
            quick_reconnect: true,
            masque_http2: false,
            masque_noize: MasqueNoize::Firewall,
            wg_noize: WgNoize::Balanced,
            bind_address: default_bind_address(),
            http_proxy_address: None,
            upstream_proxy: None,
            wiw_peers: None,
            log_level: None,
            perf: None,
            capture_mode: CaptureMode::Proxy,
            dns_mode: DnsMode::Forward,
            tun_address: default_tun_address(),
            tun_dns: default_tun_dns(),
            dns_servers: None,
            route_block: Vec::new(),
            route_direct: Vec::new(),
            route_sniff: true,
            route_sniff_ms: None,
            auto_reprovision: true,
            zt_team: None,
            zt_access_email: None,
            zt_access_id: None,
            zt_access_secret: None,
            zt_access_token: None,
            zt_gateway: false,
            mim: false,
            mim_peers: None,
            quic_v2: true,
            fw_mark: None,
            engine_tor_mode: EngineTorMode::Disabled,
            engine_tor_bind: None,
            engine_tor_dir: None,
            engine_tor_bridges: Vec::new(),
            engine_tor_force_bridges: false,
            engine_tor_bridges_file: None,
            engine_tor_no_bridges: false,
            engine_tor_pt: None,
            engine_tor_pt_dir: None,
            engine_tor_country: None,
            engine_tor_direct_secs: None,
            engine_tor_stall_secs: None,
            engine_psiphon_mode: EnginePsiphonMode::Disabled,
            engine_psiphon_bind: None,
            psiphon_shape: PsiphonShape::Auto,
            psiphon_region: None,
            engine_tor_relays: None,
            engine_tor_relay_ports: None,
            exit_loc: None,
            exit_loc_secs: None,
            stats: false,
            stats_secs: None,
            max_clients: None,
            half_close_secs: None,
            tcp_keepalive_secs: None,
            tcp_connect_secs: None,
            gool_classic: false,
            gool_peer: None,
            nat64: None,
            peer: None,
            wg_peer: None,
            handshake_via: None,
            opener: None,
            h2_peer: None,
            masque_sni: None,
            ech: None,
            ech_dns: None,
            ech_domain: None,
            fragment: false,
            fragment_size: None,
            fragment_delay: None,
            no_data_check: false,
            validate_secs: None,
            startup_secs: None,
            reconnect_secs: None,
            tls_verify: false,
            insecure: false,
            tls_ciphers: None,
            tls13_ciphers: None,
            tls_groups: None,
            tls_key_shares: None,
            disable_grease: false,
            enable_grease_sigalgs: false,
            tls_sigalgs: None,
            tls_cert_compression: None,
            tls_alps: None,
            tls_trust_anchors: None,
            tls_server_padding: None,
            enable_ech_grease: false,
            disable_ocsp_stapling: false,
            disable_sct: false,
            disable_session_ticket: false,
            disable_extension_permutation: false,
            api_address: None,
            api_sni: None,
            api_host: None,
            config_path: None,
            wg_config_path: None,
            masque_config_path: None,
            routes_file: None,
            wg_keepalive: None,
            wg_no_profile_retry: false,
            wg_endpoint_cooldown_secs: None,
            wg_stale_secs: None,
            h2_keepalive_secs: None,
            h2_keepalive_timeout_secs: None,
            ironclad_port: None,
            masque_mtu: None,
            engine_tor_http: None,
            engine_tor_bridge_secs: None,
            engine_tor_check: None,
            engine_tor_log: None,
            engine_psiphon_http: None,
            psiphon_config: None,
            psiphon_cdn_ips: None,
            psiphon_cdn_sni: None,
            psiphon_cdn_sets: None,
            psiphon_dir: None,
            psiphon_bin: None,
            psiphon_server_entries: None,
            native_lib_dir: None,
            psiphon_ready_secs: None,
        }
    }
}

const STORE_FILE: &str = "profile.json";
const STORE_KEY: &str = "last_successful_profile";

pub fn load(app: &tauri::AppHandle) -> ConnectionProfile {
    use tauri_plugin_store::StoreExt;
    app.store(STORE_FILE)
        .ok()
        .and_then(|s| s.get(STORE_KEY))
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

fn socket_address(value: &str, field: &str) -> Result<std::net::SocketAddr, String> {
    let addr = value
        .trim()
        .parse::<std::net::SocketAddr>()
        .map_err(|_| format!("{field}: use a numeric IP:port (bracket IPv6), port 1–65535"))?;
    if addr.port() == 0 || value.contains('%') {
        return Err(format!(
            "{field}: use a numeric IP:port (bracket IPv6), port 1–65535"
        ));
    }
    Ok(addr)
}

fn peer_list(value: &str, field: &str) -> Result<(), String> {
    let entries = value.split(',').map(str::trim).collect::<Vec<_>>();
    if entries.is_empty() || entries.len() > 2 {
        return Err(format!(
            "{field}: provide at most two distinct numeric IP:port endpoints"
        ));
    }
    let mut ips = Vec::new();
    for entry in entries {
        let ip = socket_address(entry, field)?.ip().to_canonical();
        if ips.contains(&ip) {
            return Err(format!(
                "{field}: the two hops must use different IP addresses"
            ));
        }
        ips.push(ip);
    }
    Ok(())
}

fn listeners_collide(a: std::net::SocketAddr, b: std::net::SocketAddr) -> bool {
    let (a_ip, b_ip) = (a.ip().to_canonical(), b.ip().to_canonical());
    a.port() == b.port()
        && (a_ip == b_ip
        || (a_ip.is_ipv4() == b_ip.is_ipv4() && (a_ip.is_unspecified() || b_ip.is_unspecified()))
        || a.ip() == std::net::Ipv6Addr::UNSPECIFIED
        || b.ip() == std::net::Ipv6Addr::UNSPECIFIED)
}

fn exit_loc_tokens_ok(value: &str) -> bool {
    !value.trim().is_empty()
        && value.split(',').all(|raw| {
            let t = raw.trim();
            let t = t.strip_prefix('!').unwrap_or(t);
            t.len() == 2 && t.bytes().all(|b| b.is_ascii_alphabetic())
        })
}

fn domain_name_ok(value: &str) -> bool {
    let name = value.strip_suffix('.').unwrap_or(value);
    !name.is_empty()
        && name.len() <= 253
        && name.parse::<std::net::IpAddr>().is_err()
        && name.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        })
}

fn masque_sni_ok(value: &str) -> bool {
    let v = value.trim();
    if v.is_empty() || v.eq_ignore_ascii_case("auto") {
        return true;
    }
    v.split(',').all(|raw| {
        let name = raw.trim();
        !name.is_empty() && !name.eq_ignore_ascii_case("auto") && domain_name_ok(name)
    })
}

fn nat64_tokens_ok(value: &str) -> bool {
    let v = value.trim();
    if v.is_empty() || v.eq_ignore_ascii_case("auto") || v.eq_ignore_ascii_case("off") {
        return true;
    }
    v.split(',').all(|raw| {
        let t = raw.trim();
        if t.len() == 2 && t.bytes().all(|b| b.is_ascii_alphabetic()) {
            matches!(t.to_ascii_uppercase().as_str(), "NL" | "GB" | "FI" | "US")
        } else if let Some((addr, prefix)) = t.split_once('/') {
            prefix.trim() == "96"
                && addr
                    .trim()
                    .trim_start_matches('[')
                    .trim_end_matches(']')
                    .parse::<std::net::Ipv6Addr>()
                    .is_ok()
        } else {
            false
        }
    })
}

fn fragment_range_ok(value: &str) -> bool {
    let number = |s: &str| -> Option<u32> {
        let t = s.trim();
        if t.is_empty() || !t.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        t.parse::<u32>().ok()
    };
    match value.split_once('-') {
        Some((a, b)) => match (number(a), number(b)) {
            (Some(lo), Some(hi)) => lo > 0 && hi >= lo,
            _ => false,
        },
        None => number(value).is_some_and(|n| n > 0),
    }
}

fn base64_ok(value: &str) -> bool {
    let v = value.trim();
    !v.is_empty()
        && v.len() % 4 == 0
        && v.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/' || b == b'=')
}

fn ech_dns_ok(value: &str) -> bool {
    let v = value.trim();
    if v.is_empty() {
        return true;
    }
    let (base, params) = match v.split_once('@') {
        Some((b, p)) => (b, Some(p)),
        None => (v, None),
    };
    let rest = if let Some(r) = base
        .strip_prefix("udp://")
        .or_else(|| base.strip_prefix("tcp://"))
        .or_else(|| base.strip_prefix("https://"))
    {
        r
    } else {
        return false;
    };
    if rest.is_empty() || rest.chars().any(char::is_whitespace) {
        return false;
    }
    if let Some(p) = params {
        for part in p.split('@') {
            if let Some(addr) = part.strip_prefix("address=") {
                if addr.is_empty() {
                    return false;
                }
            } else if let Some(sni) = part.strip_prefix("sni=") {
                if !domain_name_ok(sni) {
                    return false;
                }
            } else {
                return false;
            }
        }
    }
    true
}

fn host_port_ok(value: &str, require_port: bool) -> bool {
    let v = value.trim();
    if v.is_empty() {
        return !require_port;
    }
    if v.starts_with('[') {
        let Some(close) = v.find(']') else {
            return false;
        };
        if v[1..close].parse::<std::net::Ipv6Addr>().is_err() {
            return false;
        }
        let rest = &v[close + 1..];
        if rest.is_empty() {
            return !require_port;
        }
        return rest
            .strip_prefix(':')
            .is_some_and(|p| p.parse::<u16>().is_ok_and(|n| n > 0));
    }
    if let Some((host, port)) = v.rsplit_once(':') {
        if host.contains(':') {
            return false;
        }
        if !(domain_name_ok(host) || host.parse::<std::net::Ipv4Addr>().is_ok()) {
            return false;
        }
        return port.parse::<u16>().is_ok_and(|n| n > 0);
    }
    !require_port && (domain_name_ok(v) || v.parse::<std::net::Ipv4Addr>().is_ok())
}

fn proxy_url_ok(value: &str) -> bool {
    let v = value.trim();
    if v.is_empty() || v.chars().any(char::is_whitespace) {
        return false;
    }
    let rest = if let Some(r) = v
        .strip_prefix("socks5://")
        .or_else(|| v.strip_prefix("socks5h://"))
        .or_else(|| v.strip_prefix("http://"))
    {
        r
    } else if v.contains("://") {
        return false;
    } else {
        v
    };
    let hostport = rest.rsplit_once('@').map(|(_, h)| h).unwrap_or(rest);
    host_port_ok(hostport, true)
}

fn colon_list_ok(value: &str) -> bool {
    let v = value.trim();
    !v.is_empty()
        && v.split(':')
            .all(|t| !t.is_empty() && !t.chars().any(char::is_whitespace))
}

fn cert_compression_ok(value: &str) -> bool {
    let v = value.trim();
    if v.is_empty() {
        return true;
    }
    let mut seen = Vec::new();
    for token in v.split(':') {
        if !matches!(token, "zlib" | "brotli" | "zstd") || seen.contains(&token) {
            return false;
        }
        seen.push(token);
    }
    true
}

fn trust_anchors_ok(value: &str) -> bool {
    let v = value.trim();
    !v.is_empty()
        && v.split(':').all(|id| {
            !id.is_empty()
                && id.split('.').all(|part| {
                    !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit())
                })
        })
}

fn sigalgs_ok(value: &str) -> bool {
    let v = value.trim();
    !v.is_empty()
        && v.split(':').all(|name| {
            !name.is_empty()
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_')
        })
}

fn cdn_sets_ok(value: &str) -> bool {
    const SETS: &[&str] = &[
        "cloudflare",
        "fastly",
        "cloudfront",
        "psiphon-akamai",
        "psiphon-bunny",
        "vercel",
        "github",
        "curated-fronting",
        "legacy-android-overrides",
    ];
    value
        .split([' ', '\t', '\n', '\r', ',', ';'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .all(|s| SETS.contains(&s.to_ascii_lowercase().as_str()))
}

pub fn validate(p: &ConnectionProfile) -> Result<(), String> {
    use std::net::IpAddr;
    let mut listeners = vec![(
        "bind_address",
        socket_address(&p.bind_address, "bind_address")?,
    )];
    if let Some(a) = p
        .http_proxy_address
        .as_deref()
        .filter(|s| !s.trim().is_empty())
    {
        listeners.push((
            "http_proxy_address",
            socket_address(a, "http_proxy_address")?,
        ));
    }
    if matches!(
        p.engine_tor_mode,
        EngineTorMode::Tor | EngineTorMode::TorReverse
    ) {
        let bind = p
            .engine_tor_bind
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("127.0.0.1:1820");
        listeners.push(("engine_tor_bind", socket_address(bind, "engine_tor_bind")?));
        if let Some(http) = p
            .engine_tor_http
            .as_deref()
            .filter(|s| !s.trim().is_empty())
        {
            listeners.push((
                "engine_tor_http",
                socket_address(http, "engine_tor_http")?,
            ));
        }
    }
    if matches!(
        p.engine_psiphon_mode,
        EnginePsiphonMode::Psiphon | EnginePsiphonMode::PsiphonReverse
    ) {
        let bind = p
            .engine_psiphon_bind
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("127.0.0.1:1821");
        listeners.push((
            "engine_psiphon_bind",
            socket_address(bind, "engine_psiphon_bind")?,
        ));
        if let Some(http) = p
            .engine_psiphon_http
            .as_deref()
            .filter(|s| !s.trim().is_empty())
        {
            listeners.push((
                "engine_psiphon_http",
                socket_address(http, "engine_psiphon_http")?,
            ));
        }
    }
    for (i, (name, addr)) in listeners.iter().enumerate() {
        for (other_name, other) in &listeners[..i] {
            if listeners_collide(*addr, *other) {
                return Err(format!(
                    "{name} conflicts with {other_name}; choose separate listener addresses/ports"
                ));
            }
        }
    }
    let needs_udp_to_warp = p.protocol == Protocol::Wireguard
        || (p.protocol == Protocol::Gool && p.gool_classic);
    if p.engine_tor_mode == EngineTorMode::TorReverse && needs_udp_to_warp {
        return Err(
            "tor-reverse requires MASQUE (forces HTTP/2, incompatible with WireGuard/gool-classic)"
                .into(),
        );
    }
    if p.engine_psiphon_mode == EnginePsiphonMode::PsiphonReverse && needs_udp_to_warp {
        return Err(
            "psiphon-reverse requires MASQUE (forces HTTP/2, incompatible with WireGuard/gool-classic)"
                .into(),
        );
    }
    if p.engine_psiphon_mode == EnginePsiphonMode::PsiphonOnly
        && p.engine_tor_mode != EngineTorMode::Disabled
    {
        return Err(
            "psiphon-only cannot be combined with engine Tor — both claim the primary listener"
                .into(),
        );
    }
    if p.engine_tor_mode == EngineTorMode::TorOnly
        && p.engine_psiphon_mode != EnginePsiphonMode::Disabled
    {
        return Err(
            "tor-only cannot be combined with engine Psiphon — both claim the primary listener"
                .into(),
        );
    }
    if p.engine_tor_mode == EngineTorMode::TorReverse
        && p.engine_psiphon_mode == EnginePsiphonMode::PsiphonReverse
    {
        return Err(
            "tor-reverse and psiphon-reverse cannot both run — each needs MASQUE as its sole outer tunnel".into(),
        );
    }
    let warp_active = p.engine_tor_mode != EngineTorMode::TorOnly
        && p.engine_psiphon_mode != EnginePsiphonMode::PsiphonOnly;
    if warp_active && p.protocol == Protocol::Gool {
        if p.gool_classic {
            if let Some(w) = p.wiw_peers.as_deref().filter(|s| !s.trim().is_empty()) {
                peer_list(w, "wiw_peers")?;
            }
        } else {
            if let Some(gp) = p
                .gool_peer
                .as_deref()
                .filter(|s| !s.trim().is_empty())
            {
                socket_address(gp, "gool_peer")?;
            }
            if let Some(n) = p.nat64.as_deref().filter(|s| !s.trim().is_empty()) {
                if !nat64_tokens_ok(n) {
                    return Err(
                        "nat64: use auto, off, NL/GB/FI/US countries, or IPv6 /96 prefixes".into(),
                    );
                }
            }
        }
    }
    if warp_active && p.mim && matches!(p.protocol, Protocol::Auto | Protocol::Masque) {
        if let Some(m) = p
            .mim_peers
            .as_deref()
            .filter(|s| !s.trim().is_empty() && !s.trim().eq_ignore_ascii_case("auto"))
        {
            peer_list(m, "mim_peers")?;
        }
    }
    for (field, value) in [
        ("peer", p.peer.as_deref()),
        ("wg_peer", p.wg_peer.as_deref()),
        ("h2_peer", p.h2_peer.as_deref()),
    ] {
        if let Some(v) = value.filter(|s| !s.trim().is_empty()) {
            socket_address(v, field)?;
        }
    }
    if let Some(sni) = p.masque_sni.as_deref().filter(|s| !s.trim().is_empty()) {
        if !masque_sni_ok(sni) {
            return Err(
                "masque_sni: use auto, one domain name, or a comma list of domain names".into(),
            );
        }
    }
    if let Some(ech) = p.ech.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        if !ech.eq_ignore_ascii_case("auto") && !base64_ok(ech) {
            return Err("ech: use auto or a base64 ECHConfigList".into());
        }
    }
    if let Some(dns) = p.ech_dns.as_deref().filter(|s| !s.trim().is_empty()) {
        if !ech_dns_ok(dns) {
            return Err(
                "ech_dns: use udp://ip[:port], tcp://ip[:port], or https://url with optional @address= and @sni="
                    .into(),
            );
        }
    }
    if let Some(domain) = p.ech_domain.as_deref().filter(|s| !s.trim().is_empty()) {
        if !domain_name_ok(domain.trim()) {
            return Err("ech_domain: use a domain name".into());
        }
    }
    for (field, value) in [
        ("fragment_size", p.fragment_size.as_deref()),
        ("fragment_delay", p.fragment_delay.as_deref()),
    ] {
        if let Some(v) = value.map(str::trim).filter(|s| !s.is_empty()) {
            if !fragment_range_ok(v) {
                return Err(format!("{field}: use a number or a range such as 8-16"));
            }
        }
    }
    if let Some(via) = p
        .handshake_via
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let region = via.len() == 2 && via.bytes().all(|b| b.is_ascii_alphabetic());
        if !region && !proxy_url_ok(via) {
            return Err(
                "handshake_via: use a two-letter region such as DE, or a socks5:// or http:// proxy URL"
                    .into(),
            );
        }
        if p.masque_http2 {
            return Err(
                "handshake_via hands an HTTP/3 connection over to this line, so it does not work with HTTP/2"
                    .into(),
            );
        }
        if p.ip_version == IpVersion::V6 {
            return Err("handshake_via needs IPv4 gateways, so it does not work with IPv6-only".into());
        }
        if !region
            && p.upstream_proxy
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty())
        {
            return Err(
                "handshake_via with a proxy does not combine with an upstream proxy".into(),
            );
        }
        if needs_udp_to_warp {
            return Err(
                "handshake_via works with MASQUE, gool over MASQUE or MiM, not WireGuard or classic gool"
                    .into(),
            );
        }
        if p.engine_tor_mode == EngineTorMode::TorReverse
            || p.engine_psiphon_mode == EnginePsiphonMode::PsiphonReverse
        {
            return Err(
                "handshake_via does not work with tor-reverse or psiphon-reverse".into(),
            );
        }
    }
    if let Some(v) = p.api_address.as_deref().filter(|s| !s.trim().is_empty()) {
        if !host_port_ok(v, false) {
            return Err("api_address: use an IP address or domain name, with or without a port".into());
        }
    }
    for (field, value) in [
        ("api_sni", p.api_sni.as_deref()),
        ("api_host", p.api_host.as_deref()),
    ] {
        if let Some(v) = value.map(str::trim).filter(|s| !s.is_empty()) {
            if !domain_name_ok(v) {
                return Err(format!("{field}: use a domain name"));
            }
        }
    }
    for (field, value) in [
        ("tls_ciphers", p.tls_ciphers.as_deref()),
        ("tls13_ciphers", p.tls13_ciphers.as_deref()),
        ("tls_groups", p.tls_groups.as_deref()),
        ("tls_key_shares", p.tls_key_shares.as_deref()),
    ] {
        if let Some(v) = value.map(str::trim).filter(|s| !s.is_empty()) {
            if !colon_list_ok(v) {
                return Err(format!("{field}: use colon-separated names with no spaces"));
            }
        }
    }
    if let Some(v) = p
        .tls_sigalgs
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if !sigalgs_ok(v) {
            return Err("tls_sigalgs: use colon-separated BoringSSL signature algorithm names".into());
        }
    }
    if let Some(v) = p
        .tls_cert_compression
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if !cert_compression_ok(v) {
            return Err("tls_cert_compression: use zlib, brotli and zstd, each once, separated by :".into());
        }
    }
    if let Some(v) = p
        .tls_trust_anchors
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if !trust_anchors_ok(v) {
            return Err("tls_trust_anchors: use colon-separated dotted-decimal IDs such as 11129.9.1".into());
        }
    }
    if let Some(mtu) = p.masque_mtu {
        if !(576..=1500).contains(&mtu) {
            return Err("masque_mtu: must be an integer from 576 to 1500".into());
        }
    }
    if let Some(port) = p.ironclad_port {
        if port == 0 {
            return Err("ironclad_port: must be an integer from 1 to 65535".into());
        }
    }
    if p.engine_tor_mode != EngineTorMode::Disabled {
        if let Some(check) = p
            .engine_tor_check
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            if !host_port_ok(check, true) {
                return Err("engine_tor_check: use host:port".into());
            }
        }
        if let Some(level) = p
            .engine_tor_log
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            if !matches!(level, "info" | "debug" | "trace") {
                return Err("engine_tor_log: use info, debug or trace".into());
            }
        }
    }
    if p.engine_psiphon_mode != EnginePsiphonMode::Disabled {
        if let Some(sets) = p
            .psiphon_cdn_sets
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            if !cdn_sets_ok(sets) {
                return Err(
                    "psiphon_cdn_sets: use cloudflare, fastly, cloudfront, psiphon-akamai, psiphon-bunny, vercel, github, curated-fronting or legacy-android-overrides"
                        .into(),
                );
            }
        }
    }
    if p.capture_mode != CaptureMode::Proxy {
        let (ip, prefix) = p
            .tun_address
            .split_once('/')
            .ok_or("tun_address: use IP/prefix")?;
        let ip = ip
            .parse::<IpAddr>()
            .map_err(|_| "tun_address: invalid IP")?;
        let prefix = prefix
            .parse::<u8>()
            .map_err(|_| "tun_address: invalid prefix")?;
        if prefix > if ip.is_ipv4() { 32 } else { 128 } {
            return Err("tun_address: invalid prefix".into());
        }
        p.tun_dns
            .parse::<IpAddr>()
            .map_err(|_| "tun_dns: invalid IP")?;
    }
    if p.route_sniff && p.route_sniff_ms.is_some_and(|n| n > 10_000) {
        return Err("route_sniff_ms: must be an integer from 0 to 10000".into());
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    if let Some(mark) = p.fw_mark.as_deref().filter(|s| !s.trim().is_empty()) {
        validate_mark(mark)?;
    }
    if p.engine_tor_mode != EngineTorMode::Disabled {
        let manual = p.engine_tor_bridges.iter().any(|s| !s.trim().is_empty())
            || p.engine_tor_bridges_file
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty());
        if (p.engine_tor_force_bridges && (manual || p.engine_tor_no_bridges))
            || (manual && p.engine_tor_no_bridges)
        {
            return Err("Tor bridge policies conflict: choose automatic fallback, force automatic, manual lines, or disabled".into());
        }
        if let Some(country) = p
            .engine_tor_country
            .as_deref()
            .filter(|s| !s.trim().is_empty())
        {
            if country.trim().len() != 2 || !country.trim().bytes().all(|b| b.is_ascii_alphabetic())
            {
                return Err("engine_tor_country: use a two-letter country code".into());
            }
        }
        if let Some(relays) = p
            .engine_tor_relays
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let t = relays.to_ascii_lowercase();
            if t != "auto" && t != "only" && t != "off" && t.parse::<u32>().is_err() {
                return Err("engine_tor_relays: use auto, only, off, or a number".into());
            }
        }
        if let Some(rp) = p
            .engine_tor_relay_ports
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            if rp != "web" && rp != "any" {
                return Err("engine_tor_relay_ports: use web or any".into());
            }
        }
    }
    if p.engine_psiphon_mode != EnginePsiphonMode::Disabled {
        if let Some(region) = p.psiphon_region.as_deref().filter(|s| !s.trim().is_empty()) {
            if region.trim().len() != 2 || !region.trim().bytes().all(|b| b.is_ascii_alphabetic()) {
                return Err("psiphon_region: use a two-letter country code".into());
            }
        }
    }
    if let Some(loc) = p
        .exit_loc
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if !exit_loc_tokens_ok(loc) {
            return Err(
                "exit_loc: comma-separated two-letter country codes, optional leading ! (e.g. \"DE,SE,!IR\")"
                    .into(),
            );
        }
    }
    Ok(())
}

pub fn save(app: &tauri::AppHandle, profile: &ConnectionProfile) {
    use tauri_plugin_store::StoreExt;
    if let Ok(store) = app.store(STORE_FILE) {
        if let Ok(value) = serde_json::to_value(profile) {
            store.set(STORE_KEY, value);
            let _ = store.save();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_omits_bind_flag() {
        let p = ConnectionProfile::default();
        let args = p.as_args();
        assert!(!args.iter().any(|a| a == "--bind"), "args={args:?}");
    }

    #[test]
    fn custom_port_emits_bind() {
        let p = ConnectionProfile {
            bind_address: "127.0.0.1:1919".into(),
            ..ConnectionProfile::default()
        };
        let args = p.as_args();
        let i = args
            .iter()
            .position(|a| a == "--bind")
            .expect("missing --bind");
        assert_eq!(args.get(i + 1).map(String::as_str), Some("127.0.0.1:1919"));
    }

    #[test]
    fn lan_bind_emits_bind() {
        let p = ConnectionProfile {
            bind_address: "0.0.0.0:1819".into(),
            ..ConnectionProfile::default()
        };
        let args = p.as_args();
        let i = args
            .iter()
            .position(|a| a == "--bind")
            .expect("missing --bind");
        assert_eq!(args.get(i + 1).map(String::as_str), Some("0.0.0.0:1819"));
    }

    #[test]
    fn lan_with_custom_port_emits_bind() {
        let p = ConnectionProfile {
            bind_address: "0.0.0.0:9999".into(),
            ..ConnectionProfile::default()
        };
        let args = p.as_args();
        let i = args
            .iter()
            .position(|a| a == "--bind")
            .expect("missing --bind");
        assert_eq!(args.get(i + 1).map(String::as_str), Some("0.0.0.0:9999"));
    }

    #[test]
    fn invalid_bind_is_not_forwarded() {
        let p = ConnectionProfile {
            bind_address: "127.0.0.1:".into(),
            ..ConnectionProfile::default()
        };
        let args = p.as_args();
        assert!(!args.iter().any(|a| a == "--bind"), "args={args:?}");
    }

    #[test]
    fn old_profile_json_gets_defaults() {
        let json = r#"{"protocol":"auto","scan_mode":"balanced","ip_version":"v4","quick_reconnect":true,"masque_http2":false}"#;
        let p: ConnectionProfile = serde_json::from_str(json).unwrap();
        assert_eq!(p.bind_address, "127.0.0.1:1819");
        assert_eq!(p.masque_noize, MasqueNoize::Firewall);
        assert_eq!(p.capture_mode, CaptureMode::Proxy);
        assert_eq!(p.dns_mode, DnsMode::Forward);
        assert_eq!(p.tun_address, "10.0.0.2/24");
        assert_eq!(p.tun_dns, "8.8.8.8");
        assert!(p.route_sniff);
        assert!(p.auto_reprovision);
        assert_eq!(p.route_sniff_ms, None);
    }

    #[test]
    fn default_omits_v15_flags() {
        let p = ConnectionProfile::default();
        let args = p.as_args();
        for flag in [
            "--dns",
            "--route-block",
            "--route-direct",
            "--team",
            "--access-id",
            "--access-secret",
            "--access-email",
            "--access-token",
            "--gateway",
            "--http-proxy",
        ] {
            assert!(
                !args.iter().any(|a| a == flag),
                "unexpected {flag} in {args:?}"
            );
        }
    }

    #[test]
    fn v15_flags_emitted_when_set() {
        let mut p = ConnectionProfile {
            dns_servers: Some("1.1.1.1,1.0.0.1".into()),
            ..ConnectionProfile::default()
        };
        p.route_block = vec!["blocked.example".into(), "10.0.0.0/8".into()];
        p.route_direct = vec!["full:bank.example".into()];
        p.zt_team = Some("my-org".into());
        p.zt_access_email = Some("me@example.com".into());
        p.zt_gateway = true;
        let args = p.as_args();

        let get = |flag: &str| -> Option<String> {
            args.iter()
                .position(|a| a == flag)
                .map(|i| args[i + 1].clone())
        };
        assert_eq!(get("--dns").as_deref(), Some("1.1.1.1,1.0.0.1"));
        assert_eq!(
            get("--route-block").as_deref(),
            Some("blocked.example,10.0.0.0/8")
        );
        assert_eq!(get("--route-direct").as_deref(), Some("full:bank.example"));
        assert_eq!(get("--team").as_deref(), Some("my-org"));
        assert_eq!(get("--access-email").as_deref(), Some("me@example.com"));
        assert!(args.iter().any(|a| a == "--gateway"));
    }

    #[test]
    fn default_emits_noize() {
        let p = ConnectionProfile::default();
        let args = p.as_args();
        let i = args
            .iter()
            .position(|a| a == "--noize")
            .expect("missing --noize");
        assert_eq!(args.get(i + 1).map(String::as_str), Some("firewall"));
    }

    #[test]
    fn http_proxy_never_reaches_engine() {
        for addr in ["127.0.0.1:1818", "0.0.0.0:1818"] {
            let p = ConnectionProfile {
                http_proxy_address: Some(addr.into()),
                ..ConnectionProfile::default()
            };
            let args = p.as_args();
            assert!(!args.iter().any(|a| a == "--http-proxy"), "args={args:?}");
        }
    }

    #[test]
    fn invalid_http_proxy_is_not_forwarded() {
        let p = ConnectionProfile {
            http_proxy_address: Some("127.0.0.1:".into()),
            ..ConnectionProfile::default()
        };
        let args = p.as_args();
        assert!(!args.iter().any(|a| a == "--http-proxy"), "args={args:?}");
    }

    #[test]
    fn default_omits_upstream() {
        let p = ConnectionProfile::default();
        assert!(!p.as_args().iter().any(|a| a == "--upstream"));
    }

    #[test]
    fn empty_upstream_is_not_forwarded() {
        let p = ConnectionProfile {
            upstream_proxy: Some("   ".into()),
            ..ConnectionProfile::default()
        };
        let args = p.as_args();
        assert!(!args.iter().any(|a| a == "--upstream"), "args={args:?}");
    }

    #[test]
    fn socks_upstream_emits_flag_with_credentials() {
        for v in [
            "socks5://127.0.0.1:1080",
            "socks5://user:pass@127.0.0.1:1080",
            "http://proxy.example:8080",
            "192.168.1.10:1080",
        ] {
            let p = ConnectionProfile {
                upstream_proxy: Some(v.into()),
                ..ConnectionProfile::default()
            };
            let args = p.as_args();
            let i = args
                .iter()
                .position(|a| a == "--upstream")
                .unwrap_or_else(|| panic!("missing --upstream for {v} in {:?}", args));
            assert_eq!(args.get(i + 1).map(String::as_str), Some(v));
        }
    }

    #[test]
    fn default_omits_wiw_peers() {
        let p = ConnectionProfile::default();
        assert!(!p.as_args().iter().any(|a| a == "--wiw-peers"));
    }

    #[test]
    fn wiw_peers_only_for_classic_gool() {
        for proto in [Protocol::Auto, Protocol::Masque, Protocol::Wireguard] {
            let mut p = ConnectionProfile {
                protocol: proto.clone(),
                ..ConnectionProfile::default()
            };
            p.wiw_peers = Some("162.159.192.1:2408".into());
            assert!(
                !p.as_args().iter().any(|a| a == "--wiw-peers"),
                "emitted for {proto:?}"
            );
        }
        let mut modern = ConnectionProfile {
            protocol: Protocol::Gool,
            ..ConnectionProfile::default()
        };
        modern.wiw_peers = Some("162.159.192.1:2408".into());
        assert!(!modern.as_args().iter().any(|a| a == "--wiw-peers"));
        modern.gool_classic = true;
        assert!(modern.as_args().iter().any(|a| a == "--wiw-peers"));
    }

    #[test]
    fn gool_wiw_peers_emitted_and_normalized() {
        let mut p = ConnectionProfile {
            protocol: Protocol::Gool,
            gool_classic: true,
            ..ConnectionProfile::default()
        };
        p.wiw_peers = Some(" 162.159.192.1:2408, 188.114.96.1:2408 ".into());
        let args = p.as_args();
        assert!(args.contains(&"--gool-classic".into()));
        let i = args
            .iter()
            .position(|a| a == "--wiw-peers")
            .expect("missing --wiw-peers");
        assert_eq!(
            args.get(i + 1).map(String::as_str),
            Some("162.159.192.1:2408,188.114.96.1:2408")
        );
    }

    #[test]
    fn gool_single_wiw_hop_emitted() {
        let mut p = ConnectionProfile {
            protocol: Protocol::Gool,
            gool_classic: true,
            ..ConnectionProfile::default()
        };
        p.wiw_peers = Some("162.159.192.1:2408".into());
        let args = p.as_args();
        let i = args
            .iter()
            .position(|a| a == "--wiw-peers")
            .expect("missing --wiw-peers");
        assert_eq!(
            args.get(i + 1).map(String::as_str),
            Some("162.159.192.1:2408")
        );
    }

    #[test]
    fn gool_wiw_peer_without_port_is_dropped() {
        let mut p = ConnectionProfile {
            protocol: Protocol::Gool,
            gool_classic: true,
            ..ConnectionProfile::default()
        };
        p.wiw_peers = Some("162.159.192.1:2408,188.114.96.1".into());
        assert!(!p.as_args().iter().any(|a| a == "--wiw-peers"));
    }

    #[test]
    fn modern_gool_emits_peer_and_nat64() {
        let mut p = ConnectionProfile {
            protocol: Protocol::Gool,
            gool_peer: Some("162.159.192.1:2408".into()),
            nat64: Some("GB".into()),
            ..ConnectionProfile::default()
        };
        let args = p.as_args();
        assert!(args.contains(&"--gool".into()));
        assert!(!args.contains(&"--gool-classic".into()));
        let get = |flag: &str| {
            args.iter()
                .position(|a| a == flag)
                .map(|i| args[i + 1].clone())
        };
        assert_eq!(get("--gool-peer").as_deref(), Some("162.159.192.1:2408"));
        assert_eq!(get("--nat64").as_deref(), Some("GB"));
        assert!(validate(&p).is_ok());
        p.nat64 = Some("XX".into());
        assert!(validate(&p).is_err());
        p.nat64 = Some("2a00:1098:2b::1:0:0/96".into());
        assert!(validate(&p).is_ok());
        p.nat64 = Some("off".into());
        assert!(validate(&p).is_ok());
    }

    #[test]
    fn handshake_via_and_opener_emit_and_validate() {
        let mut p = ConnectionProfile {
            handshake_via: Some("DE".into()),
            opener: Some(Opener::Stun),
            ..ConnectionProfile::default()
        };
        let args = p.as_args();
        let get = |flag: &str| {
            args.iter()
                .position(|a| a == flag)
                .map(|i| args[i + 1].clone())
        };
        assert_eq!(get("--handshake-via").as_deref(), Some("DE"));
        assert_eq!(get("--opener").as_deref(), Some("stun"));
        assert!(validate(&p).is_ok());
        p.masque_http2 = true;
        assert!(validate(&p).is_err());
        p.masque_http2 = false;
        p.ip_version = IpVersion::V6;
        assert!(validate(&p).is_err());
        p.ip_version = IpVersion::V4;
        p.protocol = Protocol::Wireguard;
        assert!(validate(&p).is_err());
        p.protocol = Protocol::Gool;
        p.gool_classic = true;
        assert!(validate(&p).is_err());
        p.gool_classic = false;
        assert!(validate(&p).is_ok());
        p.handshake_via = Some("socks5://127.0.0.1:1080".into());
        assert!(validate(&p).is_ok());
        p.upstream_proxy = Some("socks5://127.0.0.1:1081".into());
        assert!(validate(&p).is_err());
        p.upstream_proxy = None;
        p.handshake_via = Some("bogus".into());
        assert!(validate(&p).is_err());
        p.handshake_via = None;
        p.opener = Some(Opener::Auto);
        assert!(!p.as_args().iter().any(|a| a == "--opener"));
    }

    #[test]
    fn masque_sni_ech_and_api_options_validate() {
        let mut p = ConnectionProfile {
            masque_sni: Some("www.cloudflare.com,cdnjs.cloudflare.com".into()),
            ech: Some("auto".into()),
            ech_dns: Some("https://doq.dns4all.eu/dns-query@address=2.2.2.2@sni=google.com".into()),
            ech_domain: Some("cloudflare-ech.com".into()),
            api_address: Some("162.159.137.105".into()),
            api_sni: Some("api.devices.cloudflare.com".into()),
            api_host: Some("api.cloudflareclient.com".into()),
            ..ConnectionProfile::default()
        };
        assert!(validate(&p).is_ok(), "{:?}", validate(&p));
        let args = p.as_args();
        let get = |flag: &str| {
            args.iter()
                .position(|a| a == flag)
                .map(|i| args[i + 1].clone())
        };
        assert_eq!(get("--masque-sni").as_deref(), Some("www.cloudflare.com,cdnjs.cloudflare.com"));
        assert_eq!(get("--ech").as_deref(), Some("auto"));
        assert_eq!(get("--api-address").as_deref(), Some("162.159.137.105"));
        assert_eq!(get("--api-sni").as_deref(), Some("api.devices.cloudflare.com"));
        assert_eq!(get("--api-host").as_deref(), Some("api.cloudflareclient.com"));
        p.masque_sni = Some("auto,www.cloudflare.com".into());
        assert!(validate(&p).is_err());
        p.masque_sni = Some("162.159.192.1".into());
        assert!(validate(&p).is_err());
        p.masque_sni = Some("auto".into());
        assert!(validate(&p).is_ok());
        p.ech = Some("not base64!".into());
        assert!(validate(&p).is_err());
        p.ech = Some("AEn+DQBFKwAgACABWIHUGj4u+SBjywIA".into());
        assert!(validate(&p).is_ok());
        p.ech_dns = Some("ftp://1.1.1.1".into());
        assert!(validate(&p).is_err());
        p.ech_dns = Some("udp://1.1.1.1".into());
        assert!(validate(&p).is_ok());
        p.api_sni = Some("162.159.137.105".into());
        assert!(validate(&p).is_err());
        p.api_sni = None;
        p.api_address = Some("188.114.97.6:2053".into());
        assert!(validate(&p).is_ok());
        p.api_address = Some("[2606:4700:7::a29f:8969]:443".into());
        assert!(validate(&p).is_ok());
        p.api_address = Some("bad host".into());
        assert!(validate(&p).is_err());
    }

    #[test]
    fn tls_fingerprint_options_emit_and_validate() {
        let mut p = ConnectionProfile {
            tls_verify: true,
            insecure: true,
            tls_ciphers: Some("ECDHE-ECDSA-AES128-GCM-SHA256:ECDHE-RSA-AES128-GCM-SHA256".into()),
            tls13_ciphers: Some("TLS_AES_128_GCM_SHA256:TLS_CHACHA20_POLY1305_SHA256".into()),
            tls_groups: Some("X25519MLKEM768:X25519:P-256".into()),
            tls_key_shares: Some("X25519:P-256".into()),
            disable_grease: true,
            enable_grease_sigalgs: true,
            tls_sigalgs: Some("ecdsa_secp256r1_sha256:rsa_pss_rsae_sha256".into()),
            tls_cert_compression: Some("brotli".into()),
            tls_alps: Some(TlsAlps::New),
            tls_trust_anchors: Some("11129.9.1:11129.9.4".into()),
            tls_server_padding: Some(6000),
            enable_ech_grease: true,
            disable_ocsp_stapling: true,
            disable_sct: true,
            disable_session_ticket: true,
            disable_extension_permutation: true,
            ..ConnectionProfile::default()
        };
        assert!(validate(&p).is_ok(), "{:?}", validate(&p));
        let args = p.as_args();
        for flag in [
            "--tls-verify",
            "--insecure",
            "--disable-grease",
            "--enable-grease-sigalgs",
            "--enable-ech-grease",
            "--disable-ocsp-stapling",
            "--disable-sct",
            "--disable-session-ticket",
            "--disable-extension-permutation",
        ] {
            assert!(args.contains(&flag.into()), "missing {flag}");
        }
        let get = |flag: &str| {
            args.iter()
                .position(|a| a == flag)
                .map(|i| args[i + 1].clone())
        };
        assert_eq!(get("--tls-alps").as_deref(), Some("new"));
        assert_eq!(get("--tls-server-padding").as_deref(), Some("6000"));
        assert_eq!(get("--tls-cert-compression").as_deref(), Some("brotli"));
        p.tls_cert_compression = Some("zlib:zlib".into());
        assert!(validate(&p).is_err());
        p.tls_cert_compression = Some("zlib:brotli:zstd".into());
        assert!(validate(&p).is_ok());
        p.tls_trust_anchors = Some("not-an-id".into());
        assert!(validate(&p).is_err());
        p.tls_trust_anchors = Some("11129.9.1".into());
        assert!(validate(&p).is_ok());
        p.tls_sigalgs = Some("bad name".into());
        assert!(validate(&p).is_err());
        p.tls_sigalgs = None;
        p.tls_groups = Some("P-256::X25519".into());
        assert!(validate(&p).is_err());
        p.tls_groups = None;
        p.tls_alps = Some(TlsAlps::Old);
        assert!(args_contains(&p.as_args(), "--tls-alps", "old"));
    }

    fn args_contains(args: &[String], flag: &str, value: &str) -> bool {
        args.windows(2).any(|w| w[0] == flag && w[1] == value)
    }

    #[test]
    fn fragment_and_timing_options_emit() {
        let mut p = ConnectionProfile {
            fragment: true,
            fragment_size: Some("8-16".into()),
            fragment_delay: Some("2-10".into()),
            no_data_check: true,
            validate_secs: Some(15),
            startup_secs: Some(45),
            reconnect_secs: Some(4),
            h2_peer: Some("162.159.192.1:443".into()),
            peer: Some("162.159.196.1:443".into()),
            wg_peer: Some("162.159.192.1:2408".into()),
            wg_keepalive: Some(10),
            wg_no_profile_retry: true,
            ..ConnectionProfile::default()
        };
        assert!(validate(&p).is_ok(), "{:?}", validate(&p));
        let args = p.as_args();
        for flag in ["--fragment", "--no-data-check", "--no-profile-retry"] {
            assert!(args.contains(&flag.into()), "missing {flag}");
        }
        for (flag, value) in [
            ("--fragment-size", "8-16"),
            ("--fragment-delay", "2-10"),
            ("--validate-secs", "15"),
            ("--startup-secs", "45"),
            ("--reconnect-secs", "4"),
            ("--h2-peer", "162.159.192.1:443"),
            ("--peer", "162.159.196.1:443"),
            ("--wg-peer", "162.159.192.1:2408"),
            ("--keepalive", "10"),
        ] {
            assert!(args_contains(&args, flag, value), "missing {flag} {value}");
        }
        p.fragment_size = Some("16-8".into());
        assert!(validate(&p).is_err());
        p.fragment_size = Some("abc".into());
        assert!(validate(&p).is_err());
        p.fragment_size = Some("16".into());
        assert!(validate(&p).is_ok());
        p.h2_peer = Some("not-a-peer".into());
        assert!(validate(&p).is_err());
    }

    #[test]
    fn config_paths_routes_and_env_tunings_emit() {
        let mut p = ConnectionProfile {
            config_path: Some("/data/aether.toml".into()),
            wg_config_path: Some("/data/wg.toml".into()),
            masque_config_path: Some("/data/masque.toml".into()),
            routes_file: Some("/data/routes.conf".into()),
            wg_endpoint_cooldown_secs: Some(120),
            wg_stale_secs: Some(20),
            h2_keepalive_secs: Some(10),
            h2_keepalive_timeout_secs: Some(15),
            ironclad_port: Some(8080),
            masque_mtu: Some(1400),
            ..ConnectionProfile::default()
        };
        assert!(validate(&p).is_ok(), "{:?}", validate(&p));
        let args = p.as_args();
        for (flag, value) in [
            ("--config", "/data/aether.toml"),
            ("--wg-config", "/data/wg.toml"),
            ("--masque-config", "/data/masque.toml"),
            ("--routes", "/data/routes.conf"),
        ] {
            assert!(args_contains(&args, flag, value), "missing {flag}");
        }
        let env = p.environment();
        let get = |key: &str| {
            env.iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v.clone())
        };
        assert_eq!(get("AETHER_WG_ENDPOINT_COOLDOWN_SECS").as_deref(), Some("120"));
        assert_eq!(get("AETHER_WG_STALE_SECS").as_deref(), Some("20"));
        assert_eq!(get("AETHER_MASQUE_H2_KEEPALIVE_SECS").as_deref(), Some("10"));
        assert_eq!(get("AETHER_MASQUE_H2_KEEPALIVE_TIMEOUT_SECS").as_deref(), Some("15"));
        assert_eq!(get("AETHER_IRONCLAD_PORT").as_deref(), Some("8080"));
        assert_eq!(get("AETHER_MASQUE_MTU").as_deref(), Some("1400"));
        p.masque_mtu = Some(500);
        assert!(validate(&p).is_err());
        p.masque_mtu = Some(1501);
        assert!(validate(&p).is_err());
        p.masque_mtu = Some(1500);
        p.ironclad_port = Some(0);
        assert!(validate(&p).is_err());
    }

    #[test]
    fn tor_and_psiphon_extended_options_emit() {
        let mut p = ConnectionProfile {
            engine_tor_mode: EngineTorMode::Tor,
            engine_tor_http: Some("127.0.0.1:1822".into()),
            engine_tor_bridge_secs: Some(300),
            engine_tor_check: Some("check.torproject.org:443".into()),
            engine_tor_log: Some("debug".into()),
            engine_psiphon_mode: EnginePsiphonMode::Psiphon,
            engine_psiphon_http: Some("127.0.0.1:1823".into()),
            psiphon_config: Some("/data/psiphon.json".into()),
            psiphon_cdn_ips: Some("104.16.0.1,104.16.0.2".into()),
            psiphon_cdn_sni: Some("cdn.example.com".into()),
            psiphon_cdn_sets: Some("cloudflare,fastly".into()),
            psiphon_dir: Some("/data/psiphon".into()),
            psiphon_bin: Some("/opt/psiphon".into()),
            psiphon_server_entries: Some("/data/entries.json".into()),
            native_lib_dir: Some("/data/lib".into()),
            psiphon_ready_secs: Some(240),
            ..ConnectionProfile::default()
        };
        assert!(validate(&p).is_ok(), "{:?}", validate(&p));
        let args = p.as_args();
        for (flag, value) in [
            ("--tor-http", "127.0.0.1:1822"),
            ("--psiphon-http", "127.0.0.1:1823"),
            ("--psiphon-config", "/data/psiphon.json"),
            ("--psiphon-cdn-ips", "104.16.0.1,104.16.0.2"),
            ("--psiphon-cdn-sni", "cdn.example.com"),
            ("--psiphon-cdn-sets", "cloudflare,fastly"),
            ("--psiphon-dir", "/data/psiphon"),
            ("--psiphon-bin", "/opt/psiphon"),
            ("--psiphon-server-entries", "/data/entries.json"),
            ("--native-lib-dir", "/data/lib"),
        ] {
            assert!(args_contains(&args, flag, value), "missing {flag}");
        }
        let env = p.environment();
        let get = |key: &str| {
            env.iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v.clone())
        };
        assert_eq!(get("AETHER_TOR_BRIDGE_SECS").as_deref(), Some("300"));
        assert_eq!(get("AETHER_TOR_CHECK").as_deref(), Some("check.torproject.org:443"));
        assert_eq!(get("AETHER_TOR_LOG").as_deref(), Some("debug"));
        assert_eq!(get("AETHER_PSIPHON_READY_SECS").as_deref(), Some("240"));
        p.psiphon_cdn_sets = Some("bogus-set".into());
        assert!(validate(&p).is_err());
        p.psiphon_cdn_sets = Some("cloudflare, psiphon-bunny".into());
        assert!(validate(&p).is_ok());
        p.engine_tor_log = Some("trace".into());
        assert!(validate(&p).is_ok());
        p.engine_tor_log = Some("loud".into());
        assert!(validate(&p).is_err());
        p.engine_tor_log = None;
        p.engine_tor_check = Some("no-port".into());
        assert!(validate(&p).is_err());
        p.engine_tor_check = None;
        p.engine_tor_http = Some("127.0.0.1:1819".into());
        assert!(validate(&p).is_err());
    }

    #[test]
    fn default_omits_new_flags() {
        let args = ConnectionProfile::default().as_args();
        for f in [
            "--mim",
            "--mim-peers",
            "--no-quic-v2",
            "--tor",
            "--tor-reverse",
            "--tor-only",
            "--mark",
            "--gool-classic",
            "--gool-peer",
            "--nat64",
            "--peer",
            "--wg-peer",
            "--handshake-via",
            "--opener",
            "--h2-peer",
            "--masque-sni",
            "--ech",
            "--ech-dns",
            "--ech-domain",
            "--fragment",
            "--fragment-size",
            "--fragment-delay",
            "--no-data-check",
            "--validate-secs",
            "--startup-secs",
            "--reconnect-secs",
            "--tls-verify",
            "--insecure",
            "--tls-ciphers",
            "--tls13-ciphers",
            "--tls-groups",
            "--tls-key-shares",
            "--disable-grease",
            "--enable-grease-sigalgs",
            "--tls-sigalgs",
            "--tls-cert-compression",
            "--tls-alps",
            "--tls-trust-anchors",
            "--tls-server-padding",
            "--enable-ech-grease",
            "--disable-ocsp-stapling",
            "--disable-sct",
            "--disable-session-ticket",
            "--disable-extension-permutation",
            "--api-address",
            "--api-sni",
            "--api-host",
            "--config",
            "--wg-config",
            "--masque-config",
            "--routes",
            "--keepalive",
            "--no-profile-retry",
            "--tor-http",
            "--psiphon-http",
            "--psiphon-config",
            "--psiphon-cdn-ips",
            "--psiphon-cdn-sni",
            "--psiphon-cdn-sets",
            "--psiphon-dir",
            "--psiphon-bin",
            "--psiphon-server-entries",
            "--native-lib-dir",
        ] {
            assert!(!args.iter().any(|a| a == f), "unexpected {f} in {args:?}");
        }
    }

    #[test]
    fn mim_emits_and_omits_when_not_masque() {
        let mut p = ConnectionProfile {
            mim: true,
            ..ConnectionProfile::default()
        };
        assert!(p.as_args().iter().any(|a| a == "--mim"));
        p.protocol = Protocol::Masque;
        assert!(p.as_args().iter().any(|a| a == "--mim"));
        p.protocol = Protocol::Wireguard;
        assert!(
            !p.as_args().iter().any(|a| a == "--mim"),
            "mim leaked for wg"
        );
        p.protocol = Protocol::Gool;
        assert!(
            !p.as_args().iter().any(|a| a == "--mim"),
            "mim leaked for gool"
        );
    }

    #[test]
    fn mim_peers_auto_and_list() {
        let mut p = ConnectionProfile {
            mim: true,
            ..ConnectionProfile::default()
        };
        p.mim_peers = Some("auto".into());
        let args = p.as_args();
        let i = args
            .iter()
            .position(|a| a == "--mim-peers")
            .expect("missing --mim-peers for auto");
        assert_eq!(args[i + 1], "auto");
        p.mim_peers = Some(" 162.159.192.1:2408, 188.114.96.1:2408 ".into());
        let args = p.as_args();
        let i = args.iter().position(|a| a == "--mim-peers").unwrap();
        assert_eq!(args[i + 1], "162.159.192.1:2408,188.114.96.1:2408");
        p.mim_peers = Some("162.159.192.1:2408".into());
        assert!(p.as_args().iter().any(|a| a == "--mim-peers"));
        p.mim_peers = Some("162.159.192.1".into());
        assert!(!p.as_args().iter().any(|a| a == "--mim-peers"));
    }

    #[test]
    fn quic_v2_default_omits_flag() {
        let p = ConnectionProfile::default();
        assert!(p.quic_v2);
        assert!(!p.as_args().iter().any(|a| a == "--no-quic-v2"));
    }

    #[test]
    fn quic_v2_false_emits_no_quic() {
        let mut p = ConnectionProfile {
            quic_v2: false,
            ..ConnectionProfile::default()
        };
        assert!(p.as_args().iter().any(|a| a == "--no-quic-v2"));
        p.masque_http2 = true;
        assert!(!p.as_args().iter().any(|a| a == "--no-quic-v2"));
    }

    #[test]
    fn fw_mark_validate() {
        assert!(validate_mark("100").is_ok());
        assert!(validate_mark("0x64").is_ok());
        assert!(validate_mark("0XFF").is_ok());
        assert!(validate_mark("abc").is_err());
        assert!(validate_mark("").is_err());
    }

    #[test]
    fn engine_tor_mode_json_round_trip() {
        for (mode, name) in [
            (EngineTorMode::Disabled, "disabled"),
            (EngineTorMode::Tor, "tor"),
            (EngineTorMode::TorReverse, "tor-reverse"),
            (EngineTorMode::TorOnly, "tor-only"),
        ] {
            let json = serde_json::to_value(&mode).unwrap();
            assert_eq!(json, serde_json::json!(name));
            assert_eq!(serde_json::from_value::<EngineTorMode>(json).unwrap(), mode);
            let profile = ConnectionProfile {
                engine_tor_mode: mode.clone(),
                ..ConnectionProfile::default()
            };
            let json = serde_json::to_value(&profile).unwrap();
            assert_eq!(json["engine_tor_mode"], name);
            assert_eq!(
                serde_json::from_value::<ConnectionProfile>(json).unwrap(),
                profile
            );
        }
    }

    #[test]
    fn engine_tor_mode_legacy_aliases_serialize_canonically() {
        for (legacy, canonical) in [("tor_reverse", "tor-reverse"), ("tor_only", "tor-only")] {
            let mut json = serde_json::to_value(ConnectionProfile::default()).unwrap();
            json["engine_tor_mode"] = serde_json::json!(legacy);
            let profile: ConnectionProfile = serde_json::from_value(json).unwrap();
            assert_eq!(
                serde_json::to_value(profile).unwrap()["engine_tor_mode"],
                canonical
            );
        }
    }

    #[test]
    fn engine_tor_modes_emit_correct_flag() {
        let mut p = ConnectionProfile::default();
        for (mode, flag) in [
            (EngineTorMode::Tor, "--tor"),
            (EngineTorMode::TorReverse, "--tor-reverse"),
            (EngineTorMode::TorOnly, "--tor-only"),
        ] {
            p.engine_tor_mode = mode;
            assert!(p.as_args().iter().any(|a| a == flag), "missing {flag}");
        }
        p.engine_tor_mode = EngineTorMode::Disabled;
        assert!(!p.as_args().iter().any(|a| a == "--tor"));
        assert!(!p.as_args().iter().any(|a| a == "--tor-reverse"));
        assert!(!p.as_args().iter().any(|a| a == "--tor-only"));
    }

    #[test]
    fn tor_reverse_rejects_wg_and_classic_gool() {
        let mut p = ConnectionProfile {
            engine_tor_mode: EngineTorMode::TorReverse,
            ..ConnectionProfile::default()
        };
        p.protocol = Protocol::Wireguard;
        assert!(validate(&p).is_err());
        p.protocol = Protocol::Gool;
        assert!(validate(&p).is_ok());
        p.gool_classic = true;
        assert!(validate(&p).is_err());
        p.gool_classic = false;
        p.protocol = Protocol::Masque;
        assert!(validate(&p).is_ok());
    }

    #[test]
    fn bridge_policies_emit_supported_cli_forms() {
        let mut p = ConnectionProfile {
            engine_tor_mode: EngineTorMode::Tor,
            ..ConnectionProfile::default()
        };
        let baseline = p.as_args();
        assert!(!baseline
            .iter()
            .any(|a| a == "--tor-bridges" || a == "--tor-bridge" || a == "--no-tor-bridges"));
        p.engine_tor_force_bridges = true;
        assert!(validate(&p).is_ok());
        let args = p.as_args();
        assert_eq!(
            args.len(),
            baseline.len() + 1,
            "force auto must be valueless"
        );
        assert!(args.contains(&"--tor-bridges".into()));
        p.engine_tor_force_bridges = false;
        p.engine_tor_bridges = vec![" line one ".into(), "".into(), "line two".into()];
        assert!(validate(&p).is_ok());
        let args = p.as_args();
        let lines: Vec<_> = args
            .windows(2)
            .filter(|w| w[0] == "--tor-bridge")
            .map(|w| w[1].as_str())
            .collect();
        assert_eq!(lines, ["line one", "line two"]);
        p.engine_tor_bridges.clear();
        p.engine_tor_no_bridges = true;
        assert!(validate(&p).is_ok());
        assert!(p.as_args().contains(&"--no-tor-bridges".into()));
    }

    #[test]
    fn bridge_file_is_forwarded_and_policies_still_conflict() {
        let mut p = ConnectionProfile {
            engine_tor_bridges_file: Some("C:/bridges.txt".into()),
            engine_tor_mode: EngineTorMode::Tor,
            ..ConnectionProfile::default()
        };
        assert!(validate(&p).is_ok());
        let args = p.as_args();
        assert!(args.contains(&"--tor-bridge-file".into()));
        assert!(args.contains(&"C:/bridges.txt".into()));
        p.engine_tor_bridges_file = Some("  ".into());
        assert!(validate(&p).is_ok());
        assert!(!p.as_args().contains(&"--tor-bridge-file".into()));
        p.engine_tor_bridges_file = Some("C:/bridges.txt".into());
        p.engine_tor_no_bridges = true;
        assert!(validate(&p).is_err());
        p.engine_tor_no_bridges = false;
        p.engine_tor_force_bridges = true;
        assert!(validate(&p).is_err());
    }

    #[test]
    fn psiphon_modes_emit_flags_and_enforce_exclusions() {
        let mut p = ConnectionProfile {
            engine_psiphon_mode: EnginePsiphonMode::Psiphon,
            ..ConnectionProfile::default()
        };
        assert!(validate(&p).is_ok());
        let args = p.as_args();
        assert!(args.contains(&"--psiphon".into()));
        p.engine_psiphon_bind = Some("127.0.0.1:1819".into());
        assert!(validate(&p).is_err());
        p.engine_psiphon_bind = None;
        p.engine_psiphon_mode = EnginePsiphonMode::PsiphonReverse;
        p.protocol = Protocol::Wireguard;
        assert!(validate(&p).is_err());
        p.protocol = Protocol::Masque;
        assert!(validate(&p).is_ok());
        p.engine_tor_mode = EngineTorMode::TorReverse;
        assert!(validate(&p).is_err());
        p.engine_tor_mode = EngineTorMode::Disabled;
        p.engine_psiphon_mode = EnginePsiphonMode::PsiphonOnly;
        assert!(validate(&p).is_ok());
        p.engine_tor_mode = EngineTorMode::TorOnly;
        assert!(validate(&p).is_err());
        p.engine_tor_mode = EngineTorMode::Tor;
        assert!(validate(&p).is_err());
    }

    #[test]
    fn relays_and_exit_loc_format() {
        let mut p = ConnectionProfile {
            engine_tor_mode: EngineTorMode::Tor,
            engine_tor_relays: Some("bogus".into()),
            ..ConnectionProfile::default()
        };
        assert!(validate(&p).is_err());
        p.engine_tor_relays = Some("only".into());
        p.engine_tor_relay_ports = Some("any".into());
        assert!(validate(&p).is_ok());
        let args = p.as_args();
        assert!(args.windows(2).any(|w| w == ["--tor-relays", "only"]));
        assert!(args.windows(2).any(|w| w == ["--tor-relay-ports", "any"]));
        p.exit_loc = Some("Germany".into());
        assert!(validate(&p).is_err());
        p.exit_loc = Some("DE,!IR".into());
        p.exit_loc_secs = Some(300);
        p.stats = true;
        assert!(validate(&p).is_ok());
        let args = p.as_args();
        assert!(args.windows(2).any(|w| w == ["--exit-loc", "DE,!IR"]));
        assert!(args.windows(2).any(|w| w == ["--exit-loc-secs", "300"]));
        assert!(args.contains(&"--stats".into()));
    }

    #[test]
    fn active_listeners_require_numeric_distinct_sockets() {
        let mut p = ConnectionProfile::default();
        for bind in [
            "localhost:1819",
            "127.0.0.1:0",
            "[fe80::1%3]:1819",
            "127.0.0.1:65536",
        ] {
            p.bind_address = bind.into();
            assert!(validate(&p).is_err(), "{bind}");
        }
        p.bind_address = "127.0.0.1:1819".into();
        for bind in [
            "127.0.0.1:1819",
            "0.0.0.0:1819",
            "[::]:1819",
            "[::ffff:127.0.0.1]:1819",
        ] {
            p.http_proxy_address = Some(bind.into());
            assert!(validate(&p).is_err(), "collision {bind}");
        }
        p.http_proxy_address = Some("127.0.0.2:1819".into());
        assert!(validate(&p).is_ok());
        p.engine_tor_mode = EngineTorMode::Tor;
        p.engine_tor_bind = Some("127.0.0.1:1819".into());
        assert!(validate(&p).is_err());
        p.engine_tor_mode = EngineTorMode::TorOnly;
        assert!(validate(&p).is_ok());
        assert!(!p.as_args().contains(&"--tor-bind".into()));
    }

    #[test]
    fn peer_validation_limits_two_distinct_numeric_ips_when_active() {
        let mut p = ConnectionProfile {
            mim: true,
            ..ConnectionProfile::default()
        };
        for peers in [
            "example.com:443",
            "1.1.1.1:443,2.2.2.2:443,3.3.3.3:443",
            "1.1.1.1:443,1.1.1.1:8443",
            "1.1.1.1:443,[::ffff:1.1.1.1]:443",
            "[::1]:443,[0:0:0:0:0:0:0:1]:444",
            "1.1.1.1:443,",
        ] {
            p.mim_peers = Some(peers.into());
            assert!(validate(&p).is_err(), "{peers}");
            p.protocol = Protocol::Gool;
            p.gool_classic = true;
            p.wiw_peers = Some(peers.into());
            assert!(validate(&p).is_err(), "{peers}");
            p.gool_classic = false;
            p.protocol = Protocol::Auto;
        }
        for peers in ["auto", "1.1.1.1:443", "[::1]:443,[::2]:443"] {
            p.mim_peers = Some(peers.into());
            assert!(validate(&p).is_ok(), "{peers}");
        }
        p.mim_peers = Some("invalid saved choice".into());
        p.engine_tor_mode = EngineTorMode::TorOnly;
        assert!(validate(&p).is_ok());
    }

    #[test]
    fn inactive_transport_controls_preserve_saved_choices() {
        let mut p = ConnectionProfile {
            quic_v2: false,
            ..ConnectionProfile::default()
        };
        for mode in [EngineTorMode::TorReverse, EngineTorMode::TorOnly] {
            p.engine_tor_mode = mode;
            assert!(!p.as_args().contains(&"--no-quic-v2".into()));
            assert!(!p.quic_v2);
        }
        p.tun_address = "invalid".into();
        p.tun_dns = "invalid".into();
        assert!(validate(&p).is_ok());
        p.capture_mode = CaptureMode::Tun;
        assert!(validate(&p).is_err());
    }

    #[test]
    fn numeric_tuning_serde_requires_uint32() {
        for field in [
            "route_sniff_ms",
            "engine_tor_direct_secs",
            "engine_tor_stall_secs",
            "max_clients",
            "half_close_secs",
            "tcp_keepalive_secs",
            "tcp_connect_secs",
            "validate_secs",
            "startup_secs",
            "reconnect_secs",
            "wg_keepalive",
            "wg_endpoint_cooldown_secs",
            "wg_stale_secs",
            "h2_keepalive_secs",
            "h2_keepalive_timeout_secs",
            "engine_tor_bridge_secs",
            "psiphon_ready_secs",
        ] {
            for value in [
                serde_json::json!(-1),
                serde_json::json!(0.5),
                serde_json::json!(4294967296u64),
            ] {
                let mut json = serde_json::to_value(ConnectionProfile::default()).unwrap();
                json[field] = value;
                assert!(
                    serde_json::from_value::<ConnectionProfile>(json).is_err(),
                    "{field}"
                );
            }
        }
        let mut p = ConnectionProfile {
            route_sniff_ms: Some(10001),
            ..ConnectionProfile::default()
        };
        assert!(validate(&p).is_err());
        p.route_sniff = false;
        assert!(validate(&p).is_ok());
    }

    #[test]
    fn old_profile_json_gets_new_defaults() {
        let json = r#"{"protocol":"auto","scan_mode":"turbo","ip_version":"v4","quick_reconnect":true,"masque_http2":false}"#;
        let p: ConnectionProfile = serde_json::from_str(json).unwrap();
        assert!(!p.mim);
        assert_eq!(p.mim_peers, None);
        assert!(p.quic_v2);
        assert_eq!(p.fw_mark, None);
        assert_eq!(p.engine_tor_mode, EngineTorMode::Disabled);
        assert_eq!(p.engine_tor_bridges, Vec::<String>::new());
        assert_eq!(p.max_clients, None);
        assert!(!p.gool_classic);
        assert_eq!(p.gool_peer, None);
        assert_eq!(p.nat64, None);
        assert_eq!(p.peer, None);
        assert_eq!(p.wg_peer, None);
        assert_eq!(p.handshake_via, None);
        assert_eq!(p.opener, None);
        assert_eq!(p.h2_peer, None);
        assert_eq!(p.masque_sni, None);
        assert_eq!(p.ech, None);
        assert_eq!(p.ech_dns, None);
        assert_eq!(p.ech_domain, None);
        assert!(!p.fragment);
        assert_eq!(p.fragment_size, None);
        assert_eq!(p.fragment_delay, None);
        assert!(!p.no_data_check);
        assert_eq!(p.validate_secs, None);
        assert_eq!(p.startup_secs, None);
        assert_eq!(p.reconnect_secs, None);
        assert!(!p.tls_verify);
        assert!(!p.insecure);
        assert_eq!(p.tls_ciphers, None);
        assert_eq!(p.tls13_ciphers, None);
        assert_eq!(p.tls_groups, None);
        assert_eq!(p.tls_key_shares, None);
        assert!(!p.disable_grease);
        assert!(!p.enable_grease_sigalgs);
        assert_eq!(p.tls_sigalgs, None);
        assert_eq!(p.tls_cert_compression, None);
        assert_eq!(p.tls_alps, None);
        assert_eq!(p.tls_trust_anchors, None);
        assert_eq!(p.tls_server_padding, None);
        assert!(!p.enable_ech_grease);
        assert!(!p.disable_ocsp_stapling);
        assert!(!p.disable_sct);
        assert!(!p.disable_session_ticket);
        assert!(!p.disable_extension_permutation);
        assert_eq!(p.api_address, None);
        assert_eq!(p.api_sni, None);
        assert_eq!(p.api_host, None);
        assert_eq!(p.config_path, None);
        assert_eq!(p.wg_config_path, None);
        assert_eq!(p.masque_config_path, None);
        assert_eq!(p.routes_file, None);
        assert_eq!(p.wg_keepalive, None);
        assert!(!p.wg_no_profile_retry);
        assert_eq!(p.engine_tor_http, None);
        assert_eq!(p.engine_psiphon_http, None);
        assert_eq!(p.psiphon_config, None);
        assert_eq!(p.psiphon_cdn_ips, None);
        assert_eq!(p.psiphon_cdn_sni, None);
        assert_eq!(p.psiphon_cdn_sets, None);
        assert_eq!(p.psiphon_dir, None);
        assert_eq!(p.psiphon_bin, None);
        assert_eq!(p.psiphon_server_entries, None);
        assert_eq!(p.native_lib_dir, None);
        assert_eq!(p.psiphon_ready_secs, None);
    }
}
