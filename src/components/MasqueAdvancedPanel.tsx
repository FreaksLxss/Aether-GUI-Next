import { BoolSetting, NumberSetting, SelectSetting, TextSetting } from "@/components/EngineField";
import {
  validateColonList,
  validateDomainName,
  validateEch,
  validateEchDns,
  validateFragmentRange,
  validateHandshakeVia,
  validateMasqueSni,
  validateMtu,
  validatePort,
  validateSocketField,
} from "@/lib/validators";

export function MasqueAdvancedPanel() {
  return (
    <div className="flex flex-col gap-3">
      <TextSetting
        field="handshake_via"
        label="Handshake via (Aether ≥2.5.0)"
        tooltip="--handshake-via: make the HTTP/3 handshake through a helper abroad, then move the connection to this line. A two-letter region such as DE starts Psiphon there; a socks5:// or http:// URL uses that proxy. HTTP/3 only — not with HTTP/2, IPv6-only, WireGuard, classic gool, reverse Tor/Psiphon, or an upstream proxy."
        placeholder="DE or socks5://127.0.0.1:1080"
        validate={validateHandshakeVia}
      />
      <SelectSetting
        field="opener"
        label="UDP opener (Aether ≥2.5.0)"
        tooltip="--opener: what goes ahead of every HTTP/3 handshake. auto (default) sends a STUN request and a QUIC v2 packet; stun or quic-v2 sends that one alone; off sends neither. The QUIC v2 probe switch below removes the QUIC v2 packet from auto."
        allowEmpty
        emptyLabel="Auto (STUN + QUIC v2)"
        options={[
          { value: "stun", label: "STUN", desc: "STUN request first, as a call starts" },
          { value: "quic-v2", label: "QUIC v2", desc: "QUIC v2 version-negotiation packet first" },
          { value: "off", label: "Off", desc: "No opener" },
        ]}
      />
      <TextSetting
        field="h2_peer"
        label="HTTP/2 peer"
        tooltip="--h2-peer: override the peer used for the HTTP/2 transport, as IP:port."
        placeholder="162.159.192.1:443"
        validate={validateSocketField}
      />
      <TextSetting
        field="masque_sni"
        label="MASQUE server name (Aether ≥2.4.0)"
        tooltip="--masque-sni: the server name in the ClientHello of every MASQUE handshake. One domain name to always send it, a comma list to pick from, or auto (default: www.cloudflare.com first, then a few more Cloudflare names). The HTTP host stays cloudflareaccess.com."
        placeholder="auto or www.cloudflare.com,cdnjs.cloudflare.com"
        validate={validateMasqueSni}
      />
      <TextSetting
        field="ech"
        label="Encrypted Client Hello"
        tooltip="--ech: enable ECH on MASQUE handshakes and WARP API calls. auto fetches the key via DoH; or paste a base64 ECHConfigList. Without a usable key the core stops rather than send the name in the clear."
        placeholder="auto or base64 ECHConfigList"
        validate={validateEch}
      />
      <TextSetting
        field="ech_dns"
        label="ECH DNS resolver"
        tooltip="--ech-dns: the resolver --ech auto asks for the key. udp://ip[:port], tcp://ip[:port], or an https:// DoH URL, with optional @address= and @sni= suffixes."
        placeholder="udp://1.1.1.1"
        validate={validateEchDns}
      />
      <TextSetting
        field="ech_domain"
        label="ECH domain"
        tooltip="--ech-domain: the domain whose key --ech auto takes (default cloudflare-ech.com)."
        placeholder="cloudflare-ech.com"
        validate={validateDomainName}
      />
      <BoolSetting
        field="fragment"
        label="Fragment ClientHello (Aether ≥2.3.0)"
        tooltip="--fragment: split the TLS ClientHello on the HTTP/2 transport and on WARP API calls, whatever the transport. Helps where a firewall resets a whole ClientHello whose SNI ends in cloudflareclient.com."
      />
      <TextSetting
        field="fragment_size"
        label="Fragment size"
        tooltip="--fragment-size: fragment chunk size in bytes, a number or a range such as 8-16 (default 8-16)."
        placeholder="8-16"
        validate={validateFragmentRange}
      />
      <TextSetting
        field="fragment_delay"
        label="Fragment delay (ms)"
        tooltip="--fragment-delay: delay between fragments in milliseconds, a number or a range such as 2-10 (default 2-10)."
        placeholder="2-10"
        validate={validateFragmentRange}
      />
      <BoolSetting
        field="no_data_check"
        label="Skip data-plane check"
        tooltip="--no-data-check: skip the end-to-end data-plane validation for MASQUE and WireGuard."
      />
      <NumberSetting
        field="validate_secs"
        label="Validate timeout (s)"
        tooltip="--validate-secs: seconds to wait for data-plane validation (default 10)."
        min={0}
      />
      <NumberSetting
        field="startup_secs"
        label="Startup deadline (s)"
        tooltip="--startup-secs: total MASQUE startup deadline (default 30)."
        min={0}
      />
      <NumberSetting
        field="reconnect_secs"
        label="Reconnect delay (s)"
        tooltip="--reconnect-secs: delay before reconnecting after a tunnel drop (default 2)."
        min={0}
      />
      <NumberSetting
        field="masque_mtu"
        label="Tunnel MTU"
        tooltip="AETHER_MASQUE_MTU: override the tunnel MTU (576–1500). HTTP/3 caps it to one datagram."
        min={576}
        max={1500}
        validate={validateMtu}
      />
      <NumberSetting
        field="h2_keepalive_secs"
        label="HTTP/2 keepalive (s)"
        tooltip="AETHER_MASQUE_H2_KEEPALIVE_SECS: HTTP/2 keepalive interval (default 15)."
        min={0}
      />
      <NumberSetting
        field="h2_keepalive_timeout_secs"
        label="HTTP/2 keepalive timeout (s)"
        tooltip="AETHER_MASQUE_H2_KEEPALIVE_TIMEOUT_SECS: how long a keepalive may go unanswered (default 20)."
        min={0}
      />
      <NumberSetting
        field="ironclad_port"
        label="Ironclad probe port"
        tooltip="AETHER_IRONCLAD_PORT: port the ironclad scan makes its real HTTP request to (default 80)."
        min={1}
        max={65535}
        validate={validatePort}
      />
      <TextSetting
        field="peer"
        label="Forced peer"
        tooltip="--peer: force a MASQUE/WireGuard peer (IP:port) and skip scanning."
        placeholder="162.159.196.1:443"
        validate={validateSocketField}
      />
      <TextSetting
        field="wg_peer"
        label="Forced WireGuard peer"
        tooltip="--wg-peer: force a WireGuard peer (IP:port) and skip scanning."
        placeholder="162.159.192.1:2408"
        validate={validateSocketField}
      />
      <TextSetting
        field="tls_groups"
        label="TLS groups"
        tooltip="--tls-groups: TLS groups in order, colon-separated (default P-256:X25519:P-384)."
        placeholder="P-256:X25519:P-384"
        validate={validateColonList}
      />
    </div>
  );
}
