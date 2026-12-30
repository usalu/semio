// @vitest-environment jsdom
import { act, cleanup, render } from "@testing-library/react";
import { createElement, type ReactNode } from "react";
import { afterEach, expect, it, vi } from "vitest";

vi.mock("/Users/ueli/.rb/pg/.deps/2284918eb79014cc363f/node_modules/@react-three/fiber/dist/react-three-fiber.cjs.js", async (original) => {
  const actual = await original() as Record<string, unknown>, three = await import("three");
  const camera = new three.PerspectiveCamera(45, 1, 0.1, 1000);
  camera.position.set(10, -10, 10); camera.lookAt(0, 0, 0); camera.updateMatrixWorld(true);
  const state = { camera, gl: { domElement: { clientWidth: 800, clientHeight: 800 } }, scene: new three.Scene(), size: { width: 800, height: 800 }, raycaster: new three.Raycaster(), invalidate: () => {}, clock: { elapsedTime: 0 } };
  return { ...actual, useFrame: () => {}, useThree: (selector?: (value: typeof state) => unknown) => selector ? selector(state) : state, useLoader: () => null };
});
vi.mock("/Users/ueli/.rb/pg/🧰️framework/📦️packages/🟦️typescript/♾️infinite/🌍️world/🎨️r3f/🟦️.ts", async (original) => {
  const actual = await original() as Record<string, unknown>, passthrough = ({ children }: { children?: ReactNode }) => createElement("div", null, children);
  return { ...actual, WorldCanvas: ({ children, overlay }: { children?: ReactNode; overlay?: ReactNode }) => createElement("div", null, overlay, children), WorldOrbitGated: () => null, WorldOrbitViewControls: () => null, WorldProjectionRig: () => null, WorldOrbitViewSnapGateProvider: passthrough, WorldLodBridge: passthrough, WorldVolumeLayer: () => null, WorldReferenceLayer: () => null };
});
vi.mock("/Users/ueli/.rb/pg/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/🟦️.tsx", async (original) => ({ ...await original() as Record<string, unknown>, WorldTerrainLayer: () => null }));
import { World3dHost } from "/Users/ueli/.rb/pg/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🟦️.tsx";
import { useUiKeybindingsByControlId } from "@semio-tech/ui-react";

afterEach(() => { cleanup(); vi.useRealTimers(); });
it("mounts pinned host and sends a focused keyboard camera update", async () => {
  expect(typeof useUiKeybindingsByControlId).toBe("function");
  vi.useFakeTimers();
  const actions: { action: string; args: unknown }[] = [];
  const node = { type: "componentScene", surfaceId: "w", controllerId: "app", componentKind: "world-3d", world3d: { cameraJson: JSON.stringify({ position: [10, -10, 10], target: [0, 0, 0], zoom: 1, fov: 45 }), meshesJson: "{}", instancesJson: "[]", selectionJson: JSON.stringify({ ids: ["a"], interactive: true }), vorticesJson: "[]", lodJson: "{}", sectionJson: "{}" } };
  const view = render(createElement(World3dHost as never, { node, onAction: (action: { action: string; args: unknown }) => void actions.push(action) }));
  const surface = view.container.querySelector("[data-surface-id]") as HTMLElement;
  expect(surface).toBeTruthy();
  surface.focus();
  const before = surface.getAttribute("data-viewport-camera-json");
  const event = new KeyboardEvent("keydown", { key: "ArrowRight", bubbles: true, cancelable: true });
  await act(async () => { surface.dispatchEvent(event); await vi.advanceTimersByTimeAsync(400); });
  expect(event.defaultPrevented).toBe(true);
  expect(surface.getAttribute("data-viewport-camera-json")).not.toBe(before);
  expect(actions.some(value => value.action === "setCamera")).toBe(true);
  actions.length = 0;
  const passive = { ...node, world3d: { ...node.world3d, selectionJson: JSON.stringify({ ids: ["a"], interactive: false }) } };
  view.rerender(createElement(World3dHost as never, { node: passive, onAction: (action: { action: string; args: unknown }) => void actions.push(action) }));
  const beforePassive = surface.getAttribute("data-viewport-camera-json");
  const passiveEvent = new KeyboardEvent("keydown", { key: "ArrowLeft", bubbles: true, cancelable: true });
  await act(async () => { surface.dispatchEvent(passiveEvent); await vi.advanceTimersByTimeAsync(400); });
  expect(passiveEvent.defaultPrevented).toBe(true);
  expect(surface.getAttribute("data-viewport-camera-json")).not.toBe(beforePassive);
  expect(actions.some(value => value.action === "setCamera")).toBe(false);
});
