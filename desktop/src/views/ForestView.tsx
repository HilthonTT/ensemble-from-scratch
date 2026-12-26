import { Pause, Play } from "lucide-react";
import { memo, useEffect, useRef, useState } from "react";
import { api, percent, type Branch, type Forest } from "../api";
import { LineChart } from "../parts/Chart";
import { Header, Loading, Slider } from "../parts/Controls";
import { Legend } from "../parts/Shares";
import { useTheme } from "../parts/theme";
import { TreeView } from "./TreeView";

/** Pixels a tree is drawn with. The style sheet decides how big it looks. */
const SIZE = 74;

let known: Forest | null = null; // does not change, so one question is enough

export function ForestView() {
  const [forest, setForest] = useState(known);
  const [grown, setGrown] = useState(0);
  const [playing, setPlaying] = useState(true);
  const [tree, setTree] = useState<number | null>(null);

  useEffect(() => {
    if (!known) api.forest().then((forest) => setForest((known = forest)));
  }, []);

  const count = forest?.trees.length ?? 0;
  const growing = playing && count > 0 && tree === null;
  useEffect(() => {
    if (!growing) return;
    let last = performance.now();
    let frame = requestAnimationFrame(function step(now) {
      const seconds = (now - last) / 1000;
      last = now;
      // Slow at first, to see how a tree grows, then faster.
      setGrown((grown) => Math.min(count, grown + seconds * (1.5 + grown / 2)));
      frame = requestAnimationFrame(step);
    });
    return () => cancelAnimationFrame(frame);
  }, [growing, count]);

  const full = count > 0 && grown >= count;
  useEffect(() => {
    if (full) setPlaying(false);
  }, [full]);

  if (!forest) return <Loading text="Growing the forest…" />;
  if (tree !== null) {
    return <TreeView tree={tree} forest={forest} onTree={setTree} onBack={() => setTree(null)} />;
  }

  const trees = Math.floor(grown);
  const points = (values: number[]) =>
    values.slice(0, trees).map((value, i) => [i + 1, value] as [number, number]);
  return (
    <>
      <Header
        title="Forest"
        about="100 trees each make a guess, and the forest takes the average. Click a tree to see how it thinks."
      >
        <Legend />
        <button
          className="primary play"
          onClick={() => {
            if (full) setGrown(0);
            setPlaying(!playing);
          }}
        >
          {playing ? (
            <Pause size={16} fill="currentColor" />
          ) : (
            <Play size={16} fill="currentColor" />
          )}
          {playing ? "Pause" : full ? "Grow again" : "Play"}
        </button>
      </Header>
      <div className="page">
        <div className="trees">
          {forest.trees.map((branches, i) => (
            <button
              key={i}
              onClick={() => setTree(i)}
              disabled={grown <= i}
              title={`Tree ${i + 1}: ${percent(forest.alone[i])} right by itself`}
              aria-label={`Open tree ${i + 1}`}
            >
              <Drawing branches={branches} grown={Math.max(0, Math.min(1, grown - i))} />
            </button>
          ))}
        </div>
        <div className="inline spread">
          <h3>
            {trees === 0
              ? "How often the forest is right"
              : `With ${trees} ${trees === 1 ? "tree" : "trees"}, the forest is right ${percent(forest.together[trees - 1])} of the time`}
          </h3>
          <Slider
            label="Trees"
            value={trees}
            min={0}
            max={count}
            onChange={(value) => {
              setGrown(value);
              setPlaying(false);
            }}
          />
        </div>
        <LineChart
          label="Accuracy after each tree"
          height={270}
          names
          x={[0, count]}
          y={[0.6, 0.85]}
          floor
          xName="Trees"
          format={percent}
          series={[
            { name: "Forest", color: "var(--ember)", width: 3, points: points(forest.together) },
            {
              name: "Out-of-bag",
              color: "var(--ink-2)",
              dash: "5 5",
              points: points(forest.outOfBag),
            },
            {
              name: "Each tree alone",
              color: "var(--ink-3)",
              width: 1.5,
              points: points(forest.alone),
            },
          ]}
        />
        <p className="muted">
          Measured on {forest.testEggs} eggs the forest has never seen. One tree is easily fooled,
          but the trees make different mistakes, so together they do better. The dashed line needs
          no new eggs: it lets only the trees vote that did not learn from an egg.
        </p>
      </div>
    </>
  );
}

/** One tree. Thicker branches carry more eggs, and buds have the color of their answer. */
const Drawing = memo(function Drawing({ branches, grown }: { branches: Branch[]; grown: number }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const theme = useTheme();

  useEffect(() => {
    const context = canvas.current!.getContext("2d")!;
    const scale = devicePixelRatio;
    canvas.current!.width = canvas.current!.height = SIZE * scale;
    context.scale(scale, scale);
    const style = getComputedStyle(document.documentElement);
    const colors = ["--thriving", "--frail", "--dormant"].map((name) =>
      style.getPropertyValue(name),
    );
    const deepest = Math.max(...branches.map((branch) => branch.depth)) + 1;
    const place = ([x, y]: [number, number]) => [5 + x * (SIZE - 10), 5 + y * (SIZE - 10)];

    context.lineCap = "round";
    context.strokeStyle = style.getPropertyValue("--bark");
    const buds: (() => void)[] = [];
    for (const branch of branches) {
      const part = Math.min(1, grown * deepest - branch.depth);
      if (part <= 0) continue;
      const [x, y] = place(branch.from);
      const end = place(branch.to);
      const [toX, toY] = [x + (end[0] - x) * part, y + (end[1] - y) * part];
      context.lineWidth = Math.max(0.6, 4 * Math.sqrt(branch.eggs));
      context.beginPath();
      context.moveTo(x, y);
      context.lineTo(toX, toY);
      context.stroke();
      if (branch.leaf !== null && part === 1) {
        buds.push(() => {
          context.fillStyle = colors[branch.leaf!];
          context.beginPath();
          context.arc(toX, toY, Math.max(1.3, 0.8 + 6.5 * Math.sqrt(branch.eggs)), 0, 2 * Math.PI);
          context.fill();
        });
      }
    }
    for (const bud of buds) bud();
  }, [branches, grown, theme]);

  return <canvas ref={canvas} />;
});
