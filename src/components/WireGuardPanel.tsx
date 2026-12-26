import { BoolSetting, NumberSetting } from "@/components/EngineField";

export function WireGuardPanel() {
  return (
    <div className="flex flex-col gap-3">
      <NumberSetting
        field="wg_keepalive"
        label="Keepalive (s)"
        tooltip="--keepalive: persistent WireGuard keepalive interval in seconds (default 5)."
        min={0}
      />
      <BoolSetting
        field="wg_no_profile_retry"
        label="No profile retry"
        tooltip="--no-profile-retry: don't retry other obfuscation profiles during the WireGuard scan."
      />
      <NumberSetting
        field="wg_endpoint_cooldown_secs"
        label="Endpoint cooldown (s)"
        tooltip="AETHER_WG_ENDPOINT_COOLDOWN_SECS: how long an endpoint is left out of rescans once its tunnel ended twice in a row, each time within five minutes of starting (default 300)."
        min={0}
      />
      <NumberSetting
        field="wg_stale_secs"
        label="Stale timeout (s)"
        tooltip="AETHER_WG_STALE_SECS: silence on a WireGuard tunnel before it counts as dead (default 10)."
        min={0}
      />
    </div>
  );
}
