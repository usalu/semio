/** 🎛️ TiledMapHost action bar: the visible buttons that finish, step back, cancel, delete and split without a keyboard or a double click. */
import { Surface, useLabel } from "@semio-tech/ui-react";
import { MAP_CHIP_CONTRAST_CLASS } from "../🫵️map-input/🟦️.ts";

export type MapActionId = "finishDraft" | "undoVertex" | "cancelDraft" | "deleteVertex" | "splitRoute";
/** 🕹️ `run` learns whether the keyboard activated the button, so focus can return to the map. */
export type MapAction = { readonly id: MapActionId; readonly disabled?: boolean; readonly run: (keyboard: boolean) => void };

function ActionButton({ action }: { action: MapAction }) {
  const label = useLabel(`ui.map.${action.id}`);
  return (
    <button type="button" data-map-action={action.id} disabled={action.disabled} onClick={(event) => action.run(event.detail === 0)} className="min-h-6 min-w-6 rounded-sm border border-current px-2 py-0.5 focus-visible:outline-2 focus-visible:outline-ring disabled:opacity-50 forced-colors:disabled:text-[GrayText] forced-colors:disabled:opacity-100 [@media(pointer:coarse)]:min-h-[44px] [@media(pointer:coarse)]:min-w-[44px]">
      {label}
    </button>
  );
}

/** 🎛️ Nothing while there is nothing to act on. */
export function MapActionBar({ actions, coarse }: { actions: readonly MapAction[]; coarse: boolean }) {
  const label = useLabel("ui.map.draftActions");
  if (actions.length === 0) return null;
  return (
    <Surface overlay level="menu" fill="glass" data-glass-chip="" data-map-actions="" data-map-coarse={coarse ? "" : undefined} role="group" aria-label={label} className={`absolute bottom-[calc(var(--window-chrome-bottom-start,0px)+2rem)] left-1/2 z-20 flex max-w-[calc(100%-0.5rem)] -translate-x-1/2 flex-wrap justify-center gap-1 p-1 text-xs whitespace-nowrap ${MAP_CHIP_CONTRAST_CLASS} ${coarse ? "[&_button]:min-h-[44px] [&_button]:min-w-[44px]" : ""}`}>
      {actions.map((action) => <ActionButton key={action.id} action={action} />)}
    </Surface>
  );
}
