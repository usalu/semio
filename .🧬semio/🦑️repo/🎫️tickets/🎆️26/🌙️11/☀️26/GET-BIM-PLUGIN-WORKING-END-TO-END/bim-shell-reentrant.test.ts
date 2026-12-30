import { expect, test } from "bun:test";
import { createShellStoreV1, initialShellState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🕹️shell-store/🟦️.ts";

const make = () => createShellStoreV1(initialShellState({ plugins: [], locale: "en", storage: { get: () => null, set: () => {}, remove: () => {} } as never }));
const session = { pluginId: "bim", instanceId: 1, app: { id: "model" }, viewState: {} } as never;

test("nested reducer dispatch preserves mode, layout and focus in FIFO order", () => {
  const store = make();
  store.dispatch({ type: "SET_SESSION", value: session });
  let calls = 0;
  store.dispatch({ type: "SET_SESSION", value: current => {
    calls++;
    store.dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: "plan" });
    store.dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: "sheet" });
    return { ...current!, viewState: { activeModeId: "ceiling" } };
  } });
  expect(calls).toBe(1);
  expect(store.getSnapshot().pluginRuntime.session?.viewState.activeModeId).toBe("ceiling");
  expect(store.getSnapshot().layout.activeWindowId).toBe("sheet");
  expect(store.getSnapshot().layout.recentWindowIds.slice(0, 2)).toEqual(["sheet", "plan"]);
});

test("subscriber dispatch stays synchronous", () => {
  const store = make();
  let fired = false;
  store.subscribe(() => { if (!fired) { fired = true; store.dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: "sheet" }); expect(store.getSnapshot().layout.activeWindowId).toBe("sheet"); } });
  store.dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: "plan" });
  expect(store.getSnapshot().layout.activeWindowId).toBe("sheet");
});
