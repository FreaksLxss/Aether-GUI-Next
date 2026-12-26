import { BoolSetting, NumberSetting, SelectSetting, TextSetting } from "@/components/EngineField";
import {
  validateCertCompression,
  validateColonList,
  validateServerPadding,
  validateSigalgs,
  validateTrustAnchors,
} from "@/lib/validators";

export function TlsFingerprintPanel() {
  return (
    <div className="flex flex-col gap-3">
      <BoolSetting
        field="tls_verify"
        label="Verify gateway certificate"
        tooltip="--tls-verify: hold the MASQUE gateway certificate to Aether's pins and check the WARP API and DoH lookup against system roots. On by default with --team; AETHER_TLS_VERIFY=0 turns it off."
      />
      <BoolSetting
        field="insecure"
        label="Skip root checks"
        tooltip="--insecure: skip the root certificate checks of Zero Trust sign-in, bridge fetches, WARP API calls and the DoH lookup. The MASQUE gateway stays pinned."
      />
      <TextSetting
        field="tls_ciphers"
        label="TLS 1.2 ciphers"
        tooltip="--tls-ciphers: TLS 1.2 cipher suites listed after the TLS 1.3 ones, colon-separated BoringSSL names (default Chrome's). HTTP/3 lists none."
        placeholder="ECDHE-ECDSA-AES128-GCM-SHA256:ECDHE-RSA-AES128-GCM-SHA256"
        validate={validateColonList}
      />
      <TextSetting
        field="tls13_ciphers"
        label="TLS 1.3 ciphers"
        tooltip="--tls13-ciphers: TLS 1.3 cipher suites in order, standard names separated by ':' (default Chrome's order)."
        placeholder="TLS_AES_128_GCM_SHA256:TLS_CHACHA20_POLY1305_SHA256"
        validate={validateColonList}
      />
      <TextSetting
        field="tls_key_shares"
        label="TLS key shares"
        tooltip="--tls-key-shares: the groups that get a key share, in order, each one of --tls-groups (default Chrome's choice)."
        placeholder="X25519:P-256"
        validate={validateColonList}
      />
      <BoolSetting
        field="disable_grease"
        label="Disable GREASE"
        tooltip="--disable-grease: leave out the GREASE values the cipher suites, extensions, groups, key shares and versions carry by default."
      />
      <BoolSetting
        field="enable_grease_sigalgs"
        label="GREASE signature algorithms"
        tooltip="--enable-grease-sigalgs: put a GREASE value first among the signature algorithms, as Chrome does."
      />
      <TextSetting
        field="tls_sigalgs"
        label="Signature algorithms"
        tooltip="--tls-sigalgs: signature algorithms in order, by BoringSSL's names separated by ':'."
        placeholder="ecdsa_secp256r1_sha256:rsa_pss_rsae_sha256"
        validate={validateSigalgs}
      />
      <TextSetting
        field="tls_cert_compression"
        label="Certificate compression"
        tooltip="--tls-cert-compression: certificate compression offered, in order, of zlib, brotli and zstd (e.g. brotli as Chrome offers it, zlib:brotli:zstd as Firefox does)."
        placeholder="brotli"
        validate={validateCertCompression}
      />
      <SelectSetting
        field="tls_alps"
        label="ALPS"
        tooltip="--tls-alps: offer application settings for HTTP/2 and HTTP/3 under the codepoint Chrome sends now (new, 0x44cd) or sent before (old, 0x4469)."
        allowEmpty
        emptyLabel="None (default)"
        options={[
          { value: "new", label: "New", desc: "Codepoint 0x44cd — current Chrome" },
          { value: "old", label: "Old", desc: "Codepoint 0x4469 — Chrome 120" },
        ]}
      />
      <TextSetting
        field="tls_trust_anchors"
        label="Trust anchor IDs"
        tooltip="--tls-trust-anchors: trust anchor IDs asked for, in order, dotted decimal separated by ':' (e.g. 11129.9.1:11129.9.4)."
        placeholder="11129.9.1:11129.9.4"
        validate={validateTrustAnchors}
      />
      <NumberSetting
        field="tls_server_padding"
        label="Server padding (bytes)"
        tooltip="--tls-server-padding: bytes of padding asked of the server, 0 to 65535 (Chrome asks 6000)."
        min={0}
        max={65535}
        validate={validateServerPadding}
      />
      <BoolSetting
        field="enable_ech_grease"
        label="ECH GREASE"
        tooltip="--enable-ech-grease: send a GREASE ECH extension when no ECH key is offered, as Chrome and Firefox do."
      />
      <BoolSetting
        field="disable_ocsp_stapling"
        label="Disable OCSP stapling request"
        tooltip="--disable-ocsp-stapling: leave out the status_request (OCSP) extension."
      />
      <BoolSetting
        field="disable_sct"
        label="Disable SCT request"
        tooltip="--disable-sct: leave out the signed_certificate_timestamp extension."
      />
      <BoolSetting
        field="disable_session_ticket"
        label="Disable session ticket"
        tooltip="--disable-session-ticket: leave out the session_ticket extension."
      />
      <BoolSetting
        field="disable_extension_permutation"
        label="Disable extension permutation"
        tooltip="--disable-extension-permutation: keep one order of the extensions on every handshake instead of shuffling them."
      />
    </div>
  );
}
