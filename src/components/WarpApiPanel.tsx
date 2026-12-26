import { useState } from "react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { EngineField, TextSetting } from "@/components/EngineField";
import { useConnectionStore } from "@/state/connectionStore";
import { useLocked } from "@/hooks/useLocked";
import type { RegisterKind } from "@/types/connection";
import { validateApiAddress, validateDomainName } from "@/lib/validators";

const REGISTER_OPTIONS: { value: RegisterKind; label: string; desc: string }[] = [
  { value: "all", label: "All identities", desc: "masque, wg, gool, gool-classic and mim" },
  { value: "masque", label: "MASQUE", desc: "the MASQUE identity" },
  { value: "wg", label: "WireGuard", desc: "the WireGuard identity" },
  { value: "gool", label: "gool", desc: "MASQUE + the WireGuard identity gool carries" },
  { value: "gool-classic", label: "Classic gool", desc: "both WireGuard hops of WARP-in-WARP" },
  { value: "mim", label: "MiM", desc: "both MASQUE hops" },
];

export function WarpApiPanel() {
  const locked = useLocked();
  const registering = useConnectionStore((s) => s.registering);
  const registerIdentities = useConnectionStore((s) => s.registerIdentities);
  const [kind, setKind] = useState<RegisterKind>("all");

  const runRegister = async () => {
    try {
      const message = await registerIdentities(kind);
      toast.success(message);
    } catch (e) {
      toast.error(String(e));
    }
  };

  return (
    <div className="flex flex-col gap-3">
      <TextSetting
        field="api_address"
        label="WARP API address"
        tooltip="--api-address: where the calls to the WARP API go — an IP address or domain name, port 443 unless one follows (bracket IPv6). With --mark and no upstream, an IP address only."
        placeholder="162.159.137.105 or [2606:4700:7::a29f:8969]:443"
        validate={validateApiAddress}
      />
      <TextSetting
        field="api_sni"
        label="WARP API SNI"
        tooltip="--api-sni: the server name in the ClientHello of the WARP API calls (default: the API host name). With --ech, the name inside the encrypted ClientHello."
        placeholder="api.devices.cloudflare.com"
        validate={validateDomainName}
      />
      <TextSetting
        field="api_host"
        label="WARP API host"
        tooltip="--api-host: the HTTP host (Host / :authority) of the WARP API calls. Default api.devices.cloudflare.com, with api.cloudflareclient.com as fallback. Cloudflare refuses a call whose server name and host differ."
        placeholder="api.devices.cloudflare.com"
        validate={validateDomainName}
      />
      <TextSetting
        field="config_path"
        label="Base identity config"
        tooltip="--config: base identity config path (default aether.toml)."
        placeholder="aether.toml"
      />
      <TextSetting
        field="wg_config_path"
        label="WireGuard config"
        tooltip="--wg-config: identity config path for WireGuard."
        placeholder="aether.toml"
      />
      <TextSetting
        field="masque_config_path"
        label="MASQUE config"
        tooltip="--masque-config: identity config path for MASQUE. gool adds <config>-gool.toml; MiM and classic gool add <config>-secondary.toml."
        placeholder="aether-masque.toml"
      />
      <EngineField
        label="Register identities (Aether ≥2.3.0)"
        tooltip="--register: register identities and exit, with no scan and no tunnel. Existing identity files are kept, never replaced. Stop the tunnel first."
      >
        <div className="flex flex-col gap-2">
          <Select value={kind} onValueChange={(v) => setKind(v as RegisterKind)} disabled={locked || registering}>
            <SelectTrigger
              className="w-full justify-start gap-2 rounded-[35px] bg-black/20 px-3 py-5 text-xs font-medium text-foreground ring-1 ring-white/[0.07] disabled:opacity-50 [&>span]:flex-1 [&>span]:text-left [&>svg]:ml-auto"
              aria-label="Registration kind"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent className="rounded-[35px] [--select-item-radius:31px] bg-surface-2 p-1 ring-1 ring-white/10">
              {REGISTER_OPTIONS.map((opt) => (
                <SelectItem key={opt.value} value={opt.value} className="cursor-pointer rounded-[31px] px-2.5 py-2 text-xs focus:bg-primary/15 data-[highlighted]:bg-primary/15">
                  <div className="flex flex-col gap-0.5">
                    <span className="font-medium">{opt.label}</span>
                    <span className="text-[11px] text-muted-foreground">{opt.desc}</span>
                  </div>
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
          <Button
            type="button"
            variant="outline"
            size="sm"
            onClick={() => void runRegister()}
            disabled={locked || registering}
            className="h-8 rounded-[35px] text-[11px]"
          >
            {registering ? "Registering…" : "Register identities"}
          </Button>
        </div>
      </EngineField>
    </div>
  );
}
