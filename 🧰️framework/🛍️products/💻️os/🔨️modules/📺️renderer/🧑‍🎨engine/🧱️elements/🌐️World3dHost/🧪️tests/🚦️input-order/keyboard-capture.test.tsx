// @vitest-environment jsdom
import { act, cleanup, render } from "@testing-library/react";
import { createElement, type KeyboardEvent as ReactKeyboardEvent, type ReactNode } from "react";
import { afterEach, expect, it, vi } from "vitest";

vi.mock("@react-three/fiber", async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  const three = await import("three");
  const camera = new three.PerspectiveCamera(45, 1, 0.1, 1000);
  camera.position.set(10, -10, 10);
  camera.lookAt(0, 0, 0);
  camera.updateMatrixWorld(true);
  const state = { camera, gl: { domElement: { clientWidth: 800, clientHeight: 800 } }, scene: new three.Scene(), size: { width: 800, height: 800 }, raycaster: new three.Raycaster(), invalidate: () => {}, clock: { elapsedTime: 0 } };
  return { ...actual, useFrame: () => {}, useThree: (selector?: (value: typeof state) => unknown) => selector ? selector(state) : state, useLoader: () => null };
});

vi.mock("@semio-tech/infinite-world-r3f", async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  const passthrough = ({ children }: { children?: ReactNode }) => createElement("div", null, children);
  return { ...actual, WorldCanvas: ({ children, overlay }: { children?: ReactNode; overlay?: ReactNode }) => createElement("div", null, overlay, children), WorldOrbitGated: () => null, WorldOrbitViewControls: () => null, WorldProjectionRig: () => null, WorldOrbitViewSnapGateProvider: passthrough, WorldLodBridge: passthrough, WorldVolumeLayer: () => null, WorldReferenceLayer: () => null };
});

vi.mock("../../../🗺️WorldTerrainLayer/🟦️.tsx", async (importOriginal) => ({ ...(await importOriginal() as Record<string, unknown>), WorldTerrainLayer: () => null }));

import { World3dHost } from "../../🟦️.tsx";
import { AppArgumentKeybindingsContext } from "../../../🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import rebind from "./nudge-rebind.json";

afterEach(() => { cleanup(); vi.useRealTimers(); });

it("lets bound arrows reach the editor and does not nudge passive selections", () => {
  vi.useFakeTimers();
  const actions: string[] = [], editor: string[] = [];
  const bindings = [{ keys: "arrowleft", action: { action: "select-left" } }];
  const node = (interactive: boolean) => ({ type: "componentScene", surfaceId: "w", controllerId: "app", componentKind: "world-3d", world3d: { cameraJson: JSON.stringify({ position: [10, -10, 10], target: [0, 0, 0], zoom: 1, fov: 45 }), meshesJson: "{}", instancesJson: "[]", selectionJson: JSON.stringify({ ids: ["a"], interactive }), vorticesJson: "[]", lodJson: "{}", sectionJson: "{}" } });
  const tree = (interactive: boolean) => createElement("div", { onKeyDown: (event: ReactKeyboardEvent) => editor.push(event.key) }, createElement(AppArgumentKeybindingsContext.Provider, { value: bindings }, createElement(World3dHost as never, { node: node(interactive), onAction: (action: { action: string }) => void actions.push(action.action) })));
  const view = render(tree(true));
  const surface = () => view.container.querySelector("[data-surface-id]")!;
  act(() => { surface().dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowLeft", bubbles: true, cancelable: true })); vi.advanceTimersByTime(400); });
  expect(editor).toEqual(["ArrowLeft"]);
  expect(actions).not.toContain("translateSelection");
  act(() => { surface().dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowRight", bubbles: true, cancelable: true })); vi.advanceTimersByTime(400); });
  expect(actions).toContain("translateSelection");
  actions.length = 0;
  view.rerender(tree(false));
  act(() => { surface().dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowRight", bubbles: true, cancelable: true })); vi.advanceTimersByTime(400); });
  expect(actions).not.toContain("translateSelection");
});

it("does not carry a pending nudge into a rebound viewport", () => {
  vi.useFakeTimers();
  const actions: { action: string; controllerId: string }[] = [];
  const tree = (owner: typeof rebind.before) => createElement(World3dHost as never, { node: { type: "componentScene", surfaceId: owner.surface, controllerId: owner.controller, componentKind: "world-3d", world3d: { cameraJson: JSON.stringify({ position: [10, -10, 10], target: [0, 0, 0], zoom: 1, fov: 45 }), meshesJson: "{}", instancesJson: "[]", selectionJson: JSON.stringify({ ids: [rebind.selection], interactive: true }), vorticesJson: "[]", lodJson: "{}", sectionJson: "{}" } }, onAction: (action: { action: string; controllerId: string }) => void actions.push(action) });
  const view = render(tree(rebind.before));
  const surface = () => view.container.querySelector("[data-surface-id]")!;
  const key = () => surface().dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowRight", bubbles: true, cancelable: true }));
  act(() => { key(); });
  view.rerender(tree(rebind.after));
  act(() => { vi.advanceTimersByTime(400); });
  expect(actions.filter(action => action.action === "translateSelection")).toEqual([]);
  act(() => { key(); vi.advanceTimersByTime(400); });
  expect(actions.filter(action => action.action === "translateSelection")).toMatchObject([{ controllerId: rebind.expectedController }]);
});
