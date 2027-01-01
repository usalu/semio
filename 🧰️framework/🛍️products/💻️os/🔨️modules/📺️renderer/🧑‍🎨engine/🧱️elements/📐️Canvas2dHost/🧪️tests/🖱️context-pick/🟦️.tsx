/** 🖱️ A context menu on a 2D canvas selects what it points at first, leaves selections and running gestures alone, and takes the secondary press from apps that say so. */
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createElement, useRef } from "react";
import { afterEach, expect, it, vi } from "vitest";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";
import { WindowInstanceIdContext } from "../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { useContextMenu } from "../../🟠️context-menu/🟦️.tsx";
import "../../🔮️oracles/🖱️mounted-input/🟦️.tsx";
import { Canvas2dHost } from "../../🟦️.tsx";
import fixture from "../🧫️fixtures/🖱️context-pick.json";

afterEach(cleanup);
vi.stubGlobal("ResizeObserver", class {
  observe() {}
  disconnect() {}
});

const layers = (meta: readonly object[], selected: boolean, empty: boolean) => JSON.stringify([...meta.map((record) => ({ role: "meta", utility: "select", ...record })), ...(empty ? [] : [{ id: "a", kind: "circle", x: -5, y: -5, width: 10, height: 10, selected }])]);

it("mounts when the optional selection outline is null", () => {
  const view = render(createElement(Canvas2dHost, { node: { type: "componentScene", surfaceId: "s", controllerId: "owner", componentKind: "canvas-2d", canvas2d: { cameraX: 0, cameraY: 0, zoom: 1, layersJson: "[]", selectionOutlineJson: null } }, onAction: () => {} } as never));
  expect(view.container.querySelector("[data-drawing-surface]")).not.toBeNull();
  expect(view.container.querySelector("[data-canvas-outline]")).toBeNull();
});

for (const row of fixture.rows)
  it(row.id, async () => {
    const calls: string[] = [];
    const menuSelections: unknown[] = [];
    const send = (action: string, args?: Record<string, unknown>) => {
      calls.push(action === "interactionSelect" ? `${action}:${JSON.parse(String(args!.targets))[0].id}` : args?.context === true ? `${action}:context` : action);
    };
    const json = layers(row.meta, row.selected === true, row.empty === true);
    const session = new JsonLayersCanvasSession(() => json, { x: 0, y: 0, zoom: 1 }, () => {}, send);
    session.setSize(200, 100, 1);
    const Surface = () => {
      const containerRef = { current: null as HTMLDivElement | null };
      const { onContextMenu } = useContextMenu({ sessionRef: { current: session }, requestContextMenu: async (request) => { calls.push("menu"); menuSelections.push(request.surface?.selection); return []; }, node: { surfaceId: "s" } as never, mapContextMenu: () => [], shellContextMenuFallback: () => [], setContextMenu: () => {}, containerRef: containerRef as never, dispatch: send as never });
      return <div data-surface="" ref={(element) => void (containerRef.current = element)} onContextMenu={onContextMenu} />;
    };
    const surface = render(<Surface />).container.querySelector<HTMLDivElement>("[data-surface]")!;
    surface.getBoundingClientRect = () => new DOMRect(0, 0, 200, 100);
    if (row.button !== undefined) session.pointerDown(100, 50, row.button, false);
    surface.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, button: row.menu, clientX: 100, clientY: 50 }));
    if (row.button !== undefined) session.pointerUp(100, 50);
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect([...calls].sort()).toEqual([...row.calls].sort());
    if (row.calls.length > 1 && row.calls.at(-1) === "menu") expect(calls.at(-1)).toBe("menu");
    const pick = (row.meta as readonly { readonly pick?: { readonly domainId: string } }[]).find(entry => entry.pick)?.pick;
    const picked = row.calls.find(call => call.startsWith("interactionSelect:"))?.split(":")[1];
    if (picked && pick) expect(menuSelections.at(-1)).toEqual([{ domain: pick.domainId, ids: [picked] }]);
  });

it("asks the owning hosted window about its selection before opening the menu", async () => {
  const { windowId, domain, selected, action } = fixture.hostedEmpty;
  const request = vi.fn(async (_query: { readonly windowInstanceId?: string }) => [{ label: "View", action: "view" }]);
  const dispatch = vi.fn();
  const contextTarget = () => ({ hits: [], selection: [{ domain, ids: [selected] }], pick: { domainId: domain, granularity: "object" } });
  const sessionRef = { current: { contextTarget, consumeRightDragged: () => false, gestureTakesSecondary: () => false, contextPick: () => {}, canFitSelection: () => false } };
  const Surface = () => {
    const containerRef = useRef<HTMLDivElement>(null);
    const { onContextMenu } = useContextMenu({
      sessionRef, requestContextMenu: request, node: { surfaceId: "canvas" },
      mapContextMenu: (specs: readonly unknown[]) => specs.map(() => ({ label: "View" })), shellContextMenuFallback: () => [], setContextMenu: () => {}, containerRef, dispatch,
    } as never);
    return <div data-surface="" ref={containerRef} onContextMenu={onContextMenu} />;
  };
  const view = render(<WindowInstanceIdContext.Provider value={windowId}><Surface /></WindowInstanceIdContext.Provider>);
  fireEvent.contextMenu(view.container.querySelector("[data-surface]")!, { button: 2 });
  await new Promise(resolve => setTimeout(resolve, 0));
  expect(request.mock.calls.map(([query]) => query.windowInstanceId)).toEqual([windowId, windowId]);
  expect(dispatch).toHaveBeenCalledWith(action, { domainId: domain, targets: "[]", merge: "replace", method: "pick" });
});

for (const press of ["Shift+F10", "ContextMenu", "right click"] as const)
  it(`the mounted canvas asks for the menu on ${press}, selecting first only when pointed`, async () => {
    const calls: string[] = [];
    const view = render(createElement(Canvas2dHost, {
      node: { type: "componentScene", surfaceId: "s", controllerId: "owner", componentKind: "canvas-2d", canvas2d: { cameraX: 0, cameraY: 0, zoom: 1, layersJson: layers([{ contextPick: true }], false, false) } },
      onAction: (action: { readonly action: string }) => void calls.push(action.action),
      requestContextMenu: async () => (calls.push("menu"), []),
    } as never));
    const surface = view.container.querySelector<HTMLDivElement>("[data-drawing-surface]")!;
    if (press === "right click") fireEvent.contextMenu(surface, { button: 2 });
    else fireEvent.keyDown(surface, press === "Shift+F10" ? { key: "F10", shiftKey: true } : { key: "ContextMenu" });
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(calls.filter((call) => call !== "setCamera")).toEqual(press === "right click" ? ["canvasPointerDown", "menu"] : ["menu"]);
  });
