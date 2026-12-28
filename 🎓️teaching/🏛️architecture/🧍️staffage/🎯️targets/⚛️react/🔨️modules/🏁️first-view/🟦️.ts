/** 🏁️ The first view of an opened page comes before the work nobody sees: while a page holds the gate, the asset check and the style renditions wait. A hold ends when the view is shown, when its page goes away, or at the latest after {@link FIRST_VIEW_LIMIT_MS}.
 * @see ../📚️catalog/🟦️.ts — the findings stream that waits
 * @see ../🎛️viewer/🟦️.tsx — the renditions that wait */
import { useSyncExternalStore } from "react";

/** ⏳️ The longest a hold keeps the waiting work back. */
export const FIRST_VIEW_LIMIT_MS = 30_000;

let holds = 0;
const listeners = new Set<() => void>();

const announce = (): void => {
  for (const listener of [...listeners]) listener();
};

const subscribe = (listener: () => void): (() => void) => {
  listeners.add(listener);
  return () => void listeners.delete(listener);
};

/** ✋️ Holds the gate until the returned release is called. */
export function holdFirstView(): () => void {
  let held = true;
  const release = (): void => {
    if (!held) return;
    held = false;
    clearTimeout(limit);
    holds -= 1;
    announce();
  };
  const limit = setTimeout(release, FIRST_VIEW_LIMIT_MS);
  holds += 1;
  announce();
  return release;
}

/** 🚦️ Resolves once nothing holds the gate; rejects with the signal's reason when the waiting reader leaves. */
export function firstViewSettled(signal?: AbortSignal): Promise<void> {
  if (holds === 0) return Promise.resolve();
  return new Promise((resolve, reject) => {
    const leave = (): void => {
      off();
      reject(signal!.reason);
    };
    const off = subscribe(() => {
      if (holds > 0) return;
      off();
      signal?.removeEventListener("abort", leave);
      resolve();
    });
    if (signal?.aborted) return leave();
    signal?.addEventListener("abort", leave, { once: true });
  });
}

/** 🪝️ Whether nothing holds the gate. */
export const useFirstViewSettled = (): boolean => useSyncExternalStore(subscribe, () => holds === 0, () => true);
