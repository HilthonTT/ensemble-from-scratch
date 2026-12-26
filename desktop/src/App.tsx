import { Egg, HelpCircle, Moon, Scale, Sun, Target, Trees } from "lucide-react";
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

const SEEN = "intro-seen";
const THEME = "theme";

export function App() {
  const [view, setView] = useState<(typeof VIEWS)[number]["id"]>("hatchery");
  const [settings, setSettings] = useState<Settings>(DEFAULTS);
  const [intro, setIntro] = useState(() => !localStorage.getItem(SEEN));
  const [dark, setDark] = useState(() => {
    const chosen = localStorage.getItem(THEME);
    return chosen ? chosen === "dark" : matchMedia("(prefers-color-scheme: dark)").matches;
  });

  useEffect(() => {
    document.documentElement.dataset.theme = dark ? "dark" : "light";
  }, [dark]);

  useEffect(() => {
    const press = (event: KeyboardEvent) => {
      const index = Number(event.key) - 1;
      if (VIEWS[index] && !event.ctrlKey && !event.metaKey && !event.altKey) {
        setView(VIEWS[index].id);
      }
    };
    addEventListener("keydown", press);
    return () => removeEventListener("keydown", press);
  }, []);

  const toggleTheme = () => {
    localStorage.setItem(THEME, dark ? "light" : "dark");
    setDark(!dark);
  };
  const closeIntro = () => {
    localStorage.setItem(SEEN, "yes");
    setIntro(false);
  };

  return (
    <div className="shell">
      <nav className="sidebar" aria-label="Sections">
        <p className="brand">Prediction Simulator</p>
        {VIEWS.map(({ id, name, icon: Icon }, i) => (
          <button
            key={id}
            aria-current={view === id ? "page" : undefined}
            title={`${name} (${i + 1})`}
            onClick={() => setView(id)}
          >
            <Icon size={18} strokeWidth={1.9} />
            {name}
          </button>
        ))}
        <div className="sidebar-end">
          <button onClick={() => setIntro(true)}>
            <HelpCircle size={18} strokeWidth={1.9} />
            How it works
          </button>
          <button onClick={toggleTheme}>
            {dark ? <Sun size={18} strokeWidth={1.9} /> : <Moon size={18} strokeWidth={1.9} />}
            {dark ? "Light mode" : "Dark mode"}
          </button>
        </div>
      </nav>
      <main>
        {/* The hatchery stays, so it is as you left it when you come back. */}
        <div className="view" hidden={view !== "hatchery"}>
          <HatcheryView
            active={view === "hatchery" && !intro}
            settings={settings}
            onSettings={setSettings}
          />
        </div>
        <div className="view" hidden={view !== "compare"}>
          <CompareView active={view === "compare"} settings={settings} />
        </div>
        {view === "forest" && <ForestView />}
        {view === "accuracy" && <AccuracyView />}
      </main>
      {intro && <Intro onDone={closeIntro} />}
    </div>
  );
}
