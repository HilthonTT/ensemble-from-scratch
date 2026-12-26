import { useEffect, useRef, useState } from "react";
import { Egg, Hatchling, Nest } from "./Egg";

const STEPS = [
  {
    title: "Every egg has a secret",
    text: "It will thrive, turn out frail, or stay dormant. You only find out when it hatches, after 14 days.",
    picture: [0, 1, 2].map((outcome) => <Hatchling key={outcome} outcome={outcome} />),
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
      />
    )),
  },
  {
    title: "You have ten warm nests",
    text: "A few warm days can save a frail egg, but there is not enough room for all. Let the model choose, then see if it beats picking at random.",
    picture: (
      <div className="intro-nest">
        <Egg color="var(--frail)" shell={0} progress={0} />
        <Nest warm />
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
    <dialog ref={dialog} className="intro" aria-labelledby="intro-title" onCancel={onDone}>
      <div className="intro-picture">{picture}</div>
      <h2 id="intro-title">{title}</h2>
      <p>{text}</p>
      <footer>
        <button className="quiet" onClick={onDone}>
          Skip
        </button>
        <span className="muted">
          {step + 1} of {STEPS.length}
        </span>
        <button
          ref={next}
          className="primary"
          onClick={() => (last ? onDone() : setStep(step + 1))}
        >
          {last ? "Open the hatchery" : "Next"}
        </button>
      </footer>
    </dialog>
  );
}
