import { useEffect, useRef, useState } from "react";
import {
  api,
  percent,
  POLICIES,
  type Estimate,
  type Policy,
  type Rule,
  type Settings,
} from "../api";
import { LineChart } from "../parts/Chart";
import { Header, Segmented } from "../parts/Controls";

const LENGTHS = [
  { value: 10, name: "Quick" },
  { value: 20, name: "Normal" },
  { value: 80, name: "Precise" },
];
const DAYS = 120;
const RULES: Policy[] = ["perfect", "model", "random", "oldest"];

const MEASURES = {
  saved: { name: "Eggs saved", title: "Frail eggs saved, out of every 100 hatched" },
  gain: { name: "Coins gained", title: "Coins gained a day, compared with no nests" },
} as const;
type Measure = keyof typeof MEASURES;

/** The model stands out, the others stay grey. Outcome colors would mean something else. */
const STYLES: Record<Policy, { color: string; dash?: string; width: number }> = {
  model: { color: "var(--ember)", width: 3.5 },
  perfect: { color: "var(--ink)", dash: "6 5", width: 2 },
  random: { color: "var(--ink-3)", width: 2 },
  oldest: { color: "var(--ink-3)", dash: "1.5 5", width: 2.5 },
  nobody: { color: "var(--ink-3)", width: 2 },
};

const range = ([average, margin]: Estimate) => `${average.toFixed(1)} ± ${margin.toFixed(1)}`;

export function CompareView({ active, settings }: { active: boolean; settings: Settings }) {
  const [repeats, setRepeats] = useState(20);
  const [rules, setRules] = useState<Rule[] | null>(null);
  const [tested, setTested] = useState<Settings | null>(null);
  const [progress, setProgress] = useState<number | null>(null);
  const [nests, setNests] = useState(10);
  const [measure, setMeasure] = useState<Measure>("saved");
  const started = useRef(false);
  const running = progress !== null;

  const run = async () => {
    setProgress(0);
    const answer = await api.compare(settings, repeats, DAYS);
    if (answer) {
      setRules(answer);
      setTested(settings);
    }
    setProgress(null);
  };

  // The first visit should show an answer, not an empty page.
  useEffect(() => {
    if (!active || started.current) return;
    started.current = true;
    run();
  }, [active]);

  useEffect(() => {
    if (!running) return;
    const timer = setInterval(async () => {
      const { done, total } = await api.compareProgress();
      setProgress((now) => (now === null || !total ? now : done / total));
    }, 150);
    return () => clearInterval(timer);
  }, [running]);

  const { policy: _, nests: __, seed: ___, ...now } = settings;
  const changed =
    tested !== null &&
    Object.entries(now).some(([key, value]) => tested[key as keyof Settings] !== value);

  return (
    <>
      <Header
        title="Compare"
        about="Is the model better than a simple rule? Every rule gets exactly the same eggs."
      >
        <Segmented
          label="Length of the test"
          value={repeats}
          options={LENGTHS}
          onChange={setRepeats}
        />
        {running ? (
          <button onClick={() => api.compareStop()}>Stop</button>
        ) : (
          <button className="primary" onClick={run}>
            Run again
          </button>
        )}
      </Header>
      <div className="page">
        {running && (
          <div className="progress" role="progressbar" aria-valuenow={Math.round(100 * progress)}>
            <p>
              Running {repeats * 30} hatcheries of {DAYS} days…
            </p>
            <div className="track">
              <div style={{ width: percent(progress) }} />
            </div>
          </div>
        )}
        {changed && !running && (
          <p className="notice">You changed the settings. Run again to see what that does.</p>
        )}
        {!rules && !running && <p className="muted">Stopped. Run again to see the answer.</p>}
        {rules && (
          <Answer
            rules={rules}
            nests={nests}
            onNests={setNests}
            measure={measure}
            onMeasure={setMeasure}
            careEffect={tested!.careEffect}
          />
        )}
      </div>
    </>
  );
}

function Answer(props: {
  rules: Rule[];
  nests: number;
  onNests: (nests: number) => void;
  measure: Measure;
  onMeasure: (measure: Measure) => void;
  careEffect: number;
}) {
  const { rules, nests, measure } = props;
  const counts = [...new Set(rules.map((rule) => rule.nests))];
  const find = (policy: Policy, count = nests) =>
    rules.find((rule) => rule.policy === policy && rule.nests === count)!;
  const model = find("model").saved;
  const random = find("random").saved;
  const clear = Math.abs(model[0] - random[0]) > model[1] + random[1];
  const verdict = !clear
    ? "The model is about as good as picking at random."
    : model[0] > random[0]
      ? `The model saves ${(model[0] / Math.max(random[0], 0.1)).toFixed(1)} times as many eggs as picking at random.`
      : "Picking at random saves more eggs than the model.";
  const shown = RULES.map((policy) => ({ policy, value: find(policy)[measure] }));
  const most = Math.max(...shown.map(({ value }) => Math.abs(value[0])), 0.1);
  const negative = shown.some(({ value }) => value[0] < 0);

  return (
    <>
      <div className="verdict">
        <h2>{verdict}</h2>
        <div className="inline">
          <span>With</span>
          <Segmented
            label="Warm nests"
            value={nests}
            options={counts.map((value) => ({ value, name: String(value) }))}
            onChange={props.onNests}
          />
          <span>warm nests</span>
        </div>
      </div>
      <div className="inline spread">
        <h3>{MEASURES[measure].title}</h3>
        <Segmented
          label="What to compare"
          value={measure}
          options={Object.entries(MEASURES).map(([value, { name }]) => ({
            value: value as Measure,
            name,
          }))}
          onChange={props.onMeasure}
        />
      </div>
      <div className="ranking">
        {shown.map(({ policy, value }) => {
          const width = `${(Math.abs(value[0]) / most) * (negative ? 50 : 100)}%`;
          const side = value[0] < 0 ? { right: "50%" } : { left: negative ? "50%" : 0 };
          return (
            <div key={policy} title={POLICIES[policy].about}>
              <span>{POLICIES[policy].name}</span>
              <div className="lane">
                <div
                  style={{
                    width,
                    ...side,
                    background: policy === "model" ? "var(--ember)" : "var(--bar)",
                  }}
                />
              </div>
              <b>{range(value)}</b>
            </div>
          );
        })}
      </div>
      <h3>With more or fewer nests</h3>
      <LineChart
        label={MEASURES[measure].title}
        height={270}
        names
        x={[0, Math.max(...counts)]}
        xName="Warm nests"
        format={(value) => String(Number(value.toFixed(1)))}
        series={RULES.map((policy) => ({
          name: POLICIES[policy].name,
          ...STYLES[policy],
          points: counts.map((count) => [count, find(policy, count)[measure][0]]),
          margins: counts.map((count) => find(policy, count)[measure][1]),
        }))}
      />
      <p className="muted">
        This assumes a warm nest saves {percent(props.careEffect)} of the frail eggs. The data
        cannot confirm that number. Change it under Settings in the hatchery.
      </p>
      <details>
        <summary>All numbers</summary>
        <table>
          <thead>
            <tr>
              <th>Warm nests</th>
              <th>Who gets them</th>
              <th>Saved per 100</th>
              <th>Coins gained a day</th>
              <th>Coins a day</th>
              <th>Nests on frail eggs</th>
            </tr>
          </thead>
          <tbody>
            {rules
              .filter((rule) => rule.policy !== "nobody")
              .map((rule) => (
                <tr
                  key={rule.policy + rule.nests}
                  className={rule.policy === "model" ? "strong" : undefined}
                >
                  <td>{rule.nests}</td>
                  <td>{POLICIES[rule.policy].name}</td>
                  <td>{range(rule.saved)}</td>
                  <td>{range(rule.gain)}</td>
                  <td>{range(rule.profit)}</td>
                  <td>{percent(rule.wellUsed[0])}</td>
                </tr>
              ))}
          </tbody>
        </table>
      </details>
    </>
  );
}
