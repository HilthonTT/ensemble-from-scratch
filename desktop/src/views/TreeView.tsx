import { ArrowLeft, Check, ChevronLeft, ChevronRight, X } from "lucide-react";
import { useEffect, useState } from "react";
import {
  api,
  CLASSES,
  COLORS,
  likely,
  percent,
  type Forest,
  type Shares,
  type Tree,
  type TreeNode,
} from "../api";
import { BUTTON, CARD, Header, ICON, Loading, SMALL, TITLE } from "../parts/Controls";
import { Dot, Legend, ShareBars } from "../parts/Shares";

const share = (counts: Shares) => {
  const total = counts.reduce((a, b) => a + b) || 1;
  return counts.map((count) => count / total) as Shares;
};

export function TreeView(props: {
  tree: number;
  forest: Forest;
  onTree: (tree: number) => void;
  onBack: () => void;
}) {
  const { tree, forest } = props;
  const [path, setPath] = useState<boolean[]>([]);
  const [egg, setEgg] = useState(0);
  const [view, setView] = useState<Tree | null>(null);

  useEffect(() => {
    let old = false;
    api.tree(tree, path, egg).then((view) => !old && setView(view));
    return () => {
      old = true;
    };
  }, [tree, path, egg]);

  const turn = (step: number) => {
    setPath([]);
    props.onTree((tree + step + forest.trees.length) % forest.trees.length);
  };
  if (!view) return <Loading text="Opening the tree…" />;
  const crumb =
    "h-7 rounded-pill bg-raised px-3 text-[13px] text-muted enabled:hover:bg-hover enabled:hover:text-text disabled:bg-accent-bg disabled:text-accent-fg";
  return (
    <>
      <Header
        title={`Tree ${tree + 1}`}
        about={`Right ${percent(forest.alone[tree])} of the time by itself`}
      >
        <Legend />
        <button
          className={`${ICON} ml-3`}
          onClick={() => turn(-1)}
          aria-label="Previous tree"
          title="Previous tree"
        >
          <ChevronLeft size={17} />
        </button>
        <button className={ICON} onClick={() => turn(1)} aria-label="Next tree" title="Next tree">
          <ChevronRight size={17} />
        </button>
        <button className={BUTTON} onClick={props.onBack}>
          <ArrowLeft size={15} />
          All trees
        </button>
      </Header>
      <div className="grid min-h-0 flex-1 grid-cols-[minmax(0,1fr)_300px] gap-4 pr-5 pl-8">
        <div className="-mr-3 min-h-0 overflow-y-auto pr-1 pb-8 [scrollbar-gutter:stable]">
          <div className="mb-4 flex min-h-7 flex-wrap items-center gap-1.5">
            {path.length === 0 ? (
              <p className={SMALL}>Click a question to see what comes after it.</p>
            ) : (
              <button className={crumb} onClick={() => setPath([])}>
                First question
              </button>
            )}
            {view.crumbs.map((step, i) => (
              <button
                key={i}
                className={crumb}
                disabled={i + 1 === path.length}
                onClick={() => setPath(path.slice(0, i + 1))}
              >
                {step.question}: {step.yes ? "yes" : "no"}
              </button>
            ))}
          </div>
          <div className="grid grid-cols-[minmax(0,1fr)] gap-10">
            {view.levels.map((level, depth) => (
              <div key={depth} className="flex">
                {level.map((node, i) => (
                  <div
                    key={i}
                    className="relative flex min-w-0 flex-1 items-start justify-center px-1.5"
                  >
                    {depth > 0 && node && <Link yes={i % 2 === 0} followed={node.followed} />}
                    {node && (
                      <Node
                        node={node}
                        open={depth > 0 && node.question ? () => setPath(node.path) : undefined}
                      />
                    )}
                  </div>
                ))}
              </div>
            ))}
          </div>
        </div>
        <aside className="min-h-0 overflow-y-auto pr-1 pb-8 [scrollbar-gutter:stable]">
          <section className={`${CARD} grid gap-4`}>
            <div className="flex items-center justify-between">
              <h2 className={TITLE}>Follow egg {egg + 1}</h2>
              <button
                className={`${BUTTON} -my-1`}
                onClick={() => setEgg((egg + 1) % forest.testEggs)}
              >
                Next egg
              </button>
            </div>
            <Story view={view} />
          </section>
        </aside>
      </div>
    </>
  );
}

/** The curve from a node down to one of its two children. */
function Link({ yes, followed }: { yes: boolean; followed: boolean }) {
  return (
    <div className={`absolute bottom-full h-10 w-1/2 ${yes ? "left-1/2" : "right-1/2"}`}>
      <svg
        viewBox="0 0 100 40"
        preserveAspectRatio="none"
        className={`size-full overflow-visible fill-none ${followed ? "stroke-accent-line stroke-[2.5]" : "stroke-line stroke-[1.5]"}`}
        aria-hidden
      >
        <path
          d={yes ? "M100 0C100 24 0 14 0 40" : "M0 0C0 24 100 14 100 40"}
          vectorEffect="non-scaling-stroke"
        />
      </svg>
      <span
        className={`absolute bottom-0.5 text-xs text-faint ${yes ? "right-full mr-2" : "left-full ml-2"}`}
      >
        {yes ? "yes" : "no"}
      </span>
    </div>
  );
}

function Node({ node, open }: { node: TreeNode; open?: () => void }) {
  const { question } = node;
  const total = node.counts.reduce((a, b) => a + b);
  const className = `w-full max-w-[280px] rounded-xl border bg-surface p-3 text-left ${
    node.followed ? "border-accent-line" : "border-border"
  }`;
  if (!question) {
    const answer = likely(node.counts);
    return (
      <div className={className}>
        <p className="flex items-center gap-2 font-medium">
          <Dot color={COLORS[answer]} />
          {CLASSES[answer]}
        </p>
        <p className="text-xs text-faint">
          {percent(node.counts[answer] / total)} of the eggs here
        </p>
      </div>
    );
  }
  const [column, limit] = question.text.split(" ≤ ");
  const most = Math.max(...question.bins.map((bin) => bin.reduce((a, b) => a + b)), 1);
  const content = (
    <>
      <p className="truncate font-medium max-[1200px]:whitespace-normal">{column}</p>
      <p className="text-xs whitespace-nowrap text-faint max-[1200px]:whitespace-normal">
        at most {limit}? · {total} eggs
      </p>
      <div
        className="relative mt-3 flex h-[68px] gap-0.5 border-b border-line"
        title={`Gini impurity ${node.gini.toFixed(2)}`}
      >
        {question.bins.map((bin, i) => (
          <div key={i} className="flex flex-1 flex-col-reverse gap-px">
            {bin.map((count, label) => (
              <div
                key={label}
                className={count > 0 ? "last:rounded-t-[2px]" : "hidden"}
                style={{ height: `${(100 * count) / most}%`, background: COLORS[label] }}
              />
            ))}
          </div>
        ))}
        <div
          className="absolute -top-1 bottom-0 -ml-px w-0.5 bg-text"
          style={{ left: place(question.split) }}
        />
        {question.egg !== null && (
          <div
            className="absolute top-full -ml-1.5 border-6 border-t-0 border-transparent border-b-accent-line"
            style={{ left: place(question.egg) }}
          />
        )}
      </div>
      <div className="mt-1 flex justify-between text-xs text-faint">
        <span>{question.low}</span>
        <span>{question.high}</span>
      </div>
    </>
  );
  if (!open) return <div className={className}>{content}</div>;
  return (
    <button
      className={`${className} transition-colors duration-150 hover:bg-raised`}
      onClick={open}
      title="Look closer"
    >
      {content}
    </button>
  );
}

const place = (part: number) => `${(100 * part).toFixed(2)}%`;

/** The way of one egg in words. */
function Story({ view }: { view: Tree }) {
  const { egg } = view;
  const right = egg.answer === egg.really;
  return (
    <>
      <p className={SMALL}>
        A new egg answers one question after the other, until it reaches an answer.
      </p>
      <ol className="grid gap-1.5">
        {egg.steps.map((step, i) => {
          const [column, limit] = step.question.split(" ≤ ");
          return (
            <li key={i} className="flex justify-between">
              <span className="text-muted">{column}</span>
              <span className="text-faint">
                <b className="font-medium text-text">{step.value}</b> {step.yes ? "≤" : ">"} {limit}
              </span>
            </li>
          );
        })}
      </ol>
      <p className="flex items-center gap-2 rounded-xl bg-raised px-3.5 py-2.5">
        <Dot color={COLORS[egg.leaf]} />
        This tree says <b className="-ml-1 font-medium">{CLASSES[egg.leaf]}</b>
      </p>
      <h3 className={`mt-1 ${TITLE}`}>All 100 trees voted</h3>
      <ShareBars shares={share(egg.votes)} />
      <p className="flex gap-2 text-muted">
        {right ? (
          <Check size={16} className="mt-0.5 shrink-0 text-thriving" />
        ) : (
          <X size={16} className="mt-0.5 shrink-0 text-danger" />
        )}
        {right
          ? `The forest says ${CLASSES[egg.answer]}, and that is right.`
          : `The forest says ${CLASSES[egg.answer]}, but it became ${CLASSES[egg.really]}.`}
      </p>
    </>
  );
}
