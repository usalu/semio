import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { createElement } from "react";
import { afterEach, expect, it, vi } from "vitest";
import fixture from "./pixel-ratio.json" with { type: "json" };
import { WasmCanvas } from "../🟦️.tsx";

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

it("resizes the mounted canvas when only display scale changes", async () => {
  const { width, height, cssWidth, cssHeight, displays } = fixture;
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue(
    { x: 0, y: 0, left: 0, top: 0, right: cssWidth, bottom: cssHeight, width: cssWidth, height: cssHeight, toJSON() {} } as DOMRect,
  );

  const queries = new Map<string, EventTarget>();
  vi.stubGlobal("matchMedia", (media: string) => {
    const query = new EventTarget();
    queries.set(media, query);
    return query;
  });

  const session = { setSize: vi.fn(), attachCanvas: vi.fn(async () => {}), renderFrame() {}, detachGpu: vi.fn() };
  const display = (dpr: number) => `(resolution: ${dpr}dppx)`;
  vi.stubGlobal("devicePixelRatio", displays[0]!.dpr);
  const onResize = vi.fn();
  const mounted = render(createElement(WasmCanvas, { sessionFactory: () => session, onResize }));
  const canvas = mounted.container.querySelector("canvas")!;
  await vi.waitFor(() => expect(session.setSize).toHaveBeenLastCalledWith(width, height, displays[0]!.dpr));
  expect([canvas.width, canvas.height]).toEqual(displays[0]!.pixels);
  expect(onResize).toHaveBeenLastCalledWith({ width: cssWidth, height: cssHeight, dpr: displays[0]!.dpr });
  expect([canvas.style.width, canvas.style.height]).toEqual([`${width}px`, `${height}px`]);

  for (const [index, next] of displays.slice(1).entries()) {
    const oldQuery = queries.get(display(displays[index]!.dpr));
    expect(oldQuery).toBeDefined();
    vi.stubGlobal("devicePixelRatio", next.dpr);
    act(() => { oldQuery!.dispatchEvent(new Event("change")); });
    expect(session.setSize).toHaveBeenLastCalledWith(width, height, next.dpr);
    expect([canvas.width, canvas.height]).toEqual(next.pixels);
    expect(onResize).toHaveBeenLastCalledWith({ width: cssWidth, height: cssHeight, dpr: next.dpr });
    expect([canvas.style.width, canvas.style.height]).toEqual([`${width}px`, `${height}px`]);
    const calls = session.setSize.mock.calls.length;
    oldQuery!.dispatchEvent(new Event("change"));
    expect(session.setSize).toHaveBeenCalledTimes(calls);
  }

  expect(session.attachCanvas).toHaveBeenCalledTimes(1);
  const callbacks = session.setSize.mock.calls.length;
  const last = queries.get(display(displays.at(-1)!.dpr));
  expect(last).toBeDefined();
  mounted.unmount();
  vi.stubGlobal("devicePixelRatio", 3);
  last!.dispatchEvent(new Event("change"));
  expect(session.setSize).toHaveBeenCalledTimes(callbacks);
  expect(session.detachGpu).toHaveBeenCalledTimes(1);
  expect(onResize).toHaveBeenCalledTimes(callbacks);
});
