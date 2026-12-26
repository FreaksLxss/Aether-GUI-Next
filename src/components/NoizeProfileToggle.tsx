import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { useConnectionStore } from "@/state/connectionStore";
import type { MasqueNoize, WgNoize } from "@/types/connection";

const OPTIONS: { value: MasqueNoize & WgNoize; label: string; desc: string }[] = [
  { value: "firewall", label: "Firewall", desc: "Default for MASQUE — balanced padding and decoys" },
  { value: "balanced", label: "Balanced", desc: "Default for WireGuard and gool — a good balance" },
  { value: "gfw", label: "GFW", desc: "Heavier obfuscation for strict censors" },
  { value: "aggressive", label: "Aggressive", desc: "Heaviest obfuscation with the most decoy packets" },
  { value: "light", label: "Light", desc: "Gentlest obfuscation — least overhead" },
  { value: "off", label: "Off", desc: "No obfuscation — open networks or testing" },
];

export function NoizeProfileToggle() {
  const status = useConnectionStore((s) => s.status);
  const protocol = useConnectionStore((s) => s.profile.protocol);
  const masqueNoize = useConnectionStore((s) => s.profile.masque_noize);
  const wgNoize = useConnectionStore((s) => s.profile.wg_noize);
  const setMasqueNoize = useConnectionStore((s) => s.setMasqueNoize);
  const setWgNoize = useConnectionStore((s) => s.setWgNoize);

  const locked = status.state !== "Idle" && status.state !== "Error";
  const isMasque = protocol === "auto" || protocol === "masque";
  const value = isMasque ? masqueNoize : wgNoize;

  return (
    <Select
      value={value}
      onValueChange={(v) => {
        if (isMasque) setMasqueNoize(v as MasqueNoize);
        else setWgNoize(v as WgNoize);
      }}
      disabled={locked}
    >
      <SelectTrigger
        className="w-full justify-start gap-2 rounded-[35px] bg-black/20 px-3 py-5 text-xs font-medium text-foreground ring-1 ring-white/[0.07] disabled:opacity-50 [&>span]:flex-1 [&>span]:text-left [&>svg]:ml-auto"
        aria-label="Obfuscation"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent className="rounded-[35px] [--select-item-radius:31px] bg-surface-2 p-1 ring-1 ring-white/10">
        {OPTIONS.map((opt) => (
          <SelectItem
            key={opt.value}
            value={opt.value}
            className="cursor-pointer rounded-[31px] px-2.5 py-2 text-xs focus:bg-primary/15 data-[highlighted]:bg-primary/15"
          >
            <div className="flex flex-col gap-0.5">
              <span className="font-medium">{opt.label}</span>
              <span className="text-[11px] text-muted-foreground">{opt.desc}</span>
            </div>
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}
