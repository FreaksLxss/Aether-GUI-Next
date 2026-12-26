import { BoolSetting, TextSetting } from "@/components/EngineField";
import { validateNat64, validateSocketField, validateWiwPeers } from "@/lib/validators";
import { useConnectionStore } from "@/state/connectionStore";

export function GoolPanel() {
  const classic = useConnectionStore((s) => s.profile.gool_classic);
  return (
    <div className="flex flex-col gap-3">
      <BoolSetting
        field="gool_classic"
        label="Classic gool (WARP-in-WARP)"
        tooltip="Aether 2.3.0+ runs --gool as WireGuard carried inside MASQUE, dialling its WireGuard hop through a public NAT64 so Cloudflare puts the exit in that NAT64's country. Turn this on for the older gool: WireGuard tunneled inside WireGuard (--gool-classic)."
      />
      {classic ? (
        <TextSetting
          field="wiw_peers"
          label="WIW endpoints"
          tooltip="Manual WARP-in-WARP hop endpoints (--wiw-peers), comma-separated IP:port. Give one and the scan finds the other. The port is required. Leave empty to scan both hops."
          placeholder="162.159.192.1:2408, 188.114.96.1:2408"
          validate={validateWiwPeers}
        />
      ) : (
        <>
          <TextSetting
            field="gool_peer"
            label="gool WireGuard peer"
            tooltip="The WireGuard endpoint gool dials inside the MASQUE tunnel (--gool-peer). Default: the endpoint its registration names, port 2408. Leave empty to let the engine choose."
            placeholder="162.159.192.1:2408"
            validate={validateSocketField}
          />
          <TextSetting
            field="nat64"
            label="NAT64"
            tooltip="How gool reaches its WireGuard hop (--nat64): auto (default) uses a public NAT64 in NL, GB, FI or US; a country or list such as NL,GB uses only those; IPv6 /96 prefixes use your own; off always dials directly."
            placeholder="auto, GB, NL,GB, or 2a00:1098:2b::1:0:0/96"
            validate={validateNat64}
          />
        </>
      )}
    </div>
  );
}
