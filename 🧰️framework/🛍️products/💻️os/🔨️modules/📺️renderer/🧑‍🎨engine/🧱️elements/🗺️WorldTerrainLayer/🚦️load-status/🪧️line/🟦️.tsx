/** 🪧️ The DOM line of the terrain layer: progress as `status`, failures as `alert`, with retry and cancel. Mount it outside the 3D canvas, beside the layer's host. */
import { useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { terrainLoadActionLabel, terrainLoadNotice, type TerrainStatusStore } from "../🟦️.ts";

const BUTTON = "pointer-events-auto underline focus-visible:outline focus-visible:outline-2 pointer-coarse:min-h-11 pointer-coarse:min-w-11";

export function WorldTerrainStatusLine({ store, locale }: { readonly store: TerrainStatusStore; readonly locale: string }) {
  const status = useSyncExternalStore(store.subscribe, store.get, store.get);
  const notice = status && terrainLoadNotice(status, locale);
  const shown = Boolean(notice && (notice.progress || notice.alert));
  return (
    <div data-slot="terrain-load-status" className={shown ? "pointer-events-none absolute inset-x-2 bottom-10 z-40 flex flex-wrap items-center gap-2 bg-background/90 px-2 py-1 text-sm text-foreground" : "sr-only"} onPointerDown={(event) => event.stopPropagation()}>
      <span role="status" aria-live="polite">{notice?.progress}</span>
      <span role="alert">{notice?.alert}</span>
      {notice?.retry ? <button type="button" className={BUTTON} onClick={store.retry}>{terrainLoadActionLabel("retry", locale)}</button> : null}
      {notice?.cancel ? <button type="button" className={BUTTON} onClick={store.cancel}>{terrainLoadActionLabel("cancel", locale)}</button> : null}
    </div>
  );
}
