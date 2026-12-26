import { useEffect, useRef, useState } from "react";
import { api, CLASSES, COLORS, likely, percent, type DecisionMap, type Models } from "../api";
import { Header, Loading, Segmented } from "../parts/Controls";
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
        <Segmented
          label="Which eggs"
          value={simulated}
          options={[
            { value: "real", name: "400 real eggs" },
            { value: "simulated", name: "3,000 simulated" },
          ]}
          onChange={setSimulated}
        />
      </Header>
      <div className="page two">
        <div>
          <section>
            <div className="inline spread">
              <h3>Checks done, of 16</h3>
              <Segmented
                label="Checks done"
                value={stage}
                options={models.stages.map((checks, value) => ({ value, name: String(checks) }))}
                onChange={setStage}
              />
            </div>
            <div className="models" role="radiogroup" aria-label="Model">
              {scores.map(({ name, accuracy }) => (
                <button
                  key={name}
                  role="radio"
                  aria-checked={name === score.name}
                  onClick={() => setChosen(name)}
                >
                  <span>
                    {NAMES[name] ?? name}
                    <small>{ABOUT[name]}</small>
                  </span>
                  <b>{(100 * accuracy[stage]).toFixed(1)}%</b>
                  <div className="track">
                    <div style={{ width: percent(accuracy[stage]) }} />
                  </div>
                </button>
              ))}
            </div>
            <p className="muted">
              {simulated === "real"
                ? "With 400 eggs, a difference below 4 points can be luck."
                : "Nobody can be right every time: some eggs look the same but turn out differently."}
            </p>
          </section>
          <section>
            <h3>What the model looks at most</h3>
            <div className="importance">
              {models.importance.slice(0, 8).map(([name, lost]) => (
                <div key={name}>
                  <span>{name}</span>
                  <div className="track">
                    <div style={{ width: percent(Math.max(0, lost / most)) }} />
                  </div>
                  <b>{(100 * lost).toFixed(1)}</b>
                </div>
              ))}
            </div>
            <p className="muted">
              Points of accuracy lost when this score gets mixed up between the eggs.
            </p>
          </section>
        </div>
        <div>
          <section>
            <h3>
              Mistakes of {(NAMES[score.name] ?? score.name).toLowerCase()}, with all checks done
            </h3>
            <table className="confusion">
              <thead>
                <tr>
                  <th>It became</th>
                  {CLASSES.map((name) => (
                    <th key={name}>Guessed {name}</th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {score.confusion.map((counts, really) => {
                  const total = counts.reduce((a, b) => a + b) || 1;
                  return (
                    <tr key={really}>
                      <th>{CLASSES[really]}</th>
                      {counts.map((count, guess) => (
                        <td
                          key={guess}
                          className={guess === really ? "right" : undefined}
                          style={{ "--share": percent(count / total) } as React.CSSProperties}
                        >
                          {percent(count / total)}
                          <small>{count} eggs</small>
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
    const plain = channels("--map-unsure");
    const image = new ImageData(size, size);
    map.shares.forEach((shares, i) => {
      const guess = likely(shares);
      const sure = Math.min(1, (shares[guess] - 1 / 3) * 1.6) * 0.75;
      colors[guess].forEach((value, channel) => {
        image.data[4 * i + channel] = plain[channel] + (value - plain[channel]) * sure;
      });
      image.data[4 * i + 3] = 255;
    });
    canvas.current!.getContext("2d")!.putImageData(image, 0, 0);
  }, [map, theme]);

  const pick = (label: string, value: number, set: (value: number) => void) => (
    <label className="pick">
      {label}
      <select value={value} onChange={(event) => set(Number(event.target.value))}>
        {axes.map(([index, name]) => (
          <option key={index} value={index}>
            {name}
          </option>
        ))}
      </select>
    </label>
  );
  // Many eggs have the same scores, so move them apart a little.
  const shake = (i: number, step: number) => (((i * step) % 1) - 0.5) * 0.05;
  const clamp = (part: number) => Math.min(0.985, Math.max(0.015, part));
  return (
    <section>
      <h3>Where the model changes its mind</h3>
      <div className="inline">
        {pick("Across", across, setAcross)}
        {pick("Up", up, setUp)}
      </div>
      <div className="map">
        <canvas ref={canvas} width={map?.size ?? 64} height={map?.size ?? 64} />
        <svg viewBox="0 0 200 100" aria-hidden>
          {map?.dots.map(([x, y, label], i) => (
            <circle
              key={i}
              cx={200 * clamp(x + shake(i, 0.618))}
              cy={100 - 100 * clamp(y + shake(i, 0.755))}
              r="1.3"
              fill={COLORS[label]}
            />
          ))}
        </svg>
      </div>
      <Legend />
      <p className="muted">
        The background is the model's guess, weaker when unsure. Dots are real eggs. All other
        scores keep their usual value.
      </p>
    </section>
  );
}
