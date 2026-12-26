import { Egg, HelpCircle, Moon, Scale, Sun, Target, Trees, type LucideIcon } from "lucide-react";
import { useEffect, useState } from "react";
import { DEFAULTS, type Settings } from "./api";
import { Intro } from "./parts/Intro";
import { AccuracyView } from "./views/AccuracyView";
import { CompareView } from "./views/CompareView";
import { ForestView } from "./views/ForestView";
import { HatcheryView } from "./views/HatcheryView";

const VIEWS = [
  { id: "hatchery", name: "Hatchery", icon: Egg },
  { id: "compare", name: "Compare", icon: Scale },
  { id: "forest", name: "Forest", icon: Trees },
  { id: "accuracy", name: "Accuracy", icon: Target },
] as const;

const VIEW = "flex min-h-0 flex-1 flex-col";
const SEEN = "intro-seen";
const THEME = "theme";

export function App() {
  const [view, setView] = useState<(typeof VIEWS)[number]["id"]>("hatchery");
  const [settings, setSettings] = useState<Settings>(DEFAULTS);
  const [intro, setIntro] = useState(() => !localStorage.getItem(SEEN));
  const [dark, setDark] = useState(() => localStorage.getItem(THEME) !== "light");

  useEffect(() => {
    document.documentElement.dataset.theme = dark ? "dark" : "light";
  }, [dark]);

  useEffect(() => {
    if (intro) return;
    const press = (event: KeyboardEvent) => {
      const index = Number(event.key) - 1;
      if ((event.target as Element).closest("select")) return; // typing picks an option there
      if (VIEWS[index] && !event.ctrlKey && !event.metaKey && !event.altKey) {
        setView(VIEWS[index].id);
      }
    };
    addEventListener("keydown", press);
    return () => removeEventListener("keydown", press);
  }, [intro]);

  const toggleTheme = () => {
    localStorage.setItem(THEME, dark ? "light" : "dark");
    setDark(!dark);
  };
  const closeIntro = () => {
    localStorage.setItem(SEEN, "yes");
    setIntro(false);
  };

  return (
    <div className="flex h-full">
      <nav
        className="flex w-[76px] shrink-0 flex-col items-center gap-1 bg-surface py-5"
        aria-label="Sections"
      >
        {VIEWS.map(({ id, name, icon }, i) => (
          <RailButton
            key={id}
            name={name}
            icon={icon}
            title={`${name} (${i + 1})`}
            current={view === id}
            onClick={() => setView(id)}
          />
        ))}
        <span className="flex-1" />
        <RailButton
          name="Help"
          icon={HelpCircle}
          title="How it works"
          onClick={() => setIntro(true)}
        />
        <RailButton
          name={dark ? "Light" : "Dark"}
          icon={dark ? Sun : Moon}
          title={dark ? "Light mode" : "Dark mode"}
          onClick={toggleTheme}
        />
      </nav>
      <main className="flex min-w-0 flex-1 flex-col">
        {/* The hatchery stays, so it is as you left it when you come back. */}
        <div className={view === "hatchery" ? VIEW : "hidden"}>
          <HatcheryView
            active={view === "hatchery" && !intro}
            settings={settings}
            onSettings={setSettings}
          />
        </div>
        <div className={view === "compare" ? VIEW : "hidden"}>
          <CompareView active={view === "compare"} settings={settings} />
        </div>
        {view === "forest" && <ForestView />}
        {view === "accuracy" && <AccuracyView />}
      </main>
      {intro && <Intro onDone={closeIntro} />}
    </div>
  );
}

function RailButton(props: {
  name: string;
  icon: LucideIcon;
  title: string;
  current?: boolean;
  onClick: () => void;
}) {
  const Icon = props.icon;
  return (
    <button
      className="flex w-16 flex-col items-center gap-1 rounded-xl py-2 text-[11px] text-muted transition-colors duration-150 hover:bg-hover hover:text-text aria-[current]:bg-accent-bg aria-[current]:text-accent-fg"
      aria-current={props.current ? "page" : undefined}
      title={props.title}
      onClick={props.onClick}
    >
      <Icon size={20} strokeWidth={1.75} />
      {props.name}
    </button>
  );
}
