import { shellReducer } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🕹️shell-store/🟦️.ts";
import type { ShellState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🗃️state-shapes/🟦️.ts";
import type { ShellAction } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎛️shell-actions/🟦️.ts";

/** 🕹️ Publishes the canonical shell reducer state synchronously to readers and React subscribers. */
export function createBimShellSyncStoreV1(initial: ShellState) {
  let state = initial;
  const listeners = new Set<() => void>();
  const getSnapshot = () => state;
  const subscribe = (listener: () => void) => { listeners.add(listener); return () => { listeners.delete(listener); }; };
  const dispatch = (action: ShellAction) => {
    const next = shellReducer(state, action);
    if (next === state) return;
    state = next;
    for (const listener of [...listeners]) listener();
  };
  return { getSnapshot, subscribe, dispatch, ref: { get current() { return state; } } };
}
