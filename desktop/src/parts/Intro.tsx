import { useEffect, useRef, useState } from "react";
import { PRIMARY } from "./Controls";
import { Egg, Hatchling, Nest } from "./Egg";

const STEPS = [
  {
    title: "Every egg has a secret",
    text: "It will thrive, turn out frail, or stay dormant. You only find out when it hatches, after 14 days.",
    picture: [0, 1, 2].map((outcome) => (
      <Hatchling key={outcome} outcome={outcome} className="size-24" />
    )),
  },
  {
    title: "The model makes a guess",
    text: "Keepers check each egg four times. After every check, the model gets a little more sure of the outcome. Strong colors mean it is sure.",
    picture: [30, 65, 100].map((sure) => (
      <Egg
        key={sure}
        color={`color-mix(in oklab, var(--frail) ${sure}%, var(--shell))`}
        shell={2}
        progress={0}
        className="w-20"
      />
    )),
  },
  {
    title: "Warm nests are few",
    text: "A few warm days can save a frail egg, but there is no room for all. Let the model choose, then see if it beats picking at random.",
    picture: (
      <div className="relative h-32 w-32">
        <Egg color="var(--frail)" shell={0} progress={0} className="mx-auto w-20" />
        <Nest className="absolute top-14 left-0 w-32" />
      </div>
    ),
  },
];

export function Intro({ onDone }: { onDone: () => void }) {
  const [step, setStep] = useState(0);
  const dialog = useRef<HTMLDialogElement>(null);
  const next = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    dialog.current!.showModal();
    next.current!.focus(); // or the browser picks Skip
  }, []);
  const { title, text, picture } = STEPS[step];
  const last = step === STEPS.length - 1;
  return (
    <dialog
      ref={dialog}
      className="m-auto w-[440px] rounded-[20px] border border-border bg-surface p-6 text-text shadow-2xl backdrop:bg-black/60"
      aria-labelledby="intro-title"
      onCancel={onDone}
    >
      <div className="mb-6 flex h-44 items-center justify-center gap-6 rounded-card bg-bg">
        {picture}
      </div>
      <h2 id="intro-title" className="text-lg font-semibold tracking-tight">
        {title}
      </h2>
      <p className="mt-1.5 min-h-[66px] leading-relaxed text-muted">{text}</p>
      <footer className="mt-5 flex items-center justify-between">
        <button
          className="h-9 w-24 rounded-pill text-left text-muted hover:text-text"
          onClick={onDone}
        >
          Skip
        </button>
        <span className="text-[13px] text-faint">
          {step + 1} of {STEPS.length}
        </span>
        <button
          ref={next}
          className={PRIMARY}
          onClick={() => (last ? onDone() : setStep(step + 1))}
        >
          {last ? "Start" : "Next"}
        </button>
      </footer>
    </dialog>
  );
}
