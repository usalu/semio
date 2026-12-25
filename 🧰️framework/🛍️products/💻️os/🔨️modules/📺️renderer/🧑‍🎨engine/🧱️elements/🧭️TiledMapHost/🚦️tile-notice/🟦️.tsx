/** 🚦️ TiledMapHost tile notice: visible tile loading progress, and the failure or offline notice with retry. */
import { useSyncExternalStore } from "../../⚛️react-port/🟦️.ts";
import { Button, Surface, useLabel } from "@semio-tech/ui-react";
import type { MapTileStatus } from "../🖼️map-renderer/🟦️.ts";
import { MAP_CHIP_CONTRAST_CLASS } from "../🫵️map-input/🟦️.ts";

function watchConnection(onChange: () => void): () => void {
  window.addEventListener("online", onChange);
  window.addEventListener("offline", onChange);
  return () => {
    window.removeEventListener("online", onChange);
    window.removeEventListener("offline", onChange);
  };
}

/** 🚦️ Nothing while every visible tile is in place. */
export function MapTileNotice({ status, onRetry }: { status: MapTileStatus; onRetry: () => void }) {
  const offline = useSyncExternalStore(watchConnection, () => navigator.onLine === false);
  const loading = status.done < status.total;
  const loadingLabel = useLabel("ui.map.tilesLoading", { done: status.done, total: status.total });
  const failedLabel = useLabel("ui.map.tilesFailed", { count: status.failed });
  const offlineLabel = useLabel("ui.map.offline");
  const retryLabel = useLabel("ui.common.retry");
  if (!loading && status.failed === 0 && !offline) return null;
  return (
    <Surface overlay level="menu" fill="glass" data-glass-chip="" className={`absolute top-[calc(var(--window-chrome-top-start,0px)+0.25rem)] @max-md:top-[calc(var(--window-chrome-top-end,0px)+3.25rem)] left-1/2 z-10 flex max-w-[calc(100%-0.5rem)] -translate-x-1/2 items-center gap-2 px-2 py-1 text-xs ${MAP_CHIP_CONTRAST_CLASS}`}>
      {offline ? <span role="status">{offlineLabel}</span> : null}
      {loading ? <span role="progressbar" aria-label={loadingLabel} aria-valuemin={0} aria-valuemax={status.total} aria-valuenow={status.done}>{loadingLabel}</span> : null}
      {status.failed > 0 ? <span role="status">{failedLabel}</span> : null}
      {status.failed > 0 ? <Button icon="rotate-ccw" text={retryLabel} onClick={onRetry} /> : null}
    </Surface>
  );
}
