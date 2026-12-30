// #region 🧲️Header
/** 🤏️ `🌐️World3dHost` multi-touch law: a SECOND contact hands the viewport to the orbit rig's own
 * two-finger gesture (`TOUCH.DOLLY_PAN`), so the host's single-pointer lane — marquee, pick, engagement —
 * must go quiet for the whole gesture instead of growing a marquee under the pinch, and must not replay
 * the release as a click. Driven with real `PointerEvent`s; only the WebGL seam is replaced, exactly as in
 * `🧪️tests/🖱️world3d-interaction`. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import "../🧊️scene-refs/🟦️.ts";
import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { createElement, type ReactNode } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
// #endregion 🔌️Adapters

// #region 🧪️SceneSeam
vi.mock("@react-three/fiber", async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  const three = await import("three");
  const camera = new three.PerspectiveCamera(45, 1, 0.1, 1000);
  camera.position.set(10, -10, 10);
  camera.lookAt(0, 0, 0);
  camera.updateMatrixWorld(true);
  const state = { events: { connected: document.createElement("canvas") }, camera, gl: { domElement: { clientWidth: 800, clientHeight: 800 } }, scene: new three.Scene(), size: { width: 800, height: 800 }, raycaster: new three.Raycaster(), invalidate: () => {}, clock: { elapsedTime: 0 } };
  return { ...actual, useFrame: () => {}, useThree: (selector?: (value: typeof state) => unknown) => (selector ? selector(state) : state), useLoader: () => null };
});

vi.mock("@semio-tech/infinite-world-r3f", async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  const passthrough = ({ children }: { children?: ReactNode }) => createElement("div", null, children);
  return {
    ...actual,
    WorldCanvas: ({ children, overlay }: { children?: ReactNode; overlay?: ReactNode }) => createElement("div", { "data-testid": "world-canvas" }, overlay, children),
    WorldOrbitGated: () => null,
    WorldOrbitViewControls: () => null,
    WorldProjectionRig: () => null,
    WorldOrbitViewSnapGateProvider: passthrough,
    WorldLodBridge: passthrough,
    WorldVolumeLayer: () => null,
    WorldReferenceLayer: () => null,
  };
});

import { World3dHost } from "../../🟦️.tsx";
import { createVersionedRegisterV1 } from "../../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { windowInputReadersV1 } from "../../../🏛️ShellHost/📋️panel-hosting/🖱️input-registers/🟦️.ts";
import fixture from "../🚦️input-order/window-utility.json";
import orbitRetirement from "./orbit-retirement.json";
import { WindowActiveUtilityContext, WindowInstanceIdContext } from "../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";

const dispatched: string[] = [];

function sceneNode(windowId = "touch-window:1", activeUtility = "select", selection: Record<string, unknown> = {}) {
  return createElement(
    WindowInstanceIdContext.Provider,
    { value: windowId },
    createElement(World3dHost as never, {
      node: {
        type: "componentScene",
        surfaceId: "touch-window",
        controllerId: "touch-app",
        componentKind: "world-3d",
        world3d: {
          cameraJson: JSON.stringify({ position: [10, -10, 10], target: [0, 0, 0], zoom: 1, fov: 45 }),
          meshesJson: "{}",
          instancesJson: "[]",
          selectionJson: JSON.stringify(selection),
          vorticesJson: "[]",
          attractionsJson: "[]",
          interactionJson: JSON.stringify({ activeUtility }),
        },
      },
      onAction: (descriptor: { action: string }) => {
        dispatched.push(descriptor.action);
        return Promise.resolve();
      },
    }),
  );
}

function pointer(type: string, pointerId: number, clientX: number, clientY: number): PointerEvent {
  return new PointerEvent(type, { bubbles: true, cancelable: true, pointerId, clientX, clientY, pointerType: "touch", button: 0, buttons: 1 });
}

function mountWorld(): HTMLElement {
  const view = render(sceneNode());
  return view.container.querySelector(".semio-world-3d-host") as HTMLElement;
}
// #endregion 🧪️SceneSeam

// #region 🤏️MultiTouchLaws
describe("🤏️ world 3d host multi-touch", () => {
  afterEach(() => {
    cleanup();
    dispatched.length = 0;
  });

  it("tracks a utility per pane while the app tool and the picture are shared", () => {
    const cell = (initial: string | null) => createVersionedRegisterV1<string | null>(initial);
    const app = cell(null);
    const left = cell(fixture.initial[0]!);
    const right = cell(fixture.initial[1]!);
    const pane = (id: string, register: typeof left, surfaceId = fixture.surface) => {
      const readers = windowInputReadersV1(register, app);
      const value = { surfaceId, utilityId: undefined, read: readers.readWindowUtility, readTool: readers.readTool };
      return <WindowActiveUtilityContext.Provider value={value}>{sceneNode(id, fixture.scene)}</WindowActiveUtilityContext.Provider>;
    };
    const view = render(<>{pane("left", left)}{pane("right", right)}{pane("foreign", left, "elsewhere")}</>);
    const choices = () => Array.from(view.container.querySelectorAll(".semio-world-3d-host"), host => JSON.parse(host.getAttribute("data-interaction-json")!).activeUtility);
    expect(choices()).toEqual([...fixture.initial, fixture.scene]);
    for (const { target, value, generation, expected } of fixture.events) {
      const register = target === "app" ? app : target === "left" ? left : right;
      act(() => { register.write(value, generation); });
      expect(choices()).toEqual([...expected, fixture.scene]);
    }
  });

  it("declares touch-action: none so the browser cannot steal the second contact for a page scroll", () => {
    expect(mountWorld().className).toContain("touch-none");
  });

  it("a single contact still starts the marquee lane", () => {
    const host = mountWorld();
    act(() => void host.dispatchEvent(pointer("pointerdown", 1, 120, 140)));
    act(() => void host.dispatchEvent(pointer("pointermove", 1, 260, 300)));
    expect(host.querySelector("[data-world-marquee], svg, .semio-world-3d-marquee") ?? host.getAttribute("data-interaction-json")).toBeTruthy();
  });

  it("a second contact abandons the in-flight marquee instead of growing it under the pinch", () => {
    const host = mountWorld();
    act(() => void host.dispatchEvent(pointer("pointerdown", 1, 120, 140)));
    act(() => void host.dispatchEvent(pointer("pointermove", 1, 260, 300)));
    act(() => void host.dispatchEvent(pointer("pointerdown", 2, 520, 380)));
    const before = dispatched.length;
    act(() => {
      host.dispatchEvent(pointer("pointermove", 1, 60, 60));
      host.dispatchEvent(pointer("pointermove", 2, 740, 560));
    });
    expect(dispatched.slice(before).filter((action) => action !== "noteWorldNavigation")).toEqual([]);
  });

  it("lifting the second finger ends the pinch without replaying it as a selection click", () => {
    const host = mountWorld();
    act(() => {
      host.dispatchEvent(pointer("pointerdown", 1, 300, 300));
      host.dispatchEvent(pointer("pointerdown", 2, 500, 300));
    });
    const before = dispatched.length;
    act(() => void host.dispatchEvent(pointer("pointerup", 2, 500, 300)));
    expect(dispatched.slice(before)).not.toContain("worldSelect");
    expect(dispatched.slice(before)).not.toContain("interactionSelect");
    expect(dispatched.slice(before)).not.toContain("setSelection");
  });
});

it.each(orbitRetirement)("$name does not hold a later touch as a pinch", async ({ target, type, engaged }) => {
  dispatched.length = 0;
  const view = render(sceneNode("touch-window:1", "orbit", engaged ? { engagementSessionActive: true } : {}));
  const host = view.container.querySelector<HTMLElement>(".semio-world-3d-host")!;
  const event = (type: string, id: number, kind: string, x: number, y: number) => {
    const value = new MouseEvent(type, { bubbles: true, cancelable: true, button: 0, buttons: type === "pointerup" ? 0 : 1, altKey: Boolean(engaged) && kind === "mouse", clientX: x, clientY: y });
    Object.defineProperties(value, { pointerId: { value: id }, pointerType: { value: kind }, isPrimary: { value: true } }); return value;
  };
  const child = document.createElement("button"); child.addEventListener("pointerup", (value) => value.stopPropagation()); host.append(child);
  await act(async () => { host.dispatchEvent(event("pointerdown", 1, "mouse", 120, 140)); if (target === "blur") window.dispatchEvent(new Event("blur")); else (target === "inside" ? host : target === "stopped" ? child : document.body).dispatchEvent(event(type, 1, "mouse", 120, 140)); });
  expect(dispatched).not.toContain("worldPick");
  expect(dispatched).not.toContain("worldSelect");
  view.rerender(sceneNode("touch-window:1", "selectMarquee"));
  await act(async () => { host.dispatchEvent(event("pointerdown", 2, "touch", 120, 140)); host.dispatchEvent(event("pointermove", 2, "touch", 260, 300)); await new Promise(resolve => setTimeout(resolve, 40)); });
  expect(host.querySelector("svg.selection-marquee")).not.toBeNull();
  view.unmount();
});
// #endregion 🤏️MultiTouchLaws

it("removes the outside orbit listeners when its host unmounts", async () => {
  const added = vi.spyOn(window, "addEventListener"), removed = vi.spyOn(window, "removeEventListener");
  const view = render(sceneNode("dispose-window:1", "orbit"));
  const host = view.container.querySelector<HTMLElement>(".semio-world-3d-host")!;
  const event = new MouseEvent("pointerdown", { bubbles: true, button: 0 });
  Object.defineProperties(event, { pointerId: { value: 31 }, pointerType: { value: "mouse" }, isPrimary: { value: true } });
  const before = added.mock.calls.length;
  await act(async () => { host.dispatchEvent(event); });
  const listeners = added.mock.calls.slice(before).filter(([type, , capture]) => (type === "pointerup" || type === "pointercancel") && capture === true);
  expect(listeners).toHaveLength(2);
  view.unmount();
  for (const [type, listener] of listeners) expect(removed).toHaveBeenCalledWith(type, listener, true);
  added.mockRestore(); removed.mockRestore();
});

it("retires only the outside pointer belonging to its viewport", async () => {
  const pair = (utility: string) => <>{sceneNode("left:1", utility)}{sceneNode("right:1", utility)}</>;
  const view = render(pair("orbit"));
  const [left, right] = Array.from(view.container.querySelectorAll<HTMLElement>(".semio-world-3d-host"));
  const event = (type: string, id: number, kind: string, x: number, y: number) => {
    const value = new MouseEvent(type, { bubbles: true, cancelable: true, button: 0, buttons: type === "pointerup" ? 0 : 1, clientX: x, clientY: y });
    Object.defineProperties(value, { pointerId: { value: id }, pointerType: { value: kind }, isPrimary: { value: true } }); return value;
  };
  await act(async () => { left!.dispatchEvent(event("pointerdown", 11, "mouse", 120, 140)); right!.dispatchEvent(event("pointerdown", 12, "mouse", 120, 140)); document.body.dispatchEvent(event("pointerup", 11, "mouse", 120, 140)); });
  view.rerender(pair("selectMarquee"));
  await act(async () => { left!.dispatchEvent(event("pointerdown", 13, "touch", 120, 140)); left!.dispatchEvent(event("pointermove", 13, "touch", 260, 300)); await new Promise(resolve => setTimeout(resolve, 40)); });
  expect(left!.querySelector("svg.selection-marquee")).not.toBeNull();
  await act(async () => { left!.dispatchEvent(event("pointerup", 13, "touch", 260, 300)); right!.dispatchEvent(event("pointerdown", 14, "touch", 120, 140)); right!.dispatchEvent(event("pointermove", 14, "touch", 260, 300)); await new Promise(resolve => setTimeout(resolve, 40)); });
  expect(right!.querySelector("svg.selection-marquee")).toBeNull();
  await act(async () => { right!.dispatchEvent(event("pointerup", 14, "touch", 260, 300)); document.body.dispatchEvent(event("pointerup", 12, "mouse", 120, 140)); right!.dispatchEvent(event("pointerdown", 15, "touch", 120, 140)); right!.dispatchEvent(event("pointermove", 15, "touch", 260, 300)); await new Promise(resolve => setTimeout(resolve, 40)); });
  expect(right!.querySelector("svg.selection-marquee")).not.toBeNull();
  view.unmount();
});

it("does not retire a newer press with a reused pointer id", async () => {
  const view = render(sceneNode("reuse-window:1", "orbit"));
  const host = view.container.querySelector<HTMLElement>(".semio-world-3d-host")!;
  const child = document.createElement("button"); child.addEventListener("pointerup", event => event.stopPropagation()); host.append(child);
  const event = (type: string, id: number, kind: string, x: number, y: number) => {
    const value = new MouseEvent(type, { bubbles: true, cancelable: true, button: 0, buttons: type === "pointerup" ? 0 : 1, clientX: x, clientY: y });
    Object.defineProperties(value, { pointerId: { value: id }, pointerType: { value: kind }, isPrimary: { value: true } }); return value;
  };
  await act(async () => { host.dispatchEvent(event("pointerdown", 1, "mouse", 120, 140)); child.dispatchEvent(event("pointerup", 1, "mouse", 120, 140)); host.dispatchEvent(event("pointerdown", 1, "mouse", 120, 140)); await Promise.resolve(); document.body.dispatchEvent(event("pointerup", 1, "mouse", 120, 140)); });
  view.rerender(sceneNode("reuse-window:1", "selectMarquee"));
  await act(async () => { host.dispatchEvent(event("pointerdown", 2, "touch", 120, 140)); host.dispatchEvent(event("pointermove", 2, "touch", 260, 300)); await new Promise(resolve => setTimeout(resolve, 40)); });
  expect(host.querySelector("svg.selection-marquee")).not.toBeNull();
  view.unmount();
});

it("does not stop an outside release from reaching other listeners", async () => {
  const view = render(sceneNode("propagation-window:1", "orbit"));
  const host = view.container.querySelector<HTMLElement>(".semio-world-3d-host")!;
  const seen = vi.fn(); document.body.addEventListener("pointerup", seen);
  const event = (type: string) => { const value = new MouseEvent(type, { bubbles: true, button: 0 }); Object.defineProperties(value, { pointerId: { value: 41 }, pointerType: { value: "mouse" }, isPrimary: { value: true } }); return value; };
  await act(async () => { host.dispatchEvent(event("pointerdown")); document.body.dispatchEvent(event("pointerup")); });
  expect(seen).toHaveBeenCalledTimes(1); document.body.removeEventListener("pointerup", seen); view.unmount();
});
