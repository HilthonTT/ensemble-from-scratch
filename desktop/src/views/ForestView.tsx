import { Pause, Play } from "lucide-react";
import { memo, useEffect, useRef, useState } from "react";
import { api, percent, type Branch, type Forest } from "../api";
import { LineChart } from "../parts/Chart";
import { CARD, Header, Loading, Page, PRIMARY, Slider, SMALL, TITLE } from "../parts/Controls";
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
      <Header title="Forest" about="100 trees vote on every egg. Click one to look inside.">
        <Legend />
        <button
          className={`${PRIMARY} ml-3 min-w-28`}
          onClick={() => {
            if (full) setGrown(0);
            setPlaying(!playing);
          }}
        >
          {playing ? (
            <Pause size={15} fill="currentColor" />
          ) : (
            <Play size={15} fill="currentColor" />
          )}
          {playing ? "Pause" : full ? "Grow again" : "Play"}
        </button>
      </Header>
      <Page>
        <div className={`grid shrink-0 grid-cols-20 !p-3 ${CARD}`}>
          {forest.trees.map((branches, i) => (
            <button
              key={i}
              className="rounded-lg enabled:hover:bg-hover"
              onClick={() => setTree(i)}
              disabled={grown <= i}
              title={`Tree ${i + 1}: ${percent(forest.alone[i])} right by itself`}
              aria-label={`Open tree ${i + 1}`}
            >
              <Drawing branches={branches} grown={Math.max(0, Math.min(1, grown - i))} />
            </button>
          ))}
        </div>
        <section className={CARD}>
          <div className="mb-4 flex items-center justify-between gap-6">
            <h3 className={TITLE}>
              {trees === 0
                ? "How often the forest is right"
                : `With ${trees} ${trees === 1 ? "tree" : "trees"}, the forest is right ${percent(forest.together[trees - 1])} of the time`}
            </h3>
            <div className="w-56">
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
          </div>
          <LineChart
            label="Accuracy after each tree"
            height={240}
            names
            x={[0, count]}
            y={[0.6, 0.85]}
            floor
            xName="Trees"
            format={percent}
            series={[
              {
                name: "Forest",
                color: "var(--accent-line)",
                width: 3,
                points: points(forest.together),
              },
              {
                name: "Out-of-bag",
                color: "var(--muted)",
                dash: "5 5",
                points: points(forest.outOfBag),
              },
              {
                name: "Each tree alone",
                color: "var(--faint)",
                width: 1.5,
                points: points(forest.alone),
              },
            ]}
          />
          <p className={`mt-4 ${SMALL}`}>
            Measured on {forest.testEggs} eggs the forest has never seen. One tree is easily fooled,
            but the trees make different mistakes, so together they do better. The dashed line needs
            no new eggs: it lets only the trees vote that did not learn from an egg.
          </p>
        </section>
      </Page>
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

  return <canvas ref={canvas} className="block w-full" />;
});
