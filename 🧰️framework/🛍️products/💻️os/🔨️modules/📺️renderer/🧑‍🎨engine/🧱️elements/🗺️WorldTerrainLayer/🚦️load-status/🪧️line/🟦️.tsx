/** 🪧️ The DOM line of the terrain layer: progress as `status`, failures as `alert`, with retry and cancel. Mount it outside the 3D canvas, beside the layer's host. */
import { SharedBorderRow } from "@semio-tech/ui-react";
import { useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { terrainLoadActionLabel, terrainLoadNotice, type TerrainStatusStore } from "../🟦️.ts";

const BUTTON = "pointer-events-auto min-h-6 px-single py-1 underline focus-visible:outline focus-visible:outline-2 pointer-coarse:min-h-11 pointer-coarse:min-w-11";

export function WorldTerrainStatusLine({ store, locale }: { readonly store: TerrainStatusStore; readonly locale: string }) {
  const status = useSyncExternalStore(store.subscribe, store.get, store.get);
  const notice = status && terrainLoadNotice(status, locale);
  const shown = Boolean(notice && (notice.progress || notice.alert));
  return (
    <SharedBorderRow framed={false} wrap data-slot="terrain-load-status" className={shown ? "w-full shrink-0 text-sm" : "sr-only"} onPointerDown={(event) => event.stopPropagation()}>
      <div data-shared-border-cell="" className="min-w-0 px-single py-1">
        <span role="status" aria-live="polite" className="block">{notice?.progress}</span>
        <span role="alert" className="block">{notice?.alert}</span>
      </div>
      {notice?.retry ? <button data-shared-border-cell="" type="button" className={BUTTON} onClick={store.retry}>{terrainLoadActionLabel("retry", locale)}</button> : null}
      {notice?.cancel ? <button data-shared-border-cell="" type="button" className={BUTTON} onClick={store.cancel}>{terrainLoadActionLabel("cancel", locale)}</button> : null}
    </SharedBorderRow>
  );
}
