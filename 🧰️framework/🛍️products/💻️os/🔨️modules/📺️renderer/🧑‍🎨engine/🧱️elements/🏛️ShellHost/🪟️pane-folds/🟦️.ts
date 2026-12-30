import type { StoragePort } from "@semio-tech/framework";
import { useCallback, useMemo, useState } from "../../⚛️react-port/🟦️.ts";

type Pane = "measures" | "utilityBar";
const key = (app: string, window: string, pane: Pane) => `semio.os.pane-fold.v1.${JSON.stringify([app, window, pane])}`;

/** 🪟️ Device-local per-app, per-window pane folds; undefined leaves the window’s own default in charge. */
export function useKeptPaneFoldsV1(storage: StoragePort) {
  const values = useMemo(() => new Map<string, boolean>(), [storage]);
  const [revision, setRevision] = useState(0);
  const folded = useCallback((app: string, window: string, pane: Pane): boolean | undefined => {
    const id = key(app, window, pane);
    if (values.has(id)) return values.get(id);
    try { const raw = storage.get(id); return raw === "true" ? true : raw === "false" ? false : undefined; } catch { return undefined; }
  }, [storage, values]);
  const fold = useCallback((app: string, window: string, pane: Pane, value: boolean) => {
    if (folded(app, window, pane) === value) return;
    const id = key(app, window, pane);
    values.set(id, value);
    try { storage.set(id, String(value)); } catch {}
    setRevision(current => current + 1);
  }, [folded, storage, values]);
  return { folded, fold, revision };
}
