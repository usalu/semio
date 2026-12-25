/** 🫥️ What an empty flow canvas offers someone who may edit it: searching for a first node, or opening the app's example.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | NodeGraph}.
 */

import { useContext, useId, type SyntheticEvent } from "../../⚛️react-port/🟦️.ts";
import { SurfaceStartsContextV1 } from "../../🈳️empty-state/🟦️.tsx";
import { catalogueText } from "../🧩️extension-texts/🟦️.ts";
import LABELS from "./🗣️labels/🔣️.json";

const BUTTON_CLASS = "pointer-events-auto flex min-h-11 min-w-11 items-center rounded border border-border bg-background px-3 py-1 text-sm text-foreground";

const stop = (event: SyntheticEvent): void => event.stopPropagation();

/** 🫥️ One sentence and its starts, centred; only the buttons take the pointer. */
export function GraphEmptyHint({ language, onSearch }: Readonly<{ language: string; onSearch: () => void }>) {
  const starts = useContext(SurfaceStartsContextV1);
  const example = starts?.examples[0];
  const messageId = useId();
  return (
    <div className="pointer-events-none absolute inset-0 z-30 flex items-center justify-center p-4" data-graph-empty-hint="">
      <div role="group" aria-labelledby={messageId} className="flex max-w-prose flex-col items-center gap-3 text-center" onContextMenu={stop} onKeyDown={(event) => { if (event.key === "Enter" || event.key === " ") event.stopPropagation(); }}>
        <p id={messageId} className="m-0 break-words text-sm text-muted-foreground">{catalogueText(LABELS.message, language)}</p>
        <div className="flex flex-wrap justify-center gap-2">
          <button type="button" className={BUTTON_CLASS} onClick={onSearch}>{catalogueText(LABELS.search, language)}</button>
          {example && <button type="button" className={BUTTON_CLASS} onClick={() => starts!.loadExample(example.id)}>{catalogueText(LABELS.example, language)}</button>}
        </div>
      </div>
    </div>
  );
}
