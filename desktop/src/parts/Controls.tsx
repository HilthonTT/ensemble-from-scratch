import type { ReactNode } from "react";

export function Segmented<T extends string | number>(props: {
  label: string;
  value: T;
  options: { value: T; name: string }[];
  onChange: (value: T) => void;
}) {
  return (
    <div className="segmented" role="radiogroup" aria-label={props.label}>
      {props.options.map(({ value, name }) => (
        <button
          key={value}
          role="radio"
          aria-checked={value === props.value}
          onClick={() => props.onChange(value)}
        >
          {name}
        </button>
      ))}
    </div>
  );
}

export function Slider(props: {
  label: string;
  hint?: string;
  value: number;
  min: number;
  max: number;
  step?: number;
  format?: (value: number) => string;
  onChange: (value: number) => void;
}) {
  const { value, min, max } = props;
  const filled = `${(100 * (value - min)) / (max - min)}%`;
  return (
    <label className="slider">
      <span className="slider-label">{props.label}</span>
      <output>{props.format ? props.format(value) : value}</output>
      <input
        type="range"
        min={min}
        max={max}
        step={props.step ?? 1}
        value={value}
        style={{ "--filled": filled } as React.CSSProperties}
        onChange={(event) => props.onChange(Number(event.target.value))}
      />
      {props.hint && <span className="hint">{props.hint}</span>}
    </label>
  );
}

export function Header(props: { title: string; about: string; children?: ReactNode }) {
  return (
    <header className="header">
      <div>
        <h1>{props.title}</h1>
        <p>{props.about}</p>
      </div>
      <div className="header-actions">{props.children}</div>
    </header>
  );
}

export function Loading({ text }: { text: string }) {
  return (
    <div className="loading" role="status">
      <span className="spinner" />
      {text}
    </div>
  );
}
