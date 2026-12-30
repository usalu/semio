// @vitest-environment jsdom
import * as React from "react";
import { act, cleanup, render, renderHook } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { FrameworkOsShell } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🟦️.tsx";
import { createShellStoreV1, initialShellState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🕹️shell-store/🟦️.ts";
import { useExclusivePanelDispatchV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪟️panel-exclusivity/🟦️.ts";
import { registerShellActivityRoot } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🐚️ShellScope/🟦️.tsx";

afterEach(() => { cleanup(); delete (globalThis as any).__bimTestShellStore; delete (globalThis as any).__bimTestRenderState; });

it("keeps the mounted full shell render snapshot coherent with its synchronous store", () => {
  if (!window.matchMedia) window.matchMedia = (() => ({ matches: false, media: "", onchange: null, addListener() {}, removeListener() {}, addEventListener() {}, removeEventListener() {}, dispatchEvent: () => false })) as never;
  const backboneWorkerFactory = () => Object.assign(new EventTarget(), { onmessage: null, postMessage: vi.fn(), terminate: vi.fn() }) as unknown as Worker;
  const catalog = { plugins: [], extensions: [], hosts: [], playgrounds: [], moduleUrl: () => { throw Error("unused"); }, extensionModuleUrl: () => { throw Error("unused"); } };
  const view = render(<React.StrictMode><FrameworkOsShell catalog={catalog as never} plugins={[]} appId="test" backboneWorkerFactory={backboneWorkerFactory} /></React.StrictMode>);
  expect(view.container.querySelector("[data-semio-portal-layer]")).toBeTruthy();
  const store = (globalThis as any).__bimTestShellStore;
  expect(store).toBeDefined();
  const rendered = (globalThis as any).__bimTestRenderState;
  act(() => {
    store.dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: "plan-a" });
    store.dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: "sheet" });
    expect(store.ref.current.layout.recentWindowIds).toEqual(["sheet", "plan-a"]);
    expect((globalThis as any).__bimTestRenderState).toBe(rendered);
  });
  expect((globalThis as any).__bimTestRenderState).toBe(store.getSnapshot());
});

it("preserves panel exclusivity for same-turn opens through the synchronous owner", () => {
  const store = createShellStoreV1(initialShellState({ plugins: [], locale: "en", storage: { get: () => null, set: () => {}, remove: () => {} } as never }));
  const root = document.createElement("div"), history = document.createElement("div");
  root.dataset.shell = "true"; history.dataset.slot = "panel"; history.dataset.anchor = "bottom-right"; history.dataset.panelVisible = "true"; root.appendChild(history); document.body.appendChild(root);
  root.getBoundingClientRect = () => ({ left: 0, right: 1024, width: 1024, top: 0, bottom: 800, height: 800, x: 0, y: 0, toJSON() {} });
  history.getBoundingClientRect = () => ({ left: 703, right: 1024, width: 321, top: 0, bottom: 0, height: 0, x: 703, y: 0, toJSON() {} });
  const release = registerShellActivityRoot(root);
  try {
    const { result } = renderHook(() => {
      const state = React.useSyncExternalStore(store.subscribe, store.getSnapshot, store.getSnapshot);
      return useExclusivePanelDispatchV1(store.dispatch, state.layout.panels, () => root, () => false, () => store.getSnapshot().layout.panels);
    });
    act(() => {
      store.dispatch({ type: "SET_PANEL_SIZE", anchor: "bottom-middle", value: 512 });
      result.current({ type: "SET_PANEL_VISIBLE", anchor: "bottom-right", value: true });
      result.current({ type: "SET_PANEL_VISIBLE", anchor: "bottom-middle", value: true });
      expect(store.ref.current.layout.panels["bottom-right"].visible).toBe(false);
      expect(store.ref.current.layout.panels["bottom-middle"].visible).toBe(true);
    });
  } finally { release(); root.remove(); }
});

it("retains FIFO reducer state during a nested subscriber dispatch", () => {
  const store = createShellStoreV1(initialShellState({ plugins: [], locale: "en", storage: { get: () => null, set: () => {}, remove: () => {} } as never }));
  let nested = false, calls = 0;
  store.subscribe(() => { if (!nested) { nested = true; store.dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: prior => { calls++; return prior + "-next"; } }); } });
  store.dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: "plan" });
  expect(calls).toBe(1);
  expect(store.ref.current.layout.activeWindowId).toBe("plan-next");
  expect(store.ref.current.layout.recentWindowIds).toEqual(["plan-next", "plan"]);
});
