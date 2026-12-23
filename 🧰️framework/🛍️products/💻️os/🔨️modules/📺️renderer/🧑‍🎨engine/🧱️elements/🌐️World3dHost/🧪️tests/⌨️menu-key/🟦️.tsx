/** ⌨️ Shift+F10 and the menu key on a focused 3D drawing open its context menu and pick nothing. */
// #region 🔌️Adapters
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createElement, type ReactNode } from "react";
import { afterEach, expect, it, vi } from "vitest";
// #endregion 🔌️Adapters

// #region 🧪️SceneSeam
vi.mock("@react-three/fiber", async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  const three = await import("three");
  const camera = new three.PerspectiveCamera(45, 1, 0.1, 1000);
  camera.position.set(10, -10, 10);
  camera.lookAt(0, 0, 0);
  camera.updateMatrixWorld(true);
  const state = { camera, gl: { domElement: { clientWidth: 800, clientHeight: 800 } }, scene: new three.Scene(), size: { width: 800, height: 800 }, raycaster: new three.Raycaster(), invalidate: () => {}, clock: { elapsedTime: 0 } };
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

it.each([{ key: "F10", shiftKey: true }, { key: "ContextMenu" }])("%j asks for the context menu of the selection", async (press) => {
  const calls: string[] = [];
  const node = { type: "componentScene", surfaceId: "w", controllerId: "app", componentKind: "world-3d", world3d: { cameraJson: JSON.stringify({ position: [10, -10, 10], target: [0, 0, 0], zoom: 1, fov: 45 }), meshesJson: "{}", instancesJson: "[]", selectionJson: JSON.stringify({ ids: ["a"] }), vorticesJson: "[]", lodJson: "{}", sectionJson: "{}" } };
  const { container } = render(createElement(WindowInstanceIdContext.Provider, { value: "model:1" }, createElement(World3dHost as never, { node, onAction: (action: { action: string }) => void calls.push(action.action), requestContextMenu: async (request: { surface: { selection: unknown } }) => (calls.push(JSON.stringify(request.surface.selection)), []) })));
  fireEvent.keyDown(container.querySelector("[data-surface-id]")!, press);
  await new Promise((resolve) => setTimeout(resolve, 0));
  expect(calls.filter((call) => call !== "setCamera")).toEqual([JSON.stringify([{ domain: "object", ids: ["a"] }])]);
});
