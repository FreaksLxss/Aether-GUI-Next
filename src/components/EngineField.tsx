import { type ReactNode, useRef, useState } from "react";
import { Info } from "lucide-react";
import { Input } from "@/components/ui/input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { Switch } from "@/components/ui/switch";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { useConnectionStore } from "@/state/connectionStore";
import { useLocked } from "@/hooks/useLocked";
import type { ConnectionProfile } from "@/types/connection";

type StringKey = {
  [K in keyof ConnectionProfile]: ConnectionProfile[K] extends string | null ? K : never;
}[keyof ConnectionProfile];
type NumberKey = {
  [K in keyof ConnectionProfile]: ConnectionProfile[K] extends number | null ? K : never;
}[keyof ConnectionProfile];
type BoolKey = {
  [K in keyof ConnectionProfile]: ConnectionProfile[K] extends boolean ? K : never;
}[keyof ConnectionProfile];

export function EngineField({
  label,
  tooltip,
  htmlFor,
  children,
}: {
  label: string;
  tooltip: string;
  htmlFor?: string;
  children: ReactNode;
}) {
  return (
    <div className="flex flex-col gap-1.5">
      <label htmlFor={htmlFor} className="flex w-fit items-center gap-1 text-[11px] font-medium tracking-wide text-muted-foreground">
        {label}
        <Tooltip>
          <TooltipTrigger aria-label={`About ${label}`} className="rounded-full p-0.5 text-muted-foreground/60 hover:bg-white/5 hover:text-muted-foreground">
            <Info size={12} />
          </TooltipTrigger>
          <TooltipContent className="max-w-[260px] leading-relaxed">{tooltip}</TooltipContent>
        </Tooltip>
      </label>
      {children}
    </div>
  );
}

export function TextSetting({
  field,
  label,
  tooltip,
  placeholder,
  validate,
}: {
  field: StringKey;
  label: string;
  tooltip: string;
  placeholder?: string;
  validate?: (v: string | null) => string | null;
}) {
  const value = useConnectionStore((s) => s.profile[field]) as string | null;
  const setField = useConnectionStore((s) => s.setField);
  const locked = useLocked();
  const [err, setErr] = useState<string | null>(null);
  const [draft, setDraft] = useState(value ?? "");
  const [prevValue, setPrevValue] = useState(value);
  if (value !== prevValue) {
    setPrevValue(value);
    if ((value ?? "") !== draft.trim()) setDraft(value ?? "");
  }
  const timerRef = useRef<ReturnType<typeof setTimeout>>(null);
  const id = `aether-field-${String(field)}`;
  const runValidate = (v: string | null) => {
    const e = validate ? validate(v) : null;
    setErr(e);
    if (e) {
      if (timerRef.current) clearTimeout(timerRef.current);
      timerRef.current = setTimeout(() => setErr(null), 2500);
    }
  };
  return (
    <EngineField label={label} tooltip={tooltip} htmlFor={id}>
      <Input
        id={id}
        type="text"
        value={draft}
        disabled={locked}
        onChange={(e) => {
          setDraft(e.target.value);
          const v = e.target.value.trim();
          const next = v ? v : null;
          setField(field, next as ConnectionProfile[typeof field]);
          if (err) setErr(validate ? validate(next) : null);
        }}
        onBlur={() => { setDraft(value ?? ""); runValidate(value); }}
        placeholder={placeholder}
        aria-invalid={!!err}
        className={`h-9 rounded-[35px] bg-black/20 font-mono text-[11px] ring-1 ring-inset focus-visible:ring-primary ${err ? "ring-status-error" : "ring-white/[0.07]"}`}
      />
      {err && <p className="text-[11px] text-status-error">{err}</p>}
    </EngineField>
  );
}

export function NumberSetting({
  field,
  label,
  tooltip,
  placeholder,
  min,
  max,
  validate,
}: {
  field: NumberKey;
  label: string;
  tooltip: string;
  placeholder?: string;
  min?: number;
  max?: number;
  validate?: (v: number | null) => string | null;
}) {
  const value = useConnectionStore((s) => s.profile[field]) as number | null;
  const setField = useConnectionStore((s) => s.setField);
  const locked = useLocked();
  const [err, setErr] = useState<string | null>(null);
  const timerRef = useRef<ReturnType<typeof setTimeout>>(null);
  const id = `aether-field-${String(field)}`;
  const runValidate = (v: number | null) => {
    const e = validate ? validate(v) : null;
    setErr(e);
    if (e) {
      if (timerRef.current) clearTimeout(timerRef.current);
      timerRef.current = setTimeout(() => setErr(null), 2500);
    }
  };
  return (
    <EngineField label={label} tooltip={tooltip} htmlFor={id}>
      <Input
        id={id}
        type="number"
        min={min}
        max={max}
        value={value ?? ""}
        disabled={locked}
        onChange={(e) => {
          const raw = e.target.value.trim();
          const next = raw ? Number(raw) : null;
          setField(field, next as ConnectionProfile[typeof field]);
          if (err) setErr(validate ? validate(next) : null);
        }}
        onBlur={() => runValidate(value)}
        placeholder={placeholder ?? "auto"}
        aria-invalid={!!err}
        className={`h-9 rounded-[35px] bg-black/20 font-mono text-[11px] ring-1 ring-inset focus-visible:ring-primary ${err ? "ring-status-error" : "ring-white/[0.07]"}`}
      />
      {err && <p className="text-[11px] text-status-error">{err}</p>}
    </EngineField>
  );
}

export function BoolSetting({
  field,
  label,
  tooltip,
  disabled,
}: {
  field: BoolKey;
  label: string;
  tooltip: string;
  disabled?: boolean;
}) {
  const value = useConnectionStore((s) => s.profile[field]) as boolean;
  const setField = useConnectionStore((s) => s.setField);
  const locked = useLocked();
  return (
    <div className="flex items-center justify-between rounded-[35px] bg-black/15 px-3 py-2.5 ring-1 ring-white/[0.04] light:bg-black/[0.03] light:ring-black/[0.05]">
      <div className="flex items-center gap-1.5 text-[11px] font-medium text-foreground/80">
        {label}
        <Tooltip>
          <TooltipTrigger aria-label={`About ${label}`} className="rounded-full p-0.5 text-muted-foreground/60 hover:bg-white/5 hover:text-muted-foreground">
            <Info size={12} />
          </TooltipTrigger>
          <TooltipContent className="max-w-[260px] leading-relaxed">{tooltip}</TooltipContent>
        </Tooltip>
      </div>
      <Switch
        checked={value}
        onCheckedChange={(v) => setField(field, v as ConnectionProfile[typeof field])}
        disabled={locked || disabled}
        aria-label={label}
      />
    </div>
  );
}

export function SelectSetting({
  field,
  label,
  tooltip,
  options,
  allowEmpty = false,
  emptyLabel = "Default",
  disabled,
}: {
  field: StringKey;
  label: string;
  tooltip: string;
  options: { value: string; label: string; desc?: string }[];
  allowEmpty?: boolean;
  emptyLabel?: string;
  disabled?: boolean;
}) {
  const value = useConnectionStore((s) => s.profile[field]) as string | null;
  const setField = useConnectionStore((s) => s.setField);
  const locked = useLocked();
  const id = `aether-field-${String(field)}`;
  const current = value ?? "__none__";
  return (
    <EngineField label={label} tooltip={tooltip} htmlFor={id}>
      <Select
        value={current}
        onValueChange={(v) => setField(field, (v === "__none__" ? null : v) as ConnectionProfile[typeof field])}
        disabled={locked || disabled}
      >
        <SelectTrigger
          id={id}
          className="w-full justify-start gap-2 rounded-[35px] bg-black/20 px-3 py-5 text-xs font-medium text-foreground ring-1 ring-white/[0.07] disabled:opacity-50 [&>span]:flex-1 [&>span]:text-left [&>svg]:ml-auto"
          aria-label={label}
        >
          <SelectValue />
        </SelectTrigger>
        <SelectContent className="rounded-[35px] [--select-item-radius:31px] bg-surface-2 p-1 ring-1 ring-white/10">
          {allowEmpty && (
            <SelectItem value="__none__" className="cursor-pointer rounded-[31px] px-2.5 py-2 text-xs focus:bg-primary/15 data-[highlighted]:bg-primary/15">
              <div className="flex flex-col gap-0.5">
                <span className="font-medium">{emptyLabel}</span>
              </div>
            </SelectItem>
          )}
          {options.map((opt) => (
            <SelectItem key={opt.value} value={opt.value} className="cursor-pointer rounded-[31px] px-2.5 py-2 text-xs focus:bg-primary/15 data-[highlighted]:bg-primary/15">
              <div className="flex flex-col gap-0.5">
                <span className="font-medium">{opt.label}</span>
                {opt.desc && <span className="text-[11px] text-muted-foreground">{opt.desc}</span>}
              </div>
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </EngineField>
  );
}
