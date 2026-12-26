import { useEffect, useRef, useState, type ReactNode } from "react";
import { Dot } from "./Shares";

/** The width of an element, also after the window changes. */
export function useWidth() {
  const ref = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(0);
  useEffect(() => {
    const observer = new ResizeObserver(([entry]) => setWidth(entry.contentRect.width));
    observer.observe(ref.current!);
    return () => observer.disconnect();
  }, []);
  return [ref, width] as const;
}

export type Series = {
  name: string;
  color: string;
  points: [number, number][];
  /** How far the real value can be from each point. */
  margins?: number[];
  width?: number;
  dash?: string;
  dots?: boolean;
};

/** Round numbers that divide a range into a few steps. */
function ticks(low: number, high: number, count: number) {
  const rough = (high - low) / count || 1;
  const size = 10 ** Math.floor(Math.log10(rough));
  const step = [1, 2, 5, 10].map((n) => n * size).find((n) => n >= rough)!;
  const first = Math.ceil(low / step - 1e-9);
  const last = Math.floor(high / step + 1e-9);
  return Array.from({ length: Math.max(0, last - first + 1) }, (_, i) => (first + i) * step);
}

export function LineChart(props: {
  label: string;
  series: Series[];
  height: number;
  x: [number, number];
  y?: [number, number];
  xName: string;
  format: (value: number) => string;
  /** Lets the axis start at y instead of at 0. */
  floor?: boolean;
  /** Writes the name of each line at its end. */
  names?: boolean;
}) {
  const [ref, width] = useWidth();
  const [hover, setHover] = useState<number | null>(null);
  const { series, height, format } = props;

  const values = series.flatMap((line) =>
    line.points.flatMap(([, y], i) => {
      const margin = line.margins?.[i] ?? 0;
      return [y - margin, y + margin];
    }),
  );
  const low = Math.min(props.y?.[0] ?? 0, ...values, ...(props.floor ? [] : [0]));
  const high = Math.max(props.y?.[1] ?? 1, ...values);
  const [left, right, top, bottom] = [50, props.names ? 128 : 10, 8, 38];
  const across = (x: number) =>
    left + ((x - props.x[0]) / (props.x[1] - props.x[0] || 1)) * (width - left - right);
  const up = (y: number) => top + (1 - (y - low) / (high - low || 1)) * (height - top - bottom);
  const path = (points: [number, number][]) =>
    points.map(([x, y], i) => `${i ? "L" : "M"}${across(x)} ${up(y)}`).join("");

  // Names of lines that end close together move apart.
  const ends = series
    .filter((line) => props.names && line.points.length)
    .map((line) => ({ line, y: up(line.points[line.points.length - 1][1]) }))
    .sort((a, b) => a.y - b.y);
  for (let i = 1; i < ends.length; i++) ends[i].y = Math.max(ends[i].y, ends[i - 1].y + 16);
  const over = Math.max(0, (ends.at(-1)?.y ?? 0) - (height - bottom));
  for (const end of ends) end.y -= over;

  const longest = series.reduce(
    (a, b) => (b.points.length > a.length ? b.points : a),
    [] as [number, number][],
  );
  const move = (event: React.PointerEvent<SVGSVGElement>) => {
    const x = event.clientX - event.currentTarget.getBoundingClientRect().left;
    const distances = longest.map(([value]) => Math.abs(across(value) - x));
    setHover(longest.length ? distances.indexOf(Math.min(...distances)) : null);
  };
  const at = hover === null ? undefined : longest[hover]?.[0];

  return (
    <div className="relative w-full" ref={ref}>
      {width > 0 && (
        <svg
          width={width}
          height={height}
          className="block fill-faint text-xs"
          role="img"
          aria-label={props.label}
          onPointerMove={move}
          onPointerLeave={() => setHover(null)}
        >
          {ticks(low, high, height / 42).map((y) => (
            <g key={y}>
              <line
                x1={left}
                x2={width - right}
                y1={up(y)}
                y2={up(y)}
                className={y === 0 ? "stroke-line" : "stroke-border"}
              />
              <text x={left - 8} y={up(y) + 4} textAnchor="end">
                {format(y)}
              </text>
            </g>
          ))}
          {ticks(props.x[0], props.x[1], width / 90).map((x) => (
            // The last one moves over if it would not fit.
            <text
              key={x}
              x={Math.min(across(x), width - 4 * String(x).length)}
              y={height - 20}
              textAnchor="middle"
            >
              {x}
            </text>
          ))}
          <text x={(left + width - right) / 2} y={height - 3} textAnchor="middle">
            {props.xName}
          </text>
          {series.map((line) => (
            <g key={line.name}>
              {line.margins && (
                <path
                  d={`${path(line.points.map(([x, y], i) => [x, y + line.margins![i]]))}${path(
                    line.points
                      .map(([x, y], i) => [x, y - line.margins![i]] as [number, number])
                      .reverse(),
                  ).replace("M", "L")}Z`}
                  fill={line.color}
                  opacity={0.13}
                />
              )}
              <path
                d={path(line.points)}
                fill="none"
                stroke={line.color}
                strokeWidth={line.width ?? 2}
                strokeDasharray={line.dash}
                strokeLinejoin="round"
                strokeLinecap="round"
              />
              {line.dots &&
                line.points.map(([x, y]) => (
                  <circle key={x} cx={across(x)} cy={up(y)} r={3.5} fill={line.color} />
                ))}
            </g>
          ))}
          {ends.map(({ line, y }) => (
            <g key={line.name}>
              <line
                x1={width - right + 8}
                x2={width - right + 24}
                y1={y}
                y2={y}
                stroke={line.color}
                strokeWidth={line.width ?? 2}
                strokeDasharray={line.dash}
                strokeLinecap="round"
              />
              <text x={width - right + 31} y={y + 4} className="fill-text text-xs font-medium">
                {line.name}
              </text>
            </g>
          ))}
          {at !== undefined && (
            <line
              x1={across(at)}
              x2={across(at)}
              y1={top}
              y2={height - bottom}
              className="stroke-faint [stroke-dasharray:3_3]"
            />
          )}
        </svg>
      )}
      {at !== undefined && (
        <Tip x={across(at)} width={width}>
          <strong className="font-medium">
            {props.xName} {Number(at.toFixed(1))}
          </strong>
          {series.map((line) => {
            const point = line.points.find(([x]) => x === at);
            return (
              point && (
                <span key={line.name} className="flex items-center gap-2 text-muted">
                  <Dot color={line.color} />
                  {line.name}
                  <b className="ml-auto pl-4 font-medium text-text">{format(point[1])}</b>
                </span>
              )
            );
          })}
        </Tip>
      )}
    </div>
  );
}

function Tip({ x, width, children }: { x: number; width: number; children: ReactNode }) {
  const side = x > width / 2 ? { right: width - x + 12 } : { left: x + 12 };
  return (
    <div
      className="pointer-events-none absolute top-1 z-10 grid gap-1 rounded-xl border border-border bg-raised px-3 py-2 text-xs whitespace-nowrap shadow-lg"
      style={side}
    >
      {children}
    </div>
  );
}
