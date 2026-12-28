/** 🫥️ What an empty flow canvas offers someone who may edit it: searching for a first node, or opening the app's example.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | NodeGraph}.
 */

import { SharedBorderRow } from "@semio-tech/ui-react";
import { useContext, useId, type SyntheticEvent } from "../../⚛️react-port/🟦️.ts";
import { SurfaceStartsContextV1 } from "../../🈳️empty-state/🟦️.tsx";
import { catalogueText } from "../🧩️extension-texts/🟦️.ts";
import LABELS from "./🗣️labels/🔣️.json";

const BUTTON_CLASS = "pointer-events-auto flex min-h-11 min-w-11 flex-auto items-center justify-center bg-background [overflow-wrap:anywhere] px-3 py-1 text-sm text-foreground";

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
        <SharedBorderRow wrap className="max-w-full">
          <button data-shared-border-cell="" type="button" className={BUTTON_CLASS} onClick={onSearch}>{catalogueText(LABELS.search, language)}</button>
          {example && <button data-shared-border-cell="" type="button" className={BUTTON_CLASS} onClick={() => starts!.loadExample(example.id)}>{catalogueText(LABELS.example, language)}</button>}
        </SharedBorderRow>
      </div>
    </div>
  );
}
