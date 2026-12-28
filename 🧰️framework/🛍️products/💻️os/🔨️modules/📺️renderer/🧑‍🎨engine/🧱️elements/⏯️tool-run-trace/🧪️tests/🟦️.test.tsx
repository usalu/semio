import { ToolRunTrace2dLayer } from "../../📐️Canvas2dHost/⏯️tool-run-trace/🟦️.tsx";
import { afterEach, expect, it, vi } from "vitest";
import { cleanup, render, renderHook } from "@testing-library/react";
import { createMemoryStoragePort } from "@semio-tech/framework";
import { createShellScope, disposeShellI18nInstance, ShellScopeProvider } from "@semio-tech/ui-react";
import type { ReactNode } from "../../⚛️react-port/🟦️.ts";
import { canvas2dSceneLanesFixture } from "@semio-tech/ui/testing/fixtures";
import { WindowInstanceIdContext } from "../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { LocalDocumentOwnerContext, LocalDocumentOwnerRegistryV1 } from "../../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import { toolRunTraceCursorViewState, useToolRunTraceCursorEcho, useToolRunTraceStore } from "../🟦️.tsx";
import cases from "./windows.json";

afterEach(cleanup);

it("isolates same-named windows and refuses late updates from a replaced trace", () => {
  const scopes = (["en", "de"] as const).map(initialLocale => createShellScope({ storage: createMemoryStoragePort(), initialLocale }));
  const mount = (index: number) => renderHook(() => useToolRunTraceCursorEcho(cases.window), {
    wrapper: ({ children }: { children: ReactNode }) => <ShellScopeProvider scope={scopes[index]!}>{children}</ShellScopeProvider>,
  });
  const read = (index: number) => toolRunTraceCursorViewState(scopes[index]!.rootRef, [cases.window])[cases.window];
  const wire = (row: typeof cases.first) => ({ ...row, run: BigInt(row.run) });
  try {
    const first = mount(0), second = mount(1);
    const stale = first.result.current;
    stale(wire(cases.first));
    second.result.current(wire(cases.second));
    expect(read(0)).toEqual(cases.first);
    expect(read(1)).toEqual(cases.second);
    const replacement = mount(0);
    expect(read(0)).toBeUndefined();
    replacement.result.current(wire(cases.replacement));
    stale(wire(cases.first));
    first.unmount();
    expect(read(0)).toEqual(cases.replacement);
    replacement.unmount();
    stale(wire(cases.first));
    expect(read(0)).toBeUndefined();
    expect(read(1)).toEqual(cases.second);
  } finally {
    cleanup();
    for (const scope of scopes) disposeShellI18nInstance(scope.i18n);
  }
});

it("rejects a delayed echo after reusing a mounted trace for a different window", () => {
  const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" });
  const hook = renderHook((id: string) => useToolRunTraceCursorEcho(id), {
    initialProps: "old",
    wrapper: ({ children }: { children: ReactNode }) => <ShellScopeProvider scope={scope}>{children}</ShellScopeProvider>,
  });
  try {
    const delayed = hook.result.current;
    hook.rerender("new");
    hook.result.current({ ...cases.second, run: BigInt(cases.second.run) });
    delayed({ ...cases.first, run: BigInt(cases.first.run) });
    expect(toolRunTraceCursorViewState(scope.rootRef, ["old", "new"])).toEqual({ new: cases.second });
  } finally {
    hook.unmount();
    disposeShellI18nInstance(scope.i18n);
  }
});

it("retains a missing page only within the same mounted document and window", () => {
  const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" });
  const owners = new LocalDocumentOwnerRegistryV1();
  const lane = canvas2dSceneLanesFixture.roundTrip.laneTexts["framework.scene.canvas2d.toolRunTrace"];
  function Trace({ id, page }: { id: string; page?: string }) {
    const { store } = useToolRunTraceStore(page, useToolRunTraceCursorEcho(id));
    return <output>{store.cursor?.page ?? "empty"}</output>;
  }
  const scene = (id: string, sessionInstanceId: number, page?: string) => {
    const owner = owners.acquire({ pluginId: "draw", appId: "model", sessionInstanceId, runtimeKey: "test", clientInstanceId: "local" });
    return <ShellScopeProvider scope={scope}><LocalDocumentOwnerContext.Provider value={owner}>
      <WindowInstanceIdContext.Provider value={id}><Trace id={id} page={page} /></WindowInstanceIdContext.Provider>
    </LocalDocumentOwnerContext.Provider></ShellScopeProvider>;
  };
  const view = render(scene("first", 1, lane));
  try {
    view.rerender(scene("first", 1));
    expect(view.container.textContent).not.toBe("empty");
    view.rerender(scene("next", 1));
    expect(view.container.textContent).toBe("empty");
    view.rerender(scene("next", 1, lane));
    expect(view.container.textContent).not.toBe("empty");
    view.rerender(scene("next", 2));
    expect(view.container.textContent).toBe("empty");
    expect(toolRunTraceCursorViewState(scope.rootRef, ["first", "next"])).toEqual({});
    view.rerender(scene("next", 2, lane));
    expect(toolRunTraceCursorViewState(scope.rootRef, ["next"]).next).toBeDefined();
    owners.retireAll();
    expect(toolRunTraceCursorViewState(scope.rootRef, ["next"])).toEqual({});
  } finally {
    view.unmount();
    owners.retireAll();
    disposeShellI18nInstance(scope.i18n);
  }
});

it("repaints stationary traces once per resize or appearance change and disconnects on removal", async () => {
  const frames = new Map<number, FrameRequestCallback>();
  const flush = () => {
    const pending = Array.from(frames.values());
    frames.clear();
    pending.forEach(frame => frame(0));
    expect(frames.size).toBe(0);
  };
  let id = 0;
  let resize = () => {};
  const disconnect = vi.fn();
  const clearRect = vi.fn();
  vi.stubGlobal("requestAnimationFrame", (fn: FrameRequestCallback) => { frames.set(++id, fn); return id; });
  vi.stubGlobal("cancelAnimationFrame", (key: number) => frames.delete(key));
  vi.stubGlobal("ResizeObserver", class {
    constructor(fn: () => void) { resize = fn; }
    observe() {}
    disconnect = disconnect;
  });
  const canvasPrototype: { getContext(kind: "2d"): Pick<CanvasRenderingContext2D, "setTransform" | "clearRect" | "save" | "restore"> | null } = HTMLCanvasElement.prototype;
  vi.spyOn(canvasPrototype, "getContext").mockReturnValue({ setTransform() {}, clearRect, save() {}, restore() {} });
  const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" });
  const root = document.createElement("div");
  scope.rootRef.current = root;
  try {
    const view = render(<ShellScopeProvider scope={scope}><ToolRunTrace2dLayer lane={canvas2dSceneLanesFixture.roundTrip.laneTexts["framework.scene.canvas2d.toolRunTrace"]} camera={{ x: 0, y: 0, zoom: 1 }} pathForShape={() => null} reducedMotion /></ShellScopeProvider>);
    const canvas = view.container.querySelector("canvas")!;
    for (const [index, viewport] of cases.viewports.entries()) {
      Object.defineProperties(canvas, { clientWidth: { configurable: true, value: viewport.width }, clientHeight: { configurable: true, value: viewport.height } });
      vi.stubGlobal("devicePixelRatio", viewport.ratio);
      if (index === 2) window.dispatchEvent(new Event("resize"));
      else { resize(); resize(); }
      flush();
      expect([canvas.width, canvas.height]).toEqual(viewport.pixels);
      expect(clearRect).toHaveBeenCalledTimes(index + 1);
    }
    root.setAttribute("data-ui-theme", "dark");
    await Promise.resolve();
    flush();
    expect(clearRect).toHaveBeenCalledTimes(cases.viewports.length + 1);
    resize();
    view.unmount();
    expect(disconnect).toHaveBeenCalled();
    window.dispatchEvent(new Event("resize"));
    expect(frames.size).toBe(0);
  } finally {
    cleanup();
    disposeShellI18nInstance(scope.i18n);
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  }
});
