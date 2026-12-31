// #region 🧲️Header
/** 🧲️ `🌐️World3dHost` marquee frame law: the marquee path grows once per animation frame, not once per pointer event, so a drag of N events in one frame costs one
 * React update and one marquee hit test; the release still sends the single selection command. Driven with real `PointerEvent`s; only the WebGL seam is replaced, as in `🤏️multi-touch`. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import "../🧊️scene-refs/🟦️.ts";
import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { createElement, type ReactNode } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
// #endregion 🔌️Adapters

// #region 🧪️SceneSeam
vi.mock("../../🌤️view-environment/🟦️.ts", async (original) => ({ ...await original<typeof import("../../🌤️view-environment/🟦️.ts")>(), worldWebglAvailable: () => true }));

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

vi.mock("@semio-tech/framework/infinite/world/r3f", async (importOriginal) => {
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
import { WindowInstanceIdContext } from "../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";

const dispatched: string[] = [];

function sceneNode(selectedIds: readonly string[]) {
  return createElement(
    WindowInstanceIdContext.Provider,
    { value: "frame-window:1" },
    createElement(World3dHost as never, {
      node: {
        type: "componentScene",
        surfaceId: "frame-window",
        controllerId: "frame-app",
        componentKind: "world-3d",
        world3d: {
          cameraJson: JSON.stringify({ position: [10, -10, 10], target: [0, 0, 0], zoom: 1, fov: 45 }),
          meshesJson: "{}",
          instancesJson: "[]",
          selectionJson: JSON.stringify({ ids: selectedIds }),
          vorticesJson: "[]",
          attractionsJson: "[]",
          interactionJson: '{"activeUtility":"select"}',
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
  return new PointerEvent(type, { bubbles: true, cancelable: true, pointerId, clientX, clientY, pointerType: "mouse", button: 0, buttons: 1 });
}

function mountWorld(selectedIds: readonly string[] = []): HTMLElement {
  const view = render(sceneNode(selectedIds));
  return view.container.querySelector(".semio-world-3d-host") as HTMLElement;
}
// #endregion 🧪️SceneSeam

// #region 🧲️MarqueeFrameLaws
describe("🧲️ world 3d host marquee per frame", () => {
  afterEach(() => {
    cleanup();
    dispatched.length = 0;
    vi.unstubAllGlobals();
  });

  it("schedules at most one animation frame for any number of pointer moves of a frame, and no frame without a press", () => {
    const host = mountWorld();
    const scheduled: FrameRequestCallback[] = [];
    vi.stubGlobal("requestAnimationFrame", (callback: FrameRequestCallback) => scheduled.push(callback));
    vi.stubGlobal("cancelAnimationFrame", () => undefined);
    act(() => void host.dispatchEvent(pointer("pointermove", 1, 100, 100)));
    expect(scheduled).toHaveLength(0);
    act(() => void host.dispatchEvent(pointer("pointerdown", 1, 120, 140)));
    const before = scheduled.length;
    act(() => {
      for (let step = 1; step <= 40; step += 1) host.dispatchEvent(pointer("pointermove", 1, 120 + step * 4, 140 + step * 3));
    });
    expect(scheduled.length - before).toBe(1);
    act(() => scheduled.splice(0).forEach((callback) => callback(0)));
    act(() => void host.dispatchEvent(pointer("pointerup", 1, 280, 260)));
    expect(dispatched.filter((action) => action !== "noteWorldNavigation" && !action.startsWith("setPresence"))).not.toContain("interactionHover");
  });

  it("commits an empty marquee selection on release before its preview frame", () => {
    const host = mountWorld(["selected"]);
    const scheduled: FrameRequestCallback[] = [];
    vi.stubGlobal("requestAnimationFrame", (callback: FrameRequestCallback) => scheduled.push(callback));
    const cancel = vi.fn();
    vi.stubGlobal("cancelAnimationFrame", cancel);
    act(() => void host.dispatchEvent(pointer("pointerdown", 1, 120, 140)));
    act(() => void host.dispatchEvent(pointer("pointermove", 1, 200, 220)));
    expect(scheduled).toHaveLength(1);
    act(() => void host.dispatchEvent(pointer("pointerup", 1, 200, 220)));
    expect(cancel).toHaveBeenCalledWith(1);
    expect(dispatched.filter((action) => action === "worldSelect" || action === "interactionSelect")).toHaveLength(1);
  });

  it("cancels the pending frame without committing when the pointer is cancelled", () => {
    const host = mountWorld(["selected"]);
    vi.stubGlobal("requestAnimationFrame", () => 1);
    const cancel = vi.fn();
    vi.stubGlobal("cancelAnimationFrame", cancel);
    act(() => void host.dispatchEvent(pointer("pointerdown", 1, 120, 140)));
    act(() => void host.dispatchEvent(pointer("pointermove", 1, 200, 220)));
    act(() => void host.dispatchEvent(pointer("pointercancel", 1, 200, 220)));
    expect(cancel).toHaveBeenCalledWith(1);
    expect(dispatched.filter((action) => action === "worldSelect" || action === "interactionSelect")).toHaveLength(0);
  });
});
// #endregion 🧲️MarqueeFrameLaws
