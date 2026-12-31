const UNITS = ["B", "KB", "MB", "GB", "TB", "PB"] as const;

function scale(value: number): { amount: number; unit: string } {
  let amount = Number.isFinite(value) && value > 0 ? value : 0;
  let index = 0;
  while (amount >= 1024 && index < UNITS.length - 1) {
    amount /= 1024;
    index += 1;
  }
  return { amount, unit: UNITS[index] };
}

export function formatBytes(bytes: number): string {
  const { amount, unit } = scale(bytes);
  if (unit === "B") return `${Math.round(amount)} B`;
  return `${amount.toFixed(unit === "KB" || unit === "MB" ? 1 : 2)} ${unit}`;
}

export function formatRate(bps: number): string {
  const { amount, unit } = scale(bps);
  if (unit === "B") return `${Math.round(amount)} B/s`;
  return `${amount.toFixed(1)} ${unit}/s`;
}
