/** ♿️ A surface is one tab stop that carries its window's name and a visible focus line, and only a drawing surface is an application. */
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { SurfaceView } from "../../🖼️surface-views/🟦️.tsx";
import { Canvas2dHost } from "../../../📐️Canvas2dHost/🟦️.tsx";

import activation from "./activation.json";

const focusScenarios = JSON.parse(readFileSync(resolve(__dirname, "focus-handoff.json"), "utf8")) as { name: string; from: string; to: string; focus: string }[];

const host = vi.hoisted(() => ({ render: (() => null) as () => unknown, activated: [] as string[] }));

vi.mock("../../🔌️surface-bridge/🟦️.tsx", () => ({ renderComponentSceneHost: () => host.render(), surfaceKindSceneLanes: () => undefined, surfaceKindSceneFromLanes: () => ({}) }));
vi.mock("../../⚡️action-dispatch/🟦️.tsx", () => ({ dispatchTrigger: (_context: unknown, _record: unknown, trigger: string) => host.activated.push(trigger) }));
vi.mock("../../../📐️Canvas2dHost/🔶️scene/🟦️.tsx", () => ({ useSceneState: () => ({ gestureOwner: {}, windowInstanceId: "plan", containerRef: { current: null }, cameraRef: { current: { x: 0, y: 0, zoom: 1 }, subscribe: () => () => {} }, readLayers: () => [], sessionRef: { current: null }, textPressRef: { current: () => {} }, scene: { layersJson: "[]" }, viewportSize: { width: 1, height: 1 } }) }));
vi.mock("../../../📐️Canvas2dHost/🔸️publish-catalogue-drag/🟦️.tsx", () => ({ usePublishCatalogueDragState: () => ({}) }));
vi.mock("../../../📐️Canvas2dHost/🟠️context-menu/🟦️.tsx", () => ({ useContextMenu: () => ({}) }));
vi.mock("../../../📐️Canvas2dHost/🧭️gumball/🟦️.tsx", () => ({ Canvas2dGumballOverlay: () => null }));
vi.mock("../../../👕️canvas-presence/🟦️.tsx", () => ({ CanvasPresenceOverlayV1: () => null }));
vi.mock("@semio-tech/framework/canvas/react-renderer", () => ({ WasmCanvas: () => null }));

beforeEach(() => { host.activated = []; });
afterEach(cleanup);

const surface = (kind: string, name: string) => ({ id: 7, key: "surface", component: { type: "surface", kind, docSchema: `${kind}@1`, doc: { bytes: [] } }, accessibility: { label: name }, bindings: [{ trigger: "activate" }] });
const view = (kind: string, name = "Floor plan") => <SurfaceView record={surface(kind, name) as never} context={{ store: { getState: () => ({ surface: 1 }) }, onAction: () => {} } as never} />;
const tabStops = (root: ParentNode) => [...root.querySelectorAll<HTMLElement>('[tabindex="0"], button, input')];
const shellOf = (root: ParentNode) => root.querySelector<HTMLElement>("[data-ui-surface-shell]")!;
const drawing = () => <div data-drawing-surface="" tabIndex={0} role="group"><button type="button">Fit</button></div>;

describe("one focusable element per surface", () => {
  it("leaves the tab stop to a host that brings its own and stays the named application around it", async () => {
    host.render = drawing;
    const { container } = render(view("world-3d", "Model view"));
    await act(async () => {});
    const shell = shellOf(container);
    expect(shell.hasAttribute("tabindex")).toBe(false);
    expect(tabStops(container).map((element) => element.tagName)).toEqual(["DIV", "BUTTON"]);
    expect([shell.getAttribute("role"), shell.getAttribute("aria-label")]).toEqual(["application", "Model view"]);
  });

  it("is the tab stop itself, with a focus line, while the host has nothing to focus", async () => {
    host.render = () => <canvas />;
    const { container } = render(view("canvas-2d"));
    await act(async () => {});
    const shell = shellOf(container);
    expect(shell.tabIndex).toBe(0);
    expect(shell.hasAttribute("data-surface-focus")).toBe(true);
    fireEvent.keyDown(shell, { key: "Enter" });
    expect(host.activated).toEqual(["activate"]);
  });

  it("hands its focus to a host that arrives later", async () => {
    host.render = () => null;
    const { container, rerender } = render(view("canvas-2d"));
    act(() => shellOf(container).focus());
    host.render = drawing;
    rerender(view("canvas-2d"));
    await act(async () => {});
    expect(document.activeElement).toBe(container.querySelector("[data-drawing-surface]"));
    expect(shellOf(container).hasAttribute("tabindex")).toBe(false);
  });

  it("activates from the focused drawing surface, never from a control inside it", async () => {
    host.render = drawing;
    const { container } = render(view("canvas-2d"));
    await act(async () => {});
    fireEvent.keyDown(container.querySelector("button")!, { key: "Enter" });
    expect(host.activated).toEqual([]);
    fireEvent.keyDown(container.querySelector("[data-drawing-surface]")!, { key: " " });
    expect(host.activated).toEqual(["activate"]);
  });

  it.each(activation)("respects the activation contract for %j", async ({ activates, ...key }) => {
    host.render = drawing;
    const { container } = render(view("world-3d"));
    await act(async () => {});
    const target = container.querySelector("[data-drawing-surface]")!;
    expect(fireEvent.keyDown(target, key)).toBe(!activates);
    expect(host.activated).toEqual(activates ? ["activate"] : []);
  });

  it("keeps a nested editor's activation inside its own shell", () => {
    host.render = () => <div data-ui-surface-shell=""><canvas tabIndex={0} /></div>;
    const { container } = render(view("board-2d"));
    fireEvent.keyDown(container.querySelector("canvas")!, { key: "Enter" });
    expect(host.activated).toEqual([]);
    expect(shellOf(container).tabIndex).toBe(0);
  });

  it("hands focus to the visible drawing target ahead of tools and hidden surfaces", async () => {
    host.render = () => null;
    const { container, rerender } = render(view("canvas-2d"));
    act(() => shellOf(container).focus());
    host.render = () => <><button type="button">Zoom</button><div hidden><canvas tabIndex={0} /></div>{drawing()}</>;
    rerender(view("canvas-2d"));
    await act(async () => {});
    expect(document.activeElement).toBe(container.querySelector("[data-drawing-surface]"));
  });

  it("keeps the shell reachable while a drawing target is hidden or excluded from Tab", async () => {
    host.render = () => <div hidden><canvas tabIndex={0} /></div>;
    const { container } = render(view("world-3d"));
    const shell = shellOf(container);
    expect(shell.tabIndex).toBe(0);
    act(() => shell.focus());
    const canvas = container.querySelector("canvas")!;
    await act(async () => { canvas.tabIndex = -1; canvas.parentElement!.hidden = false; });
    expect(document.activeElement).toBe(shell);
    await act(async () => { canvas.tabIndex = 0; });
    expect(document.activeElement).toBe(canvas);
  });

  it("draws the focus line for both possible tab stops", () => {
    const css = readFileSync(resolve(__dirname, "../../../../../../../../../🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css"), "utf8");
    expect(css).toContain(":is([data-drawing-surface], [data-surface-focus]):focus-visible::after");
  });
});

describe("a surface announces its window", () => {
  for (const name of ["Floor plan", "Grundriss", "Section", "Sheet"]) {
    it(`names the focused 2D surface "${name}"`, async () => {
      host.render = () => <Canvas2dHost node={{ surfaceId: "plan", controllerId: "editor" } as never} onAction={() => {}} />;
      const { container } = render(view("canvas-2d", name));
      await act(async () => {});
      expect(container.querySelector("[data-drawing-surface]")!.getAttribute("aria-label")).toBe(name);
    });
  }
});

describe("only drawing surfaces are applications", () => {
  for (const kind of ["table", "block-list", "event-feed", "diff-view", "text-editor", "virtual-file-system"]) {
    it(`leaves a ${kind} surface in browse mode`, async () => {
      host.render = () => <table><tbody><tr><td>cell</td></tr></tbody></table>;
      const { container } = render(view(kind, "Schedule"));
      await act(async () => {});
      expect(shellOf(container).getAttribute("role")).toBe("group");
      expect(container.querySelector('[role="application"]')).toBeNull();
    });
  }
});


describe("renderer kind focus handoff", () => {
  for (const scenario of focusScenarios) {
    it(scenario.name, async () => {
      host.render = () => <div data-drawing-surface="" tabIndex={0} key={scenario.from} />;
      const outside = document.createElement("button");
      document.body.append(outside);
      const { container, rerender } = render(view(scenario.from));
      await act(async () => {});
      const previous = container.querySelector<HTMLElement>("[data-drawing-surface]")!;
      act(() => previous.focus());
      if (scenario.focus === "outside") act(() => outside.focus());
      host.render = () => <div data-drawing-surface="" tabIndex={0} key={scenario.to} />;
      rerender(view(scenario.to));
      await act(async () => {});
      expect(document.activeElement === (scenario.focus === "outside" ? outside : container.querySelector("[data-drawing-surface]"))).toBe(true);
      outside.remove();
    });
  }

  it("keeps focus on the shell until a delayed successor arrives", async () => {
    host.render = drawing;
    const { container, rerender } = render(view("world-3d"));
    await act(async () => {});
    act(() => container.querySelector<HTMLElement>("[data-drawing-surface]")!.focus());
    host.render = () => null;
    rerender(view("canvas-2d"));
    expect(document.activeElement === shellOf(container)).toBe(true);
    host.render = drawing;
    rerender(view("canvas-2d"));
    await act(async () => {});
    expect(document.activeElement === container.querySelector("[data-drawing-surface]")).toBe(true);
  });

  it("does not return focus after a deliberate blur", async () => {
    host.render = drawing;
    const { container, rerender } = render(view("world-3d"));
    await act(async () => {});
    const previous = container.querySelector<HTMLElement>("[data-drawing-surface]")!;
    act(() => previous.focus());
    previous.blur();
    await act(async () => {});
    host.render = () => <div data-drawing-surface="" tabIndex={0} />;
    rerender(view("canvas-2d"));
    expect(document.activeElement === document.body).toBe(true);
  });
});
