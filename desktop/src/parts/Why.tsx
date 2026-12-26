import { useState } from "react";
import { CLASSES, COLORS, percent, type EggView, type Reason, type Why } from "../api";
import { BUTTON, Slider, SMALL, TITLE } from "./Controls";

/** Reasons to show. The others share one line. */
const SHOWN = 5;

function points(effect: number) {
  const whole = Math.round(100 * effect);
  return whole > 0 ? `+${whole}` : whole < 0 ? `−${-whole}` : "0";
}

/** What pushed the guess up or down, strongest first. */
export function Reasons({ why, guess, who }: { why: Why; guess: number; who: string }) {
  const name = CLASSES[guess];
  const effect = (reason: Reason) => reason.effect[guess];
  const sorted = [...why.reasons].sort((a, b) => Math.abs(effect(b)) - Math.abs(effect(a)));
  const rest = sorted.slice(SHOWN);
  const longest = Math.max(0.01, Math.abs(effect(sorted[0])));
  return (
    <div>
      <h3 className={TITLE}>
        Why {who} says {name}
      </h3>
      <p className={`mt-1 mb-4 ${SMALL}`}>
        An average egg gets {percent(why.usual[guess])} {name}. This is what moved this one, in
        points.
      </p>
      <ul className="grid gap-3">
        {sorted.slice(0, SHOWN).map((reason) => (
          <li key={reason.column} className="grid grid-cols-[1fr_auto] gap-x-3 gap-y-1.5">
            <span className="text-[13px]">
              {reason.name} <span className="font-medium">{reason.value}</span>
              {reason.usual && <span className="text-faint">, usually {reason.usual}</span>}
            </span>
            <span className="text-right font-medium">{points(effect(reason))}</span>
            <Push part={effect(reason) / longest} color={COLORS[guess]} />
          </li>
        ))}
        {rest.length > 0 && (
          <li className="flex justify-between text-muted">
            <span>{rest.length} smaller reasons</span>
            <span>{points(rest.reduce((sum, reason) => sum + effect(reason), 0))}</span>
          </li>
        )}
      </ul>
    </div>
  );
}

/** A bar from the middle: to the right for the guess, to the left against it. */
function Push({ part, color }: { part: number; color: string }) {
  const width = `${50 * Math.abs(part)}%`;
  return (
    <span className="relative col-span-2 h-1.5 rounded-pill bg-raised">
      <span
        className="absolute inset-y-0 rounded-pill"
        style={
          part > 0
            ? { left: "50%", width, background: color }
            : { right: "50%", width, background: "var(--faint)" }
        }
      />
      <span className="absolute -inset-y-0.5 left-1/2 w-px bg-faint" />
    </span>
  );
}

/** A slider for every known check, the ones that matter most first. */
export function WhatIf(props: {
  egg: EggView;
  why: Why;
  scores: (number | null)[];
  onChange: (scores: (number | null)[]) => void;
  onDone: () => void;
}) {
  const { egg, scores } = props;
  const size = ({ effect }: Reason) => Math.max(...effect.map(Math.abs));
  const checks = props.why.reasons.filter(({ column }) => column < egg.checks);
  // The order stays, so no slider moves away while you drag it. New checks go last.
  const [order] = useState(() =>
    [...checks].sort((a, b) => size(b) - size(a)).map(({ column }) => column),
  );
  const place = (reason: Reason) => (order.indexOf(reason.column) + 1 || Infinity) as number;
  const rows = [...checks].sort((a, b) => (place(a) < place(b) ? -1 : 1));
  return (
    <div className="grid gap-4">
      <div>
        <h3 className={TITLE}>What if it had other scores?</h3>
        <p className={`mt-1 ${SMALL}`}>This only changes the guess here, not the real egg.</p>
      </div>
      <button className={BUTTON} onClick={props.onDone}>
        Back to the real scores
      </button>
      {rows.map(({ column, name }) => {
        const real = egg.scores[column]!;
        const value = scores[column] ?? real;
        return (
          <Slider
            key={column}
            label={name}
            value={value}
            min={1}
            max={10}
            format={(value) => (value === real ? String(value) : `${value}, really ${real}`)}
            onChange={(value) =>
              props.onChange(egg.scores.map((_, i) => (i === column ? value : (scores[i] ?? null))))
            }
          />
        );
      })}
    </div>
  );
}
