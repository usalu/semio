/** 🎛️ The 3D host shows the gesture bar from what the scene selection publishes. */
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
import { WindowInstanceIdContext } from "../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";

afterEach(cleanup);

it.each([[{ engagementGesture: true }, "wall", true], [{ engagementCycle: true }, "wall", true], [{}, "wall", false], [{ ids: ["a"] }, "select", true], [{ ids: ["a"] }, "wall", false], [{}, "select", false]])("a selection of %j under %s shows the bar after a touch: %s", (selection, utility, shown) => {
  const node = { type: "componentScene", surfaceId: "w", controllerId: "app", componentKind: "world-3d", world3d: { cameraJson: JSON.stringify({ position: [10, -10, 10], target: [0, 0, 0], zoom: 1, fov: 45 }), meshesJson: "{}", instancesJson: "[]", selectionJson: JSON.stringify(selection), vorticesJson: "[]", attractionsJson: "[]", interactionJson: JSON.stringify({ activeUtility: utility }) } };
  const { container } = render(createElement(WindowInstanceIdContext.Provider, { value: "model:1" }, createElement(World3dHost as never, { node, onAction: () => Promise.resolve() })));
  act(() => void window.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, pointerType: "touch" })));
  expect(container.querySelector("[data-gesture-bar]")).toBeNull();
  const surface = container.querySelector(".semio-world-3d-host")!;
  const control = document.createElement("button");
  control.dataset.surfaceControl = "";
  surface.appendChild(control);
  const touch = () => new PointerEvent("pointerdown", { bubbles: true, pointerType: "touch" });
  act(() => void control.dispatchEvent(touch()));
  expect(container.querySelector("[data-gesture-bar]")).toBeNull();
  act(() => void surface.dispatchEvent(touch()));
  expect(container.querySelector("[data-gesture-bar]") !== null).toBe(shown);
});
