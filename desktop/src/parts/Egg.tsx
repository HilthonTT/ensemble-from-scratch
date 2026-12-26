import { memo } from "react";
import { COLORS, likely, type Shares } from "../api";

const OUTLINE = "M50 5C73 5 91 45 91 73C91 99 73 115 50 115C27 115 9 99 9 73C9 45 27 5 50 5Z";

/** The color of the likely outcome, closer to plain shell the less sure it is. */
export function shellColor(shares: Shares) {
  const sure = Math.min(1, (1.35 * (Math.max(...shares) - 1 / 3)) / (2 / 3));
  return `color-mix(in oklab, ${COLORS[likely(shares)]} ${Math.round(18 + 82 * sure)}%, var(--shell))`;
}

const PATTERNS = [
  null,
  <g key="ridged" fill="none" strokeWidth="4">
    <path d="M15 52Q50 70 85 52M10 74Q50 92 90 74M16 95Q50 110 84 95" />
  </g>,
  <g key="speckled" stroke="none">
    <circle cx="35" cy="42" r="5" />
    <circle cx="62" cy="34" r="4" />
    <circle cx="70" cy="60" r="6" />
    <circle cx="26" cy="72" r="6" />
    <circle cx="49" cy="66" r="4" />
    <circle cx="58" cy="90" r="6" />
    <circle cx="36" cy="97" r="4" />
    <circle cx="78" cy="84" r="4" />
  </g>,
  <g key="cracked" fill="none" strokeWidth="3.5">
    <path d="M54 6L46 26L60 36L50 52M46 26L32 34M88 62L74 68L78 80" />
  </g>,
];

export const Egg = memo(function Egg(props: {
  color: string;
  shell: number;
  progress: number;
  className?: string;
}) {
  // The shell opens during the last two days.
  const opening = Math.max(0, (props.progress - 0.85) / 0.15);
  return (
    <svg
      viewBox="0 0 100 120"
      className={`block origin-[50%_95%] ${props.className ?? ""} ${opening > 0 ? "animate-wobble" : ""}`}
      aria-hidden
    >
      <path d={OUTLINE} fill={props.color} className="transition-[fill] duration-300" />
      <g fill="var(--shade)" stroke="var(--shade)" strokeLinecap="round" strokeLinejoin="round">
        {PATTERNS[props.shell]}
      </g>
      <path
        d="M50 115C27 115 9 99 9 73C9 68 10 62 11 57C16 88 40 104 84 98C76 109 64 115 50 115Z"
        fill="var(--shade)"
        opacity="0.55"
      />
      {opening > 0 && (
        <path
          d="M9 64L22 73L33 61L45 74L56 61L68 74L79 62L91 70"
          pathLength={1}
          strokeDasharray={`${opening} 1`}
          fill="none"
          stroke="var(--surface)"
          strokeWidth="6"
          strokeLinejoin="round"
        />
      )}
    </svg>
  );
});

/** What came out: a dragon in its shell, a sleepy one if it is frail, or a closed egg. */
export function Hatchling({ outcome, className }: { outcome: number; className?: string }) {
  const color = COLORS[outcome];
  if (outcome === 2) {
    return (
      <svg viewBox="0 0 100 100" className={`block ${className ?? ""}`} aria-hidden>
        <path transform="translate(10 4) scale(.8)" d={OUTLINE} fill={color} />
        <g fill="none" stroke="#fff" strokeWidth="5" strokeLinecap="round">
          <path d="M32 58q6 6 12 0M56 58q6 6 12 0" />
        </g>
      </svg>
    );
  }
  const frail = outcome === 1;
  return (
    <svg viewBox="0 0 100 100" className={`block ${className ?? ""}`} aria-hidden>
      <g fill={color}>
        {!frail && <path d="M22 62L2 38L10 70ZM78 62L98 38L90 70Z" />}
        <path d="M34 26L26 6L46 20ZM66 26L74 6L54 20Z" opacity="0.75" />
        <rect x="22" y="16" width="56" height="62" rx="27" />
      </g>
      <ellipse cx="50" cy="55" rx="19" ry="12" fill="#fff" opacity="0.28" />
      {frail ? (
        <g fill="none" stroke="#1a2321" strokeWidth="4" strokeLinecap="round">
          <path d="M33 41q5 4 10 0M57 41q5 4 10 0M45 60q5 -4 10 0" />
        </g>
      ) : (
        <g>
          <circle cx="38" cy="39" r="5.5" fill="#1a2321" />
          <circle cx="62" cy="39" r="5.5" fill="#1a2321" />
          <circle cx="40" cy="37" r="2" fill="#fff" />
          <circle cx="64" cy="37" r="2" fill="#fff" />
          <path
            d="M43 57q7 7 14 0"
            fill="none"
            stroke="#1a2321"
            strokeWidth="4"
            strokeLinecap="round"
          />
        </g>
      )}
      <path
        d="M16 66L27 74L38 64L50 75L62 64L73 74L84 66C84 88 70 98 50 98C30 98 16 88 16 66Z"
        fill="var(--shell)"
      />
    </svg>
  );
}

export function Nest({ className }: { className?: string }) {
  return (
    <svg viewBox="0 0 100 60" className={`block ${className ?? ""}`} aria-hidden>
      <path d="M4 12C10 48 28 58 50 58C72 58 90 48 96 12C82 26 18 26 4 12Z" fill="var(--nest)" />
      <path
        d="M14 28L40 36M22 42L56 34M48 48L82 30M62 52L78 42M34 52L50 44"
        fill="none"
        stroke="var(--twig)"
        strokeWidth="2.5"
        strokeLinecap="round"
      />
    </svg>
  );
}
