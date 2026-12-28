/** ⌨️ Shift+F10 and the menu key on a focused 3D drawing open its context menu and pick nothing. */
// #region 🔌️Adapters
import law from "./ownership.json" with { type: "json" };
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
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

const node = { type: "componentScene", surfaceId: "w", controllerId: "app", componentKind: "world-3d", world3d: { cameraJson: JSON.stringify({ position: [10, -10, 10], target: [0, 0, 0], zoom: 1, fov: 45 }), meshesJson: "{}", instancesJson: "[]", selectionJson: JSON.stringify({ ids: ["a"] }), vorticesJson: "[]", lodJson: "{}", sectionJson: "{}" } };

it.each([{ key: "F10", shiftKey: true }, { key: "ContextMenu" }])("%j asks for the context menu of the selection", async (press) => {
  const calls: string[] = [];
  const { container } = render(createElement(WindowInstanceIdContext.Provider, { value: "model:1" }, createElement(World3dHost as never, { node, onAction: (action: { action: string }) => void calls.push(action.action), requestContextMenu: async (request: { surface: { selection: unknown } }) => (calls.push(JSON.stringify(request.surface.selection)), []) })));
  fireEvent.keyDown(container.querySelector("[data-surface-id]")!, press);
  await new Promise((resolve) => setTimeout(resolve, 0));
  expect(calls.filter((call) => call !== "setCamera")).toEqual([JSON.stringify([{ domain: "object", ids: ["a"] }])]);
});

function mountMenu() {
  const calls = vi.fn();
  const waiting: ((value: { id: string; label: string; action: string }[]) => void)[] = [];
  const request = vi.fn(() => new Promise<{ id: string; label: string; action: string }[]>(resolve => waiting.push(resolve)));
  const scene = (change = "") => createElement(WindowInstanceIdContext.Provider, { value: law.windows[Number(change === "window")] },
    createElement(World3dHost as never, {
      node: { ...node, controllerId: change === "controller" ? "other" : node.controllerId, surfaceId: change === "surface" ? "other" : node.surfaceId },
      onAction: calls, requestContextMenu: change === "disabled" ? undefined : request,
    }));
  const view = render(scene());
  const host = view.container.querySelector<HTMLElement>("[data-surface-id]")!;
  host.getBoundingClientRect = () => new DOMRect(...law.bounds);
  host.focus();
  fireEvent.keyDown(host, { key: "F10", shiftKey: true });
  expect(request).toHaveBeenCalledWith(expect.objectContaining({
    windowInstanceId: law.windows[0], point: law.point,
    surface: expect.objectContaining({ surfaceId: node.surfaceId, selection: law.selection }),
  }));
  const reply = async () => act(async () => waiting.shift()!([{ id: "inspect", label: "Inspect model", action: "inspect" }]));
  return { host, calls, view, reply, change: (key: string) => view.rerender(scene(key)) };
}

it.each(law.cancel)("discards a pending world menu on %s", async key => {
  const { host, reply, change } = mountMenu();
  if (key === "refocus") { host.blur(); host.focus(); }
  else if (key === "escape") fireEvent.keyDown(host, { key: "Escape" });
  else if (key === "pointer") fireEvent.pointerDown(document.body);
  else change(key);
  await reply();
  expect(document.body.textContent).not.toContain("Inspect model");
});

it.each(law.replace)("retires a visible world menu on %s", async key => {
  const { view, reply, change } = mountMenu();
  await reply();
  expect(view.getByText("Inspect model")).toBeTruthy();
  change(key);
  expect(document.body.textContent).not.toContain("Inspect model");
});
