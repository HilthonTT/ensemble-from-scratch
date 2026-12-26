import { CLASSES, COLORS, percent, type Shares } from "../api";
import { Meter } from "./Controls";

export function Dot({ color }: { color: string }) {
  return <i className="inline-block size-2 shrink-0 rounded-full" style={{ background: color }} />;
}

/** One bar per outcome with its share. */
export function ShareBars({ shares }: { shares: Shares }) {
  return (
    <div className="grid gap-2">
      {CLASSES.map((name, i) => (
        <div key={name} className="grid grid-cols-[62px_1fr_38px] items-center gap-3">
          <span className="text-muted">{name}</span>
          <Meter part={shares[i]} color={COLORS[i]} />
          <span className="text-right font-medium">{percent(shares[i])}</span>
        </div>
      ))}
    </div>
  );
}

export function Legend() {
  return (
    <div className="flex gap-4 text-[13px] text-muted">
      {CLASSES.map((name, i) => (
        <span key={name} className="flex items-center gap-1.5">
          <Dot color={COLORS[i]} />
          {name}
        </span>
      ))}
    </div>
  );
}
