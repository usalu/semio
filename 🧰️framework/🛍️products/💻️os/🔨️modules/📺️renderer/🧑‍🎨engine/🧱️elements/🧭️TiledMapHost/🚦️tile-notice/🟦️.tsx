/** 🚦️ TiledMapHost tile notice: visible tile loading progress, and the failure or offline notice with retry. */
import { useSyncExternalStore } from "../../⚛️react-port/🟦️.ts";
import { Button, SharedBorderRow, useLabel } from "@semio-tech/ui-react";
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
    <SharedBorderRow overlay="menu" wrap data-map-tile-notice="" className={`pointer-events-auto min-h-0 max-w-full overflow-y-auto overscroll-contain text-xs ${MAP_CHIP_CONTRAST_CLASS}`}>
      {offline ? <span data-shared-border-cell="" className="flex max-w-full items-center px-single py-1 [overflow-wrap:anywhere]" role="status">{offlineLabel}</span> : null}
      {loading ? <span data-shared-border-cell="" className="flex max-w-full items-center px-single py-1 [overflow-wrap:anywhere]" role="progressbar" aria-label={loadingLabel} aria-valuemin={0} aria-valuemax={status.total} aria-valuenow={status.done}>{loadingLabel}</span> : null}
      {status.failed > 0 ? <span data-shared-border-cell="" className="flex max-w-full items-center px-single py-1 [overflow-wrap:anywhere]" role="status">{failedLabel}</span> : null}
      {status.failed > 0 ? <Button icon="rotate-ccw" text={retryLabel} onClick={onRetry} /> : null}
    </SharedBorderRow>
  );
}
