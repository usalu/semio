/** 🖥️ The one column of DOM controls over a terrain view, at the right so the dock at the lower left covers nothing: panels share one scroll, what is read and pressed all the time stays below it. */
import type { ReactNode } from "../../⚛️react-port/🟦️.ts";

const keep = (event: { stopPropagation(): void }): void => event.stopPropagation();
const HELD = { onPointerDown: keep, onPointerMove: keep, onPointerUp: keep, onDoubleClick: keep, onWheel: keep, onContextMenu: keep };

export function WorldTerrainHud({ anchor, children }: { readonly anchor: ReactNode; readonly children: ReactNode }) {
  return (
    <div
      data-slot="terrain-hud"
      className="pointer-events-none absolute right-single z-40 flex min-h-0 w-72 max-w-[calc(100%_-_2*var(--spacing-single))] flex-col items-end justify-end gap-single"
      style={{
        top: "calc(max(var(--window-chrome-top-start, 0px), var(--window-chrome-top-end, 0px)) + var(--spacing-single))",
        bottom: "calc(max(var(--window-frame-bottom-clearance, 0px), var(--window-chrome-bottom-start, 0px), var(--window-chrome-bottom-end, 0px)) + 2.75rem)",
      }}
      {...HELD}
    >
      <div data-slot="terrain-hud-scroll" className="flex min-h-0 max-w-full flex-col items-end gap-single overflow-y-auto overscroll-contain">{children}</div>
      {anchor}
    </div>
  );
}
