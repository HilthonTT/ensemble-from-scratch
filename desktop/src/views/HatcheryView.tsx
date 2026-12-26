import { Pause, Play, RotateCcw, SlidersHorizontal, X } from "lucide-react";
import { useEffect, useMemo, useRef, useState } from "react";
import {
  api,
  CLASSES,
  COLORS,
  DEFAULTS,
  likely,
  percent,
  POLICIES,
  whole,
  type EggView,
  type Policy,
  type Settings,
  type SmallEgg,
  type Snapshot,
} from "../api";
import { LineChart, useWidth } from "../parts/Chart";
import { Header, Loading, Segmented, Slider } from "../parts/Controls";
import { Egg, Hatchling, Nest, shellColor } from "../parts/Egg";
import { Legend, ShareBars } from "../parts/Shares";

/** Milliseconds between two looks at the hatchery. */
const TICK = 100;
const CELL = { width: 82, height: 104 };
const SPEEDS = [
  { value: 0.5, name: "Slow" },
  { value: 2, name: "Normal" },
  { value: 6, name: "Fast" },
];

type Props = {
  active: boolean;
  settings: Settings;
  onSettings: (settings: Settings) => void;
};

export function HatcheryView({ active, settings, onSettings }: Props) {
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null);
  const [playing, setPlaying] = useState(true);
  const [speed, setSpeed] = useState(2);
  const [selected, setSelected] = useState<number | null>(null);
  const [egg, setEgg] = useState<EggView | null>(null);
  const [open, setOpen] = useState(false);
  const running = active && playing && snapshot !== null;

  useEffect(() => {
    api.start(settings).then(setSnapshot);
  }, []);

  // Asks for the next moment, and waits for the answer before asking again.
  useEffect(() => {
    if (!running) return;
    let stopped = false;
    let timer = 0;
    const next = async () => {
      const started = performance.now();
      const answer = await api.tick((speed * TICK) / 1000);
      if (stopped) return;
      setSnapshot(answer);
      timer = window.setTimeout(next, Math.max(0, TICK - (performance.now() - started)));
    };
    timer = window.setTimeout(next, TICK);
    return () => {
      stopped = true;
      clearTimeout(timer);
    };
  }, [running, speed]);

  useEffect(() => {
    if (selected === null) return setEgg(null);
    let old = false;
    api.egg(selected).then((view) => !old && setEgg(view));
    return () => {
      old = true;
    };
  }, [selected, snapshot]);

  useEffect(() => {
    if (!active) return;
    const press = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        setSelected(null);
        setOpen(false);
      }
      // On a button, space already presses that button.
      if (event.key === " " && !(event.target as Element).closest("button, input")) {
        event.preventDefault();
        setPlaying((playing) => !playing);
      }
    };
    addEventListener("keydown", press);
    return () => removeEventListener("keydown", press);
  }, [active]);

  const change = (settings: Settings) => {
    onSettings(settings);
    api.configure(settings).then(setSnapshot);
  };
  // Replays the same eggs with the other rule, or the results of both would mix.
  const choose = (policy: Policy) => {
    const next = { ...settings, policy };
    onSettings(next);
    setSelected(null);
    api.start(next, snapshot!.day).then(setSnapshot);
  };
  const restart = () => {
    setSelected(null);
    api.start(settings).then(setSnapshot);
    setPlaying(true);
  };

  if (!snapshot) return <Loading text="Training the models on 1,600 eggs…" />;
  return (
    <>
      <Header title="Hatchery" about={`Day ${Math.floor(snapshot.day)}`}>
        <Segmented label="Speed" value={speed} options={SPEEDS} onChange={setSpeed} />
        <button
          className="icon"
          onClick={restart}
          title="Start again from day 0"
          aria-label="Start again"
        >
          <RotateCcw size={17} />
        </button>
        <button className="primary play" onClick={() => setPlaying(!playing)}>
          {playing ? (
            <Pause size={16} fill="currentColor" />
          ) : (
            <Play size={16} fill="currentColor" />
          )}
          {playing ? "Pause" : "Play"}
        </button>
      </Header>
      <div className="hatchery">
        <div className="hatchery-main">
          <div className="rule">
            <h2>Who gets the warm nests?</h2>
            <button aria-expanded={open} onClick={() => setOpen(!open)}>
              <SlidersHorizontal size={15} />
              Settings
            </button>
            <Segmented
              label="Who gets the warm nests"
              value={settings.policy}
              options={Object.entries(POLICIES).map(([value, { name }]) => ({
                value: value as Policy,
                name,
              }))}
              onChange={choose}
            />
            <p className="muted">
              {POLICIES[settings.policy].about} Every rule gets the same eggs.
            </p>
          </div>
          <Scene snapshot={snapshot} selected={selected} onSelect={setSelected} />
        </div>
        <aside className="side">
          {open ? (
            <SettingsPanel settings={settings} onChange={change} onClose={() => setOpen(false)} />
          ) : egg ? (
            <EggPanel egg={egg} onClose={() => setSelected(null)} />
          ) : (
            <Results snapshot={snapshot} onSelect={setSelected} />
          )}
        </aside>
      </div>
    </>
  );
}

/** Keeps every egg in its own place on the floor, so only eggs that really move do. */
function useFloor(eggs: SmallEgg[]) {
  const places = useRef(new Map<number, number>());
  return useMemo(() => {
    const floor = eggs.filter((egg) => egg.nest === null);
    const here = new Set(floor.map((egg) => egg.id));
    for (const id of places.current.keys()) {
      if (!here.has(id)) places.current.delete(id);
    }
    const taken = new Set(places.current.values());
    let free = 0;
    for (const { id } of floor) {
      if (places.current.has(id)) continue;
      while (taken.has(free)) free++;
      places.current.set(id, free);
      taken.add(free);
    }
    return new Map(places.current);
  }, [eggs]);
}

function Scene(props: {
  snapshot: Snapshot;
  selected: number | null;
  onSelect: (id: number) => void;
}) {
  const { snapshot } = props;
  const [ref, width] = useWidth();
  const floor = useFloor(snapshot.eggs);
  const columns = Math.max(1, Math.floor(width / CELL.width));
  const cell = (width - 8) / columns;
  const place = (index: number, top: number) => ({
    x: 4 + (index % columns) * cell + (cell - CELL.width) / 2,
    y: top + Math.floor(index / columns) * CELL.height,
  });
  const rows = (count: number) => Math.ceil(count / columns);

  const nestsTop = 44;
  const floorTop = nestsTop + rows(snapshot.nests) * CELL.height + 70;
  const last = Math.max(-1, ...floor.values());
  const height = floorTop + rows(last + 1) * CELL.height + 8;
  const used = snapshot.eggs.length - floor.size;

  return (
    <div className="scene" ref={ref}>
      <div className="scene-inner" style={{ height }}>
        <div className="nest-area" style={{ height: floorTop - 52 }}>
          <h3>
            Warm nests
            <span>
              {used} of {snapshot.nests} in use
            </span>
          </h3>
        </div>
        <h3 className="floor-title" style={{ top: floorTop - 34 }}>
          Waiting eggs
          <span>{floor.size}</span>
          <Legend />
        </h3>
        {width > 0 &&
          Array.from({ length: snapshot.nests }, (_, i) => {
            const { x, y } = place(i, nestsTop);
            const egg = snapshot.eggs.find((egg) => egg.nest === i);
            return (
              <div
                key={i}
                className="nest-place"
                style={{ transform: `translate(${x}px, ${y}px)` }}
              >
                <Nest warm={egg !== undefined && snapshot.wood >= 1} />
              </div>
            );
          })}
        {width > 0 &&
          snapshot.eggs.map((egg) => {
            const { x, y } =
              egg.nest === null ? place(floor.get(egg.id)!, floorTop) : place(egg.nest, nestsTop);
            const guess = likely(egg.shares);
            const text = `${CLASSES[guess]} ${percent(egg.shares[guess])}`;
            return (
              <button
                key={egg.id}
                className={egg.nest === null ? "egg-place" : "egg-place nested"}
                aria-pressed={props.selected === egg.id}
                aria-label={`Egg ${egg.id}, likely ${text}`}
                style={{ transform: `translate(${x}px, ${y}px)` }}
                onClick={() => props.onSelect(egg.id)}
              >
                <Egg color={shellColor(egg.shares)} shell={egg.shell} progress={egg.progress} />
                <span>{text}</span>
              </button>
            );
          })}
      </div>
    </div>
  );
}

function Results({ snapshot, onSelect }: { snapshot: Snapshot; onSelect: (id: number) => void }) {
  const total = snapshot.hatched.reduce((a, b) => a + b);
  const frail = snapshot.saved + snapshot.hatched[1];
  const [judged, right] = snapshot.judged[snapshot.judged.length - 1];
  const { coins } = snapshot;
  return (
    <>
      <section>
        <p className="big">{snapshot.saved}</p>
        <p>
          {total === 0
            ? "frail eggs saved. The first eggs hatch on day 14."
            : `of ${frail} frail eggs saved by a warm nest`}
        </p>
      </section>
      <section>
        <h3>
          Hatched
          <span>{total}</span>
        </h3>
        <div className="stack">
          {snapshot.hatched.map((count, i) => (
            <div key={i} style={{ flexGrow: count, background: COLORS[i] }} />
          ))}
        </div>
        <dl className="facts three">
          {CLASSES.map((name, i) => (
            <div key={name}>
              <dt>{name}</dt>
              <dd>{snapshot.hatched[i]}</dd>
            </div>
          ))}
        </dl>
      </section>
      {snapshot.newest.length > 0 && (
        <section>
          <h3>Just hatched</h3>
          <div className="newest">
            {snapshot.newest.map(({ id, outcome, saved }) => (
              <button
                key={id}
                className={saved ? "saved" : undefined}
                title={`Egg ${id}: ${CLASSES[outcome]}${saved ? ", saved by its nest" : ""}`}
                aria-label={`Egg ${id}: ${CLASSES[outcome]}${saved ? ", saved by its nest" : ""}`}
                onClick={() => onSelect(id)}
              >
                <Hatchling outcome={outcome} />
                {saved && <span>saved</span>}
              </button>
            ))}
          </div>
        </section>
      )}
      <section>
        <h3>
          Coins
          <span>{whole(snapshot.money)}</span>
        </h3>
        <LineChart
          label="Coins over time"
          height={140}
          x={[0, Math.max(20, Math.ceil(snapshot.day))]}
          y={[0, 1000]}
          xName="Day"
          format={(value) => whole(value)}
          series={[{ name: "Coins", color: "var(--ink)", points: coins }]}
        />
      </section>
      <p className="muted">
        {judged > 0 &&
          `With all checks done, ${percent(right / judged)} of the guesses were right. `}
        Click an egg to follow it.
      </p>
    </>
  );
}

function EggPanel({ egg, onClose }: { egg: EggView; onClose: () => void }) {
  const guess = likely(egg.shares);
  const hatched = egg.outcome !== null;
  const daysLeft = Math.max(1, Math.round(egg.daysLeft));
  const line = (index: number) => ({
    name: CLASSES[index],
    color: COLORS[index],
    dots: true,
    points: egg.opinions.map(([day, shares]) => [day, shares[index]] as [number, number]),
  });
  return (
    <>
      <PanelTitle title={`Egg ${egg.id}`} onClose={onClose} />
      <div className="egg-portrait">
        {hatched ? (
          <Hatchling outcome={egg.outcome!} />
        ) : (
          <Egg
            color={shellColor(egg.shares)}
            shell={egg.shellIndex}
            progress={1 - egg.daysLeft / 14}
          />
        )}
        <div>
          <strong>
            {hatched
              ? CLASSES[egg.outcome!]
              : `${CLASSES[guess]}, ${percent(egg.shares[guess])} sure`}
          </strong>
          <p className="muted">
            {egg.saved
              ? "It was frail, but its warm nest saved it."
              : hatched
                ? `The last guess was ${CLASSES[guess]}.`
                : daysLeft === 1
                  ? "Hatches in 1 day"
                  : `Hatches in ${daysLeft} days`}
          </p>
        </div>
      </div>
      <section>
        <h3>{hatched ? "The last guess" : "What the model expects"}</h3>
        <ShareBars shares={egg.shares} />
      </section>
      <section>
        <h3>How the guess changed</h3>
        <LineChart
          label="The model's guess after each check"
          height={170}
          x={[0, 14]}
          y={[0, 1]}
          xName="Days after arrival"
          format={percent}
          series={CLASSES.map((_, i) => line(i))}
        />
      </section>
      <dl className="facts">
        <div>
          <dt>Checks known</dt>
          <dd>
            {egg.known} of {egg.checks}
          </dd>
        </div>
        <div>
          <dt>Warm days</dt>
          <dd>
            {egg.warm}
            {egg.nested && ", in a nest now"}
          </dd>
        </div>
        <div>
          <dt>Shell</dt>
          <dd>{egg.shell}</dd>
        </div>
      </dl>
    </>
  );
}

function PanelTitle({ title, onClose }: { title: string; onClose: () => void }) {
  return (
    <div className="panel-title">
      <h2>{title}</h2>
      <button className="icon quiet" onClick={onClose} aria-label="Close">
        <X size={18} />
      </button>
    </div>
  );
}

function SettingsPanel(props: {
  settings: Settings;
  onChange: (settings: Settings) => void;
  onClose: () => void;
}) {
  const { settings } = props;
  const set = (part: Partial<Settings>) => props.onChange({ ...settings, ...part });
  return (
    <>
      <PanelTitle title="Settings" onClose={props.onClose} />
      <Slider
        label="Warm nests"
        value={settings.nests}
        min={0}
        max={30}
        onChange={(nests) => set({ nests })}
      />
      <Slider
        label="New eggs a day"
        value={settings.eggsADay}
        min={1}
        max={15}
        onChange={(eggsADay) => set({ eggsADay })}
      />
      <Slider
        label="Keepers"
        hint="With too few keepers, eggs miss some of their checks."
        value={settings.keepers}
        min={0}
        max={6}
        onChange={(keepers) => set({ keepers })}
      />
      <details>
        <summary>More settings</summary>
        <Slider
          label="Frail eggs a nest can save"
          hint="An assumption: the data says nothing about care."
          value={settings.careEffect}
          min={0}
          max={1}
          step={0.05}
          format={percent}
          onChange={(careEffect) => set({ careEffect })}
        />
        <Slider
          label="Warm days an egg needs"
          value={settings.warmDays}
          min={1}
          max={12}
          onChange={(warmDays) => set({ warmDays })}
        />
        <Slider
          label="Least chance of Frail"
          hint="The model skips eggs below this."
          value={settings.minFrail}
          min={0}
          max={0.9}
          step={0.05}
          format={percent}
          onChange={(minFrail) => set({ minFrail })}
        />
        <Slider
          label="Checks that get skipped"
          value={settings.skipChance}
          min={0}
          max={0.5}
          step={0.01}
          format={percent}
          onChange={(skipChance) => set({ skipChance })}
        />
        <Slider
          label="Scores change over time"
          hint="How much every score moves in 100 days."
          value={settings.drift}
          min={-3}
          max={3}
          step={0.5}
          onChange={(drift) => set({ drift })}
        />
        <Slider
          label="Train again every"
          hint="Learns from the newest eggs. Takes a moment each time."
          value={settings.retrainEvery}
          min={0}
          max={60}
          step={5}
          format={(days) => (days ? `${days} days` : "never")}
          onChange={(retrainEvery) => set({ retrainEvery })}
        />
        <label className="check">
          <input
            type="checkbox"
            checked={settings.fastWood}
            onChange={(event) => set({ fastWood: event.target.checked })}
          />
          <span>
            Buy firewood nearby
            <span className="hint">Arrives fast, but costs 2 coins instead of 1.2.</span>
          </span>
        </label>
      </details>
      <button
        onClick={() =>
          props.onChange({ ...DEFAULTS, policy: settings.policy, seed: settings.seed })
        }
      >
        Back to the defaults
      </button>
    </>
  );
}
