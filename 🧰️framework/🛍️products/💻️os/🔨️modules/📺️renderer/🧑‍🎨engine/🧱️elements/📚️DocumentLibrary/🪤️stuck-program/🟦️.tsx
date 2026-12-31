/** 🪤️ The cover over a stuck program, with the one way on: a reload, which opens the stored drawing again. */
import { SharedBorderRow } from "@semio-tech/ui-react";
import * as React from "../../⚛️react-port/🟦️.ts";
import { commandStallWatch } from "../../🔌️PluginRuntime/🧵️turn-dispatch/🟦️.ts";
import { createStuckWatchV1, stuckProgramTextV1 } from "./🟦️.ts";

/** 🪟️ The dialog itself. It scrolls and is centred by its margins, so a low window clips neither edge. */
export function StuckProgramPanelV1({ locale, unsaved, onGoOn }: Readonly<{ locale: string; unsaved: boolean; onGoOn: () => void }>): React.ReactElement {
  const sentence = React.useId();
  return <div role="alertdialog" aria-modal="true" aria-labelledby={sentence} data-semio-stuck-program={unsaved ? "unsaved" : "saved"} className="fixed inset-0 z-[100] flex overflow-y-auto bg-background/80 p-double">
    <SharedBorderRow orientation="vertical" className="m-auto w-full max-w-lg shrink-0 bg-background text-sm">
      <p id={sentence} data-shared-border-cell="" className="p-single [overflow-wrap:anywhere]">{stuckProgramTextV1(locale, unsaved ? "unsaved" : "saved")}</p>
      <button data-shared-border-cell="" type="button" autoFocus className="min-h-6 px-single underline pointer-coarse:min-h-11" data-semio-stuck-program-go-on="" onClick={onGoOn}>{stuckProgramTextV1(locale, "goOn")}</button>
    </SharedBorderRow>
  </div>;
}

/** 👁️ Looks once a second whether a held lane stopped moving, and then lays the dialog over everything. */
export function StuckProgramCoverV1({ locale, unsaved, actorId }: Readonly<{ locale: string; unsaved: boolean; actorId: string | null }>): React.ReactElement | null {
  const [stuckActor, setStuckActor] = React.useState<string | null>(null);
  React.useEffect(() => {
    setStuckActor(null);
    if (actorId === null) return;
    const watch = createStuckWatchV1();
    const look = setInterval(() => { setStuckActor(watch.stuck(commandStallWatch.stalls().filter((stall) => stall.actorId === actorId), performance.now()) ? actorId : null); }, 1_000);
    return () => clearInterval(look);
  }, [actorId]);
  return actorId !== null && stuckActor === actorId ? <StuckProgramPanelV1 locale={locale} unsaved={unsaved} onGoOn={() => window.location.reload()} /> : null;
}
