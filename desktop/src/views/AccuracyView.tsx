import { ChevronDown } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { api, CLASSES, COLORS, likely, percent, type DecisionMap, type Models } from "../api";
import { CARD, Header, Loading, Meter, Page, SMALL, Tabs, TITLE } from "../parts/Controls";
import { Legend } from "../parts/Shares";
import { useTheme } from "../parts/theme";

const NAMES: Record<string, string> = {
  "Always Thriving": "Always say Thriving",
  "Forest and logistic": "Both together",
};
const ABOUT: Record<string, string> = {
  "Always Thriving": "The laziest guess, to compare with",
  "Nearest neighbors": "Looks at the 25 most similar eggs",
  "Random forest": "Averages 100 trees of questions",
  "Logistic regression": "Adds up points for every score",
  "Forest and logistic": "The average of the two, used in the hatchery",
  "The true rules": "The best possible: these rules made the eggs",
};

export function AccuracyView() {
  const [models, setModels] = useState<Models | null>(null);
  const [stage, setStage] = useState(3);
  const [simulated, setSimulated] = useState("real");
  const [chosen, setChosen] = useState("Forest and logistic");
  useEffect(() => {
    api.models().then(setModels);
  }, []);
  if (!models) return <Loading text="Checking the models…" />;

  const scores = simulated === "real" ? models.real : models.simulated;
  const score = scores.find((score) => score.name === chosen) ?? scores[scores.length - 1];
  const most = models.importance[0][1];
  return (
    <>
      <Header title="Accuracy" about="How often each model is right about eggs it has never seen.">
        <Tabs
          label="Which eggs"
          value={simulated}
          options={[
            { value: "real", name: "400 real eggs" },
            { value: "simulated", name: "3,000 simulated" },
          ]}
          onChange={setSimulated}
        />
      </Header>
      <Page>
        <div className="grid grid-cols-2 items-start gap-4">
          <div className="grid min-w-0 gap-4">
            <section className={`${CARD} grid grid-cols-[minmax(0,1fr)] gap-4`}>
              <div className="flex items-center justify-between gap-3">
                <h3 className={TITLE}>Checks done, of 16</h3>
                <Tabs
                  label="Checks done"
                  value={stage}
                  options={models.stages.map((checks, value) => ({ value, name: String(checks) }))}
                  onChange={setStage}
                />
              </div>
              <div className="-mx-2 grid gap-0.5" role="radiogroup" aria-label="Model">
                {scores.map(({ name, accuracy }) => (
                  <button
                    key={name}
                    className="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-3 gap-y-2 rounded-xl px-3 py-2.5 text-left transition-colors duration-150 hover:bg-raised aria-checked:bg-raised"
                    role="radio"
                    aria-checked={name === score.name}
                    onClick={() => setChosen(name)}
                  >
                    <span>
                      {NAMES[name] ?? name}
                      <small className="block text-[13px] text-faint">{ABOUT[name]}</small>
                    </span>
                    <span className="font-medium">{(100 * accuracy[stage]).toFixed(1)}%</span>
                    <div className="col-span-2">
                      <Meter
                        part={accuracy[stage]}
                        color={name === score.name ? "var(--accent-line)" : "var(--line)"}
                      />
                    </div>
                  </button>
                ))}
              </div>
              <p className={SMALL}>
                {simulated === "real"
                  ? "With 400 eggs, a difference below 4 points can be luck. The Forest screen has a forest of its own, so its number differs a little."
                  : "Nobody can be right every time: some eggs look the same but turn out differently."}
              </p>
            </section>
            <section className={`${CARD} grid grid-cols-[minmax(0,1fr)] gap-4`}>
              <h3 className={TITLE}>What the model looks at most</h3>
              <div className="grid gap-2.5">
                {models.importance.slice(0, 8).map(([name, lost]) => (
                  <div key={name} className="grid grid-cols-[136px_1fr_30px] items-center gap-3">
                    <span className="truncate text-muted">{name}</span>
                    <Meter part={lost / most} color="var(--line)" />
                    <span className="text-right">{(100 * lost).toFixed(1)}</span>
                  </div>
                ))}
              </div>
              <p className={SMALL}>
                Points of accuracy lost when this score gets mixed up between the eggs.
              </p>
            </section>
          </div>
          <div className="grid min-w-0 gap-4">
            <section className={`${CARD} grid grid-cols-[minmax(0,1fr)] gap-4`}>
              <h3 className={TITLE}>
                Mistakes of {(NAMES[score.name] ?? score.name).toLowerCase()}, with all checks done
              </h3>
              <table className="-m-1 w-[calc(100%+8px)] table-fixed border-separate border-spacing-1 text-left">
                <thead>
                  <tr>
                    <th className="w-20 pb-1 text-[13px] font-normal text-faint">It became</th>
                    {CLASSES.map((name) => (
                      <th key={name} className="pb-1 pl-3 text-[13px] font-normal text-faint">
                        Guessed {name}
                      </th>
                    ))}
                  </tr>
                </thead>
                <tbody>
                  {score.confusion.map((counts, really) => {
                    const total = counts.reduce((a, b) => a + b) || 1;
                    return (
                      <tr key={really}>
                        <th className="font-normal text-muted">{CLASSES[really]}</th>
                        {counts.map((count, guess) => (
                          <td
                            key={guess}
                            className={`rounded-lg px-3 py-2 font-medium ${guess === really ? "bg-accent-bg text-accent-fg" : "bg-raised"}`}
                          >
                            {percent(count / total)}
                            <small className="block text-xs font-normal text-muted">
                              {count} eggs
                            </small>
                          </td>
                        ))}
                      </tr>
                    );
                  })}
                </tbody>
              </table>
            </section>
            <MapSection axes={models.axes} />
          </div>
        </div>
      </Page>
    </>
  );
}

function MapSection({ axes }: { axes: [number, string][] }) {
  const [across, setAcross] = useState(5);
  const [up, setUp] = useState(9);
  const [map, setMap] = useState<DecisionMap | null>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  const theme = useTheme();
  useEffect(() => {
    let old = false;
    api.decisionMap(across, up).then((map) => !old && setMap(map));
    return () => {
      old = true;
    };
  }, [across, up]);

  useEffect(() => {
    if (!map) return;
    const { size } = map;
    const style = getComputedStyle(document.documentElement);
    const channels = (name: string) => {
      const hex = style.getPropertyValue(name).trim().slice(1);
      return [0, 2, 4].map((i) => parseInt(hex.slice(i, i + 2), 16));
    };
    const colors = ["--thriving", "--frail", "--dormant"].map(channels);
    const plain = channels("--unsure");
    const image = new ImageData(size, size);
    map.shares.forEach((shares, i) => {
      const guess = likely(shares);
      // A few flat steps are easier to read than a smooth fade.
      const sure = shares[guess] > 0.75 ? 0.6 : shares[guess] > 0.5 ? 0.38 : 0.16;
      colors[guess].forEach((value, channel) => {
        image.data[4 * i + channel] = plain[channel] + (value - plain[channel]) * sure;
      });
      image.data[4 * i + 3] = 255;
    });
    canvas.current!.getContext("2d")!.putImageData(image, 0, 0);
  }, [map, theme]);

  const pick = (label: string, value: number, set: (value: number) => void) => (
    <label className="flex min-w-0 flex-1 items-center gap-2.5 text-muted">
      {label}
      <span className="relative min-w-0 flex-1">
        <select
          className="h-9 w-full appearance-none truncate rounded-xl border border-border bg-raised pr-8 pl-3 text-text"
          value={value}
          onChange={(event) => set(Number(event.target.value))}
        >
          {axes.map(([index, name]) => (
            <option key={index} value={index}>
              {name}
            </option>
          ))}
        </select>
        <ChevronDown
          size={15}
          className="pointer-events-none absolute top-1/2 right-2.5 -translate-y-1/2"
        />
      </span>
    </label>
  );
  // Choosing the score of the other side swaps the two.
  const choose =
    (set: (value: number) => void, other: number, setOther: typeof set, old: number) =>
    (value: number) => {
      if (value === other) setOther(old);
      set(value);
    };
  // Many eggs have the same scores, so move them apart a little.
  const shake = (i: number, step: number) => (((i * step) % 1) - 0.5) * 0.05;
  const clamp = (part: number) => Math.min(0.985, Math.max(0.015, part));
  return (
    <section className={`${CARD} grid grid-cols-[minmax(0,1fr)] gap-4`}>
      <h3 className={TITLE}>Where the model changes its mind</h3>
      <div className="flex gap-4">
        {pick("Across", across, choose(setAcross, up, setUp, across))}
        {pick("Up", up, choose(setUp, across, setAcross, up))}
      </div>
      <div className="relative aspect-[2] overflow-hidden rounded-xl">
        <canvas
          className="absolute size-full"
          ref={canvas}
          width={map?.size ?? 64}
          height={map?.size ?? 64}
        />
        <svg className="absolute size-full" viewBox="0 0 200 100" aria-hidden>
          {map?.dots.map(([x, y, label], i) => (
            <circle
              key={i}
              cx={200 * clamp(x + shake(i, 0.618))}
              cy={100 - 100 * clamp(y + shake(i, 0.755))}
              r="1.4"
              className="stroke-surface [stroke-width:0.5]"
              fill={COLORS[label]}
            />
          ))}
        </svg>
      </div>
      <Legend />
      <p className={SMALL}>
        The background is the model's guess, weaker when unsure. Dots are real eggs. All other
        scores keep their usual value.
      </p>
    </section>
  );
}
