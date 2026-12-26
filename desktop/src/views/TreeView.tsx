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
import { Header, Loading } from "../parts/Controls";
import { Legend, ShareBars } from "../parts/Shares";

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
  return (
    <>
      <Header
        title={`Tree ${tree + 1}`}
        about={`Right ${percent(forest.alone[tree])} of the time by itself`}
      >
        <Legend />
        <div className="pager">
          <button
            className="icon"
            onClick={() => turn(-1)}
            aria-label="Previous tree"
            title="Previous tree"
          >
            <ChevronLeft size={18} />
          </button>
          <button className="icon" onClick={() => turn(1)} aria-label="Next tree" title="Next tree">
            <ChevronRight size={18} />
          </button>
        </div>
        <button onClick={props.onBack}>
          <ArrowLeft size={16} />
          All trees
        </button>
      </Header>
      <div className="hatchery">
        <div className="hatchery-main tree-main">
          <div className="crumbs">
            {path.length === 0 ? (
              <p className="muted">Click a question to see what comes after it.</p>
            ) : (
              <button onClick={() => setPath([])}>First question</button>
            )}
            {view.crumbs.map((step, i) => (
              <button
                key={i}
                disabled={i + 1 === path.length}
                onClick={() => setPath(path.slice(0, i + 1))}
              >
                {step.question}: {step.yes ? "yes" : "no"}
              </button>
            ))}
          </div>
          <div className="nodes">
            {view.levels.map((level, depth) => (
              <div key={depth} className="level">
                {level.map((node, i) => (
                  <div key={i} className="slot">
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
        <aside className="side">
          <div className="panel-title">
            <h2>Follow egg {egg + 1}</h2>
            <button onClick={() => setEgg((egg + 1) % forest.testEggs)}>Next egg</button>
          </div>
          <Story view={view} />
        </aside>
      </div>
    </>
  );
}

/** The curve from a node down to one of its two children. */
function Link({ yes, followed }: { yes: boolean; followed: boolean }) {
  return (
    <div className={`link ${yes ? "yes" : "no"}${followed ? " followed" : ""}`}>
      <svg viewBox="0 0 100 40" preserveAspectRatio="none" aria-hidden>
        <path
          d={yes ? "M100 0C100 24 0 14 0 40" : "M0 0C0 24 100 14 100 40"}
          vectorEffect="non-scaling-stroke"
        />
      </svg>
      <span>{yes ? "yes" : "no"}</span>
    </div>
  );
}

function Node({ node, open }: { node: TreeNode; open?: () => void }) {
  const { question } = node;
  const total = node.counts.reduce((a, b) => a + b);
  const className = `node${node.followed ? " followed" : ""}`;
  if (!question) {
    const answer = likely(node.counts);
    return (
      <div className={`${className} leaf`}>
        <i style={{ background: COLORS[answer] }} />
        <strong>{CLASSES[answer]}</strong>
        <span>
          {percent(node.counts[answer] / total)} of {total} eggs
        </span>
      </div>
    );
  }
  const [column, limit] = question.text.split(" ≤ ");
  const most = Math.max(...question.bins.map((bin) => bin.reduce((a, b) => a + b)), 1);
  const content = (
    <>
      <strong>{column}</strong>
      <span>
        at most {limit}? · {total} eggs
      </span>
      <div className="histogram" title={`Gini impurity ${node.gini.toFixed(2)}`}>
        {question.bins.map((bin, i) => (
          <div key={i}>
            {bin.map((count, label) => (
              <div
                key={label}
                style={{ height: `${(100 * count) / most}%`, background: COLORS[label] }}
              />
            ))}
          </div>
        ))}
        <div className="split" style={{ left: percent2(question.split) }} />
        {question.egg !== null && (
          <div className="marker" style={{ left: percent2(question.egg) }} />
        )}
      </div>
      <div className="ends">
        <span>{question.low}</span>
        <span>{question.high}</span>
      </div>
    </>
  );
  if (!open) return <div className={className}>{content}</div>;
  return (
    <button className={className} onClick={open} title="Look closer">
      {content}
    </button>
  );
}

const percent2 = (part: number) => `${(100 * part).toFixed(2)}%`;

/** The way of one egg in words. */
function Story({ view }: { view: Tree }) {
  const { egg } = view;
  const right = egg.answer === egg.really;
  return (
    <>
      <p className="muted">
        A new egg answers one question after the other, until it reaches an answer.
      </p>
      <ol className="story">
        {egg.steps.map((step, i) => {
          const [column, limit] = step.question.split(" ≤ ");
          return (
            <li key={i}>
              {column}
              <span>
                <b>{step.value}</b> {step.yes ? "≤" : ">"} {limit}
              </span>
            </li>
          );
        })}
        <li className="end">
          <i style={{ background: COLORS[egg.leaf] }} />
          This tree says <b>{CLASSES[egg.leaf]}</b>
        </li>
      </ol>
      <section>
        <h3>All 100 trees voted</h3>
        <ShareBars shares={share(egg.votes)} />
        <p className={right ? "result right" : "result wrong"}>
          {right ? <Check size={16} /> : <X size={16} />}
          {right
            ? `The forest says ${CLASSES[egg.answer]}, and that is right.`
            : `The forest says ${CLASSES[egg.answer]}, but it became ${CLASSES[egg.really]}.`}
        </p>
      </section>
    </>
  );
}
