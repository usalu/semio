/** 🎛️ TiledMapHost action bar: the visible buttons that finish, step back, cancel, delete and split without a keyboard or a double click. */
import type { ReactNode } from "../../⚛️react-port/🟦️.ts";
import { SharedBorderRow, useLabel } from "@semio-tech/ui-react";
import { MAP_CHIP_CONTRAST_CLASS } from "../🫵️map-input/🟦️.ts";

export type MapActionId = "finishDraft" | "undoVertex" | "cancelDraft" | "deleteVertex" | "splitRoute";
/** 🕹️ `run` learns whether the keyboard activated the button, so focus can return to the map. */
export type MapAction = { readonly id: MapActionId; readonly disabled?: boolean; readonly run: (keyboard: boolean) => void };

/** 🧭️ Each map corner stays inside the window chrome and its own half of the viewport. */
export function MapOverlayColumn({ side, children }: { side: "start" | "end"; children: ReactNode }) {
  const edge = side === "start" ? "left-0 items-start" : "right-0 items-end";
  return (
    <div data-map-column={side} className={`pointer-events-none absolute top-[max(var(--window-chrome-top-start,0px),var(--window-chrome-top-end,0px))] bottom-[max(var(--window-chrome-bottom-start,0px),var(--window-chrome-bottom-end,0px))] z-20 flex min-h-0 w-1/2 flex-col ${edge}`}>
      {children}
    </div>
  );
}

function ActionButton({ action }: { action: MapAction }) {
  const label = useLabel(`ui.map.${action.id}`);
  return (
    <button type="button" data-shared-border-cell="" data-map-action={action.id} disabled={action.disabled} onClick={(event) => action.run(event.detail === 0)} className="min-h-6 min-w-6 max-w-full px-single py-1 [overflow-wrap:anywhere] hover:bg-muted disabled:opacity-50 forced-colors:disabled:text-[GrayText] forced-colors:disabled:opacity-100 [@media(pointer:coarse)]:min-h-[44px] [@media(pointer:coarse)]:min-w-[44px]">
      {label}
    </button>
  );
}

/** 🎛️ Nothing while there is nothing to act on. */
export function MapActionBar({ actions, coarse }: { actions: readonly MapAction[]; coarse: boolean }) {
  const label = useLabel("ui.map.draftActions");
  if (actions.length === 0) return null;
  return (
    <SharedBorderRow overlay="menu" wrap data-map-actions="" data-map-coarse={coarse ? "" : undefined} role="group" aria-label={label} className={`pointer-events-auto min-h-0 max-h-full max-w-full overflow-y-auto overscroll-contain text-xs ${MAP_CHIP_CONTRAST_CLASS} ${coarse ? "[&_button]:min-h-[44px] [&_button]:min-w-[44px]" : ""}`}>
      {actions.map((action) => <ActionButton key={action.id} action={action} />)}
    </SharedBorderRow>
  );
}
