import { CLASSES, COLORS, percent, type Shares } from "../api";

/** One bar per outcome with its share. */
export function ShareBars({ shares }: { shares: Shares }) {
  return (
    <div className="share-bars">
      {CLASSES.map((name, i) => (
        <div key={name}>
          <span>{name}</span>
          <div className="track">
            <div style={{ width: percent(shares[i]), background: COLORS[i] }} />
          </div>
          <b>{percent(shares[i])}</b>
        </div>
      ))}
    </div>
  );
}

export function Legend() {
  return (
    <div className="legend">
      {CLASSES.map((name, i) => (
        <span key={name}>
          <i style={{ background: COLORS[i] }} />
          {name}
        </span>
      ))}
    </div>
  );
}
