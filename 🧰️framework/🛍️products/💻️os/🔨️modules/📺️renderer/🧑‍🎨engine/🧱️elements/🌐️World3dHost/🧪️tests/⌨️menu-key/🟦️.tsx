/** ⌨️ Shift+F10 and the menu key on a focused 3D drawing open its context menu and pick nothing. */
// #region 🔌️Adapters
import "../🧊️scene-refs/🟦️.ts";
import law from "./ownership.json" with { type: "json" };
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createElement, type KeyboardEvent as ReactKeyboardEvent, type ReactNode } from "react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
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
import { ToolRunProvisionalIdsContext } from "../../⏯️tool-run-trace/🟦️.tsx";
import { AppArgumentKeybindingsContext } from "../../../🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import { editorBindsKeyV1 } from "../../⌨️keyboard/🟦️.ts";
import sceneFixture from "../🧫️fixtures/⏯️tool-run-trace-mount.json" with { type: "json" };
import { PerspectiveCamera, Vector3 } from "three";
import { WindowInstanceIdContext } from "../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";

beforeEach(() => {
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue({} as ReturnType<HTMLCanvasElement["getContext"]>);
});
afterEach(() => { cleanup(); vi.restoreAllMocks(); });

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

it.each(law.keyboardOwnership)("respects keyboard ownership for $key, composing=$composing, prevented=$prevented", async (row) => {
  const actions = vi.fn();
  const request = vi.fn(async () => []);
  const view = render(createElement(WindowInstanceIdContext.Provider, { value: "model:1" }, createElement(World3dHost as never, { node, onAction: actions, requestContextMenu: request })));
  const host = view.container.querySelector<HTMLElement>("[data-surface-id]")!;
  host.focus();
  const event = new KeyboardEvent("keydown", { key: row.key, isComposing: row.composing, bubbles: true, cancelable: true });
  if (row.prevented) event.preventDefault();
  await act(async () => { host.dispatchEvent(event); });
  expect(actions.mock.calls.some(([action]) => action.action === "clearSelection" || action.action === "worldPick")).toBe(row.selectionCleared);
  expect(request.mock.calls.length > 0).toBe(row.menuOpened);
});

it.each(law.arrowOwnership)("routes selected=$selected bound=$bound alt=$alt shift=$shift arrow to its owner", async (row) => {
  const actions = vi.fn();
  const owner = vi.fn();
  const bindings = row.bound ? [{ keys: row.alt ? "alt+arrowright" : "arrowright", action: { action: "fixture.action" } }] : [];
  const selectedNode = { ...node, world3d: { ...node.world3d, instancesJson: JSON.stringify([sceneFixture.instances[0]]), meshesJson: JSON.stringify(Object.fromEntries(sceneFixture.meshes.map((mesh) => [mesh.id, mesh.data]))), selectionJson: JSON.stringify({ ids: row.selected ? [sceneFixture.instances[0]!.id] : [] }) } };
  const view = render(createElement(AppArgumentKeybindingsContext.Provider, { value: bindings }, createElement("div", { onKeyDown: (event: ReactKeyboardEvent) => { if (editorBindsKeyV1(event.nativeEvent, bindings, new Map())) owner(); } }, createElement(WindowInstanceIdContext.Provider, { value: "model:1" }, createElement(World3dHost as never, { node: selectedNode, onAction: actions })))));
  const host = view.container.querySelector<HTMLElement>("[data-surface-id]")!;
  host.focus();
  fireEvent.keyDown(host, { key: "ArrowRight", altKey: row.alt, shiftKey: row.shift });
  await act(async () => { await new Promise((resolve) => setTimeout(resolve, 450)); });
  expect(actions.mock.calls.some(([action]) => action.action === "translateSelection")).toBe(row.translation);
  if (row.translation) expect(actions).toHaveBeenCalledWith(expect.objectContaining({ action: "translateSelection", args: expect.objectContaining({ ids: [sceneFixture.instances[0]!.id], dx: 1, dy: 0, dz: 0 }) }));
  expect(actions.mock.calls.some(([action]) => action.action === "setCamera")).toBe(row.camera);
  if (row.alt && row.camera) {
    expect(host.getAttribute("aria-keyshortcuts")).toContain(row.shift ? "Alt+Shift+ArrowRight" : "Alt+ArrowRight");
    expect(actions.mock.calls.some(([action]) => action.action === "clearSelection" || action.action === "worldPick")).toBe(false);
    const camera = actions.mock.calls.find(([action]) => action.action === "setCamera")?.[0].args.camera;
    const start = new Vector3(10, -10, 10);
    const vertical = new Vector3(0, 0, 1);
    const target = row.pan ? new Vector3().crossVectors(vertical, start).setLength(start.length() / 10) : new Vector3();
    const position = row.pan ? start.clone().add(target) : start.clone().applyAxisAngle(vertical, -Math.PI / 12);
    expect(new Vector3().fromArray(camera.position).distanceTo(position)).toBeLessThan(1e-8);
    expect(new Vector3().fromArray(camera.target).distanceTo(target)).toBeLessThan(1e-8);
  }
  expect(owner.mock.calls.length > 0).toBe(row.owner);
});

it.each(law.touchRelease)("$release during a touch orbit does not invent a selection", async ({ release, selected }) => {
  const actions = vi.fn();
  const instance = sceneFixture.instances[0]!;
  const sceneNode = { ...node, world3d: { ...node.world3d, meshesJson: JSON.stringify(sceneFixture.meshes), instancesJson: JSON.stringify([instance]), selectionJson: JSON.stringify({ ids: [], selectionMode: "object" }), interactionJson: JSON.stringify({ activeUtility: "select" }) } };
  const view = render(createElement(WindowInstanceIdContext.Provider, { value: "model:1" }, createElement(World3dHost as never, { node: sceneNode, onAction: actions })));
  const host = view.container.querySelector<HTMLElement>("[data-surface-id]")!;
  host.getBoundingClientRect = () => new DOMRect(0, 0, 800, 800);
  const camera = new PerspectiveCamera(45, 1, 0.1, 1000); camera.position.set(10, -10, 10); camera.lookAt(0, 0, 0); camera.updateMatrixWorld(true);
  const point = new Vector3(instance.position[0] + 0.5, instance.position[1] + 0.5, instance.position[2]).project(camera);
  const x = (point.x + 1) * 400, y = (1 - point.y) * 400;
  const pointer = (type: string) => { const event = new MouseEvent(type, { bubbles: true, cancelable: true, button: type === "pointercancel" ? -1 : 0, clientX: x, clientY: y }); Object.defineProperties(event, { pointerId: { value: 1 }, pointerType: { value: "touch" }, isPrimary: { value: true } }); return event; };
  await act(async () => { host.dispatchEvent(pointer("pointerdown")); host.dispatchEvent(pointer(release)); });
  expect(actions.mock.calls.some(([action]) => action.action === "worldPick" || action.action === "worldSelect")).toBe(selected);
});

it.each(law.provisionalPick)("mounted viewport ignores $name", async ({ real, expected, source }) => {
  const actions = vi.fn();
  const base = sceneFixture.instances[0]!;
  const preview = { ...base, id: "preview", interactionId: "preview-alias", meshId: "pending", provisional: source === "authored", disabled: source === "disabled" };
  const provisionalIds = new Set(source === "id" ? ["preview"] : source === "alias" ? ["preview-alias"] : []);
  const instances = real ? [preview, { ...base, id: "real" }] : [preview];
  const world = { ...node, world3d: { ...node.world3d, meshesJson: JSON.stringify(sceneFixture.meshes), instancesJson: JSON.stringify(instances), selectionJson: JSON.stringify({ ids: [], selectionMode: "object" }), interactionJson: JSON.stringify({ activeUtility: "select" }) } };
  const view = render(createElement(ToolRunProvisionalIdsContext.Provider, { value: provisionalIds }, createElement(WindowInstanceIdContext.Provider, { value: "model:1" }, createElement(World3dHost as never, { node: world, onAction: actions }))));
  const host = view.container.querySelector<HTMLElement>("[data-surface-id]")!; host.getBoundingClientRect = () => new DOMRect(0, 0, 800, 800);
  const camera = new PerspectiveCamera(45, 1, 0.1, 1000); camera.position.set(10, -10, 10); camera.lookAt(0, 0, 0); camera.updateMatrixWorld(true);
  const point = new Vector3(base.position[0] + 0.5, base.position[1] + 0.5, base.position[2]).project(camera);
  const pointer = (type: string) => { const event = new MouseEvent(type, { bubbles: true, cancelable: true, button: 0, clientX: (point.x + 1) * 400, clientY: (1 - point.y) * 400 }); Object.defineProperties(event, { pointerId: { value: 1 }, pointerType: { value: "touch" }, isPrimary: { value: true } }); return event; };
  await act(async () => { host.dispatchEvent(pointer("pointerdown")); host.dispatchEvent(pointer("pointerup")); });
  const selected = actions.mock.calls.filter(([action]) => action.action === "worldPick");
  if (expected === null) expect(selected).toHaveLength(0);
  else expect(selected).toEqual([[expect.objectContaining({ action: "worldPick", args: expect.objectContaining({ id: expected === -1 ? null : expected }) })]]);
});
