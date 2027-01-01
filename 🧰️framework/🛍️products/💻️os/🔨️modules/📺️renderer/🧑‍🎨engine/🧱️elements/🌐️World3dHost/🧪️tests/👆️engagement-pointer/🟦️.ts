import { act, cleanup, renderHook } from "@testing-library/react";
import { OrthographicCamera, PerspectiveCamera, Plane, Raycaster, Vector2, Vector3 } from "three";
import Ajv from "ajv";
import { afterEach, expect, it, vi } from "vitest";
import schema from "../../🧬️schema/🧭️engagement/🔣️.json";
import { runAfterGestureLanesV1 } from "../../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { useActiveUtilityState } from "../../👆️pointer-and-drop/🔶️active-utility/🟦️.ts";
import { world3dPointerRay } from "../../📐️working-plane/🟦️.ts";
import { trackWorld3dCameraTarget, type world3dPointerCamera } from "../../🎯️marquee-and-bridges/🟦️.tsx";
import cameras from "../🧫️fixtures/🎥️engagement-camera.json";
import gestures from "../🧫️fixtures/engagement-gesture.json";
import fixture from "../🧫️fixtures/engagement-pointer-order.json";

const pointerMessage = new Ajv().addSchema(schema).getSchema(`${schema.$id}#/$defs/pointer`)!;
const cancelMessage = new Ajv().addSchema(schema).getSchema(`${schema.$id}#/$defs/pointerCancel`)!;

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

it("coalesces surface hover before the triangle query and retires it at a press", async () => {
  const frames = new Map<number, FrameRequestCallback>();
  let next = 0, reads = 0;
  vi.stubGlobal("requestAnimationFrame", (callback: FrameRequestCallback) => { frames.set(++next, callback); return next; });
  vi.stubGlobal("cancelAnimationFrame", (id: number) => frames.delete(id));
  const values = [-1, -1, 0, 1, -1, 0, 0, 1, 0];
  const positions = new Proxy(values, { get(target, key, receiver) { if (typeof key === "string" && /^\d+$/.test(key)) reads++; return Reflect.get(target, key, receiver); } });
  const camera = new OrthographicCamera(-1, 1, 1, -1, 0.1, 10);
  camera.position.z = 2;
  camera.updateMatrixWorld();
  const sent: [string, number][] = [];
  const idle = () => false, pass = () => ({ kind: "single" });
  const core = {
    gestureOwner: {}, activeUtility: "cut", interaction: { activeUtility: "cut" }, cameraRef: { current: camera },
    cameraState: { position: [0, 0, 2], target: [0, 0, 0] }, hostRef: { current: { getBoundingClientRect: () => new DOMRect(0, 0, 100, 100) } },
    node: { surfaceId: "cad/top" }, selection: { engagementSessionActive: true, engagementSurface: true },
    marqueeStartRef: { current: null }, wasMarqueeDragRef: { current: false },
    instancesRef: { current: [{ id: "face", meshId: "face" }] }, meshesRef: { current: [{ id: "face", data: { positions, indices: [] } }] },
    gestureRecognizer: { down: pass, move: pass }, beginHandleDrag: idle, beginRelocateDrag: idle, updateHandleDrag: idle, updateRelocateDrag: idle, publishWorldPresenceView: idle,
    dispatch: idle, dispatchSettled: (action: string, args: { position: number[] }) => { sent.push([action, args.position[0]!]); return Promise.resolve(); },
  };
  const hook = renderHook(() => useActiveUtilityState({ core: core as unknown as Parameters<typeof useActiveUtilityState>[0]["core"] }));
  const pointer = (clientX: number) => ({ pointerId: 1, pointerType: "mouse", currentTarget: {}, clientX, clientY: 50, button: 0 }) as unknown as Parameters<typeof hook.result.current.handlePointerMove>[0];
  await act(async () => { hook.result.current.handlePointerMove(pointer(40)); hook.result.current.handlePointerMove(pointer(45)); hook.result.current.handlePointerMove(pointer(55)); });
  expect(reads).toBe(0);
  expect(frames.size).toBe(1);
  await act(async () => { const [id, run] = [...frames][0]!; frames.delete(id); run(0); });
  expect(reads).toBeGreaterThan(0);
  expect(sent).toEqual([["worldPointerMove", expect.closeTo(0.1)]]);
  const beforeLeave = reads;
  await act(async () => { hook.result.current.handlePointerMove(pointer(45)); hook.result.current.cancelPreview(); });
  expect(frames.size).toBe(0);
  expect(reads).toBe(beforeLeave);
  expect(sent).toHaveLength(1);
  await act(async () => { hook.result.current.handlePointerMove(pointer(45)); hook.result.current.handlePointerDown(pointer(60)); });
  expect(frames.size).toBe(0);
  expect(sent.map(([action]) => action)).toEqual(["worldPointerMove", "worldPointerDown"]);
  await act(async () => { hook.result.current.releaseEngagement({ ...pointer(60), type: "pointerup" }); });
  await act(async () => { hook.result.current.handlePointerMove(pointer(45)); hook.result.current.releaseEngagement({ ...pointer(45), type: "pointercancel" }); });
  expect(frames.size).toBe(0);
  await act(async () => { hook.result.current.handlePointerMove(pointer(45)); });
  expect(frames.size).toBe(1);
  hook.unmount();
  expect(frames.size).toBe(0);
});

for (const row of fixture) it(row.id, async () => {
  const events: [string, number][] = [];
  const requests: (() => void)[] = [];
  const frames: FrameRequestCallback[] = [];
  const camera = new OrthographicCamera(-1, 1, 1, -1, 0.1, 10);
  camera.position.z = 2;
  camera.updateMatrixWorld();
  const record = (action: string, args: { position: [number, number, number] }) => events.push([action, args.position[0]]);
  const idle = () => false;
  const pass = () => ({ kind: "single" });
  const core = {
    gestureOwner: {},
    activeUtility: "cut",
    interaction: { activeUtility: "cut" },
    cameraRef: { current: camera },
    cameraState: { position: [0, 0, 2], target: [0, 0, 0] },
    hostRef: { current: { getBoundingClientRect: () => new DOMRect(0, 0, 100, 100) } },
    node: { surfaceId: "process/workpiece" },
    selection: { engagementSessionActive: true },
    wasMarqueeDragRef: { current: false },
    instancesRef: { current: [] },
    meshesRef: { current: [] },
    gestureRecognizer: { down: pass, move: pass },
    beginHandleDrag: idle,
    beginRelocateDrag: idle,
    updateHandleDrag: idle,
    updateRelocateDrag: idle,
    publishWorldPresenceView: idle,
    dispatch: record,
    dispatchSettled: (action: string, args: { position: [number, number, number] }) => {
      record(action, args);
      return new Promise<void>(resolve => requests.push(resolve));
    },
  };
  vi.stubGlobal("requestAnimationFrame", (callback: FrameRequestCallback) => frames.push(callback));
  const hook = renderHook(({ next }) => useActiveUtilityState({ core: next as unknown as Parameters<typeof useActiveUtilityState>[0]["core"] }), { initialProps: { next: core } });
  for (const [step, x] of row.steps) {
    await act(async () => {
      const pointer = { pointerId: 1, clientX: x, clientY: 50, button: 0 } as Parameters<typeof hook.result.current.handlePointerMove>[0];
      switch (step) {
        case "move": hook.result.current.handlePointerMove(pointer); break;
        case "down": hook.result.current.handlePointerDown(pointer); break;
        case "settle": frames.shift()?.(0); requests.shift()?.(); break;
        case "select": hook.rerender({ next: { ...core, activeUtility: "select", interaction: { activeUtility: "select" }, selection: { engagementSessionActive: false } } }); break;
        case "arm": hook.rerender({ next: core }); break;
      }
    });
  }
  expect(events).toEqual(row.events);
});

for (const cancellation of ["pointercancel", "pinch"] as const) it(`${cancellation} follows in-flight moves and discards a pending move`, async () => {
  const events: string[] = [];
  const requests: (() => void)[] = [];
  const camera = new OrthographicCamera(-1, 1, 1, -1, 0.1, 10);
  camera.position.z = 2;
  camera.updateMatrixWorld();
  const idle = () => false;
  const pass = () => ({ kind: "single" });
  let presses = 0;
  const core = {
    gestureOwner: {},
    activeUtility: "cut", interaction: { activeUtility: "cut" }, cameraRef: { current: camera },
    cameraState: { position: [0, 0, 2], target: [0, 0, 0] },
    hostRef: { current: { getBoundingClientRect: () => new DOMRect(0, 0, 100, 100) } },
    node: { surfaceId: "process/workpiece" },
    selection: { engagementSessionActive: true, engagementDrag: true, engagementCancel: true },
    marqueeStartRef: { current: null }, wasMarqueeDragRef: { current: false },
    instancesRef: { current: [] }, meshesRef: { current: [] }, gestureRecognizer: { down: () => (++presses > 1 ? { kind: "pinchBegin" } : pass()), move: pass }, yieldToPinch: idle,
    beginHandleDrag: idle, beginRelocateDrag: idle, updateHandleDrag: idle, updateRelocateDrag: idle, publishWorldPresenceView: idle,
    dispatch: idle,
    dispatchSettled: (action: string) => { events.push(action); return new Promise<void>(resolve => requests.push(resolve)); },
  };
  vi.stubGlobal("requestAnimationFrame", () => 0);
  const hook = renderHook(() => useActiveUtilityState({ core: core as unknown as Parameters<typeof useActiveUtilityState>[0]["core"] }));
  const pointer = (clientX: number, type = "pointermove", pointerId = 1) => ({ pointerId, pointerType: cancellation === "pinch" ? "touch" : "mouse", type, currentTarget: {}, clientX, clientY: 50, button: 0 }) as unknown as Parameters<typeof hook.result.current.handlePointerMove>[0];
  await act(async () => { hook.result.current.handlePointerDown(pointer(25)); hook.result.current.handlePointerMove(pointer(50)); hook.result.current.handlePointerMove(pointer(75)); if (cancellation === "pinch") hook.result.current.handlePointerDown(pointer(75, "pointerdown", 2)); else hook.result.current.releaseEngagement(pointer(75, "pointercancel")); });
  expect(events).toEqual(["worldPointerDown"]);
  await act(async () => { requests.shift()?.(); });
  expect(events).toEqual(["worldPointerDown", "worldPointerMove"]);
  await act(async () => { requests.shift()?.(); });
  expect(events).toEqual(["worldPointerDown", "worldPointerMove", "worldPointerCancel"]);
  await act(async () => { requests.shift()?.(); });
});

for (const row of gestures) it(row.id, async () => {
  expect(new Ajv({ strict: false }).compile(schema)(row.selection)).toBe(true);
  const events: unknown[] = [];
  const camera = new OrthographicCamera(-1, 1, 1, -1, 0.1, 10);
  camera.position.z = 2;
  camera.updateMatrixWorld();
  const record = (action: string, args: { position: number[]; unitsPerPixel: number; shiftKey: boolean; altKey: boolean; pane: string }) => {
    if (action === "engagementAbort") { events.push([action, args.pane]); return; }
    if (action === "worldPointerCancel") { expect(cancelMessage(args)).toBe(true); events.push([action, args.pane]); return; }
    expect(args.unitsPerPixel).toBeCloseTo(0.02, 6);
    events.push([action, Number(args.position[0]!.toFixed(6)), Number(args.position[2]!.toFixed(6)), [args.shiftKey && "shiftKey", args.altKey && "altKey"].filter(Boolean).join()]);
  };
  const idle = () => false;
  const pass = () => ({ kind: "single" });
  let presses = 0;
  const core = {
    gestureOwner: {},
    activeUtility: "cut",
    interaction: { activeUtility: "cut" },
    cameraRef: { current: camera },
    cameraState: { position: [0, 0, 2], target: [0, 0, 0] },
    hostRef: { current: { getBoundingClientRect: () => new DOMRect(0, 0, 100, 100) } },
    node: { surfaceId: "process/workpiece" },
    selection: { engagementSessionActive: true, ...row.selection },
    marqueeStartRef: { current: null },
    marqueeFinalizeOnceRef: { current: true },
    wasMarqueeDragRef: { current: false },
    instancesRef: { current: "instance" in row ? [{ id: row.instance, meshId: "cube", position: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1] }] : [] },
    meshesRef: { current: [{ id: "cube", kind: "box" }] },
    interactionDomainId: undefined,
    toLocalPoint: (event: { clientX: number; clientY: number }) => ({ x: event.clientX, y: event.clientY }),
    setMarqueeModifiers: idle,
    setMarqueePath: idle,
    gestureRecognizer: { down: () => (++presses > 1 && "pinch" in row && row.pinch ? { kind: "pinchBegin" } : pass()), move: pass },
    yieldToPinch: idle,
    beginHandleDrag: idle,
    beginRelocateDrag: idle,
    updateHandleDrag: idle,
    updateRelocateDrag: idle,
    publishWorldPresenceView: idle,
    dispatch: record,
    dispatchSettled: (action: string, args: Parameters<typeof record>[1]) => {
      record(action, args);
      return Promise.resolve();
    },
  };
  const frames: FrameRequestCallback[] = [];
  vi.stubGlobal("requestAnimationFrame", (callback: FrameRequestCallback) => frames.push(callback));
  const hook = renderHook(() => useActiveUtilityState({ core: core as unknown as Parameters<typeof useActiveUtilityState>[0]["core"] }));
  for (const [step, x, extra] of row.steps as [string, number, Record<string, unknown>][]) {
    await act(async () => {
      const pointer = { pointerId: 1, type: "pointerup", currentTarget: {}, clientX: x, clientY: 50, button: 0, ...extra } as unknown as Parameters<typeof hook.result.current.handlePointerMove>[0];
      if (step === "move") hook.result.current.handlePointerMove(pointer);
      else if (step === "down") hook.result.current.handlePointerDown(pointer);
      else if (step === "up") hook.result.current.releaseEngagement(pointer);
      else frames.shift()?.(0);
    });
    if (row.id === "another pointer cannot cancel the active press" && extra?.pointerId === 2) expect(events).toEqual([["worldPointerDown", -0.5, 0, ""]]);
  }
  expect(events).toEqual(row.events);
});

for (const row of [
  { id: "a drag axis wins over the working plane and every pointer event carries its revision and the pixel size", axis: [1, 0, 0], positions: [[-0.5, 0, 0], [0.5, 0, 0], [0.5, 0, 0]] },
  { id: "a pointer ray along the drag axis sends an empty position", axis: [0, 0, 1], positions: [[], [], []] },
]) it(row.id, async () => {
  const events: [string, number[], number, number][] = [];
  const release = Promise.withResolvers<void>();
  const camera = new OrthographicCamera(-1, 1, 1, -1, 0.1, 10);
  camera.position.z = 2;
  camera.updateMatrixWorld();
  const record = (action: string, args: { position: number[]; revision: number; unitsPerPixel: number }) => {
    expect(pointerMessage(args), JSON.stringify(args)).toBe(true);
    events.push([action, args.position.map(value => Number(value.toFixed(6))), args.revision, Number(args.unitsPerPixel.toFixed(6))]);
  };
  const idle = () => false;
  const pass = () => ({ kind: "single" });
  const core = {
    gestureOwner: {},
    activeUtility: "cut",
    interaction: { activeUtility: "cut" },
    cameraRef: { current: camera },
    cameraState: { position: [0, 0, 2], target: [0, 0, 0] },
    hostRef: { current: { getBoundingClientRect: () => new DOMRect(0, 0, 100, 100) } },
    node: { surfaceId: "cad/top" },
    selection: { engagementSessionActive: true, engagementDrag: true, engagementPlane: { origin: [0, 0, 1], xAxis: [1, 0, 0], yAxis: [0, 1, 0] } },
    engagementPreview: [{ kind: "pointer-axis", origin: [0, 0, 0], axis: row.axis, revision: 7 }],
    marqueeStartRef: { current: null },
    wasMarqueeDragRef: { current: false },
    instancesRef: { current: [] },
    meshesRef: { current: [] },
    gestureRecognizer: { down: pass, move: pass },
    beginHandleDrag: idle,
    beginRelocateDrag: idle,
    updateHandleDrag: idle,
    updateRelocateDrag: idle,
    publishWorldPresenceView: idle,
    dispatch: record,
    dispatchSettled: (action: string, args: Parameters<typeof record>[1]) => {
      record(action, args);
      return action === "worldPointerUp" ? release.promise : Promise.resolve();
    },
  };
  vi.stubGlobal("requestAnimationFrame", () => 0);
  const hook = renderHook(() => useActiveUtilityState({ core: core as unknown as Parameters<typeof useActiveUtilityState>[0]["core"] }));
  const pointer = (clientX: number) => ({ pointerId: 1, type: "pointerup", currentTarget: {}, clientX, clientY: 50, button: 0 }) as unknown as Parameters<typeof hook.result.current.handlePointerMove>[0];
  await act(async () => {
    hook.result.current.handlePointerDown(pointer(25));
    hook.result.current.handlePointerMove(pointer(75));
    hook.result.current.releaseEngagement(pointer(75));
  });
  const selected = vi.fn();
  const shortcut = runAfterGestureLanesV1(core.gestureOwner, async () => { selected(); });
  try {
    await Promise.resolve();
    expect(events).toEqual(["worldPointerDown", "worldPointerMove", "worldPointerUp"].map((action, at) => [action, row.positions[at], 7, 0.02]));
    expect(selected).not.toHaveBeenCalled();
  } finally {
    release.resolve();
  }
  await shortcut;
  expect(selected).toHaveBeenCalledTimes(1);
});

for (const row of cameras) it(`every pointer event carries the live camera, also after it moved without a setCamera: ${row.id}`, async () => {
  const sent: [string, { position: number[]; camera: ReturnType<typeof world3dPointerCamera> }][] = [];
  const camera = row.camera.projection === "orthographic" ? new OrthographicCamera(-1, 1, 1, -1, 0.1, 100) : new PerspectiveCamera(45, 1, 0.1, 100);
  const controls = { target: new Vector3() };
  const aim = (pose: typeof row.camera) => {
    camera.position.fromArray(pose.position);
    camera.up.fromArray(pose.up);
    controls.target.fromArray(pose.target);
    camera.lookAt(controls.target);
    camera.updateMatrixWorld(true);
  };
  const before = { position: [0, 0, 9], target: [0, 0, 0], up: [0, 1, 0], projection: row.camera.projection };
  aim(before);
  trackWorld3dCameraTarget(camera, controls);
  const idle = () => false;
  const pass = () => ({ kind: "single" });
  const record = (action: string, args: (typeof sent)[number][1]) => {
    expect(pointerMessage(args), JSON.stringify(args)).toBe(true);
    sent.push([action, args]);
  };
  const core = {
    gestureOwner: {},
    activeUtility: "cut",
    interaction: { activeUtility: "cut" },
    cameraRef: { current: camera },
    cameraState: { position: [7, 7, 7], target: [7, 7, 0] },
    hostRef: { current: { getBoundingClientRect: () => new DOMRect(0, 0, 100, 100) } },
    node: { surfaceId: "cad/top" },
    selection: { engagementSessionActive: true, engagementDrag: true },
    marqueeStartRef: { current: null },
    wasMarqueeDragRef: { current: false },
    instancesRef: { current: [] },
    meshesRef: { current: [] },
    gestureRecognizer: { down: pass, move: pass },
    beginHandleDrag: idle,
    beginRelocateDrag: idle,
    updateHandleDrag: idle,
    updateRelocateDrag: idle,
    publishWorldPresenceView: idle,
    dispatch: record,
    dispatchSettled: (action: string, args: (typeof sent)[number][1]) => {
      record(action, args);
      return Promise.resolve();
    },
  };
  vi.stubGlobal("requestAnimationFrame", () => 0);
  const hook = renderHook(() => useActiveUtilityState({ core: core as unknown as Parameters<typeof useActiveUtilityState>[0]["core"] }));
  const pointer = { pointerId: 1, type: "pointerup", currentTarget: {}, clientX: 50, clientY: 50, button: 0 } as unknown as Parameters<typeof hook.result.current.handlePointerMove>[0];
  await act(async () => {
    hook.result.current.handlePointerDown(pointer);
    aim(row.camera);
    hook.result.current.handlePointerMove(pointer);
    hook.result.current.releaseEngagement(pointer);
  });
  expect(sent.map(([action, args]) => [action, args.camera])).toEqual([["worldPointerDown", before], ["worldPointerMove", row.camera], ["worldPointerUp", row.camera]]);
  for (const [action, args] of sent) {
    const oracle = args.camera.projection === "orthographic" ? new OrthographicCamera(-1, 1, 1, -1, 0.1, 100) : new PerspectiveCamera(45, 1, 0.1, 100);
    oracle.position.fromArray(args.camera.position);
    oracle.up.fromArray(args.camera.up);
    oracle.lookAt(new Vector3().fromArray(args.camera.target));
    oracle.updateMatrixWorld(true);
    const ray = new Raycaster();
    ray.setFromCamera(new Vector2(0, 0), oracle);
    expect(ray.ray.intersectPlane(new Plane(new Vector3(0, 0, 1), 0), new Vector3())!.distanceTo(new Vector3().fromArray(args.position)), action).toBeLessThan(1e-6);
  }
});

it("a press a tool pick claims reaches no gesture", async () => {
  const events: string[] = [];
  const camera = new OrthographicCamera(-1, 1, 1, -1, 0.1, 10);
  camera.position.z = 2;
  camera.updateMatrixWorld();
  const pass = () => ({ kind: "single" });
  const idle = () => false;
  const core = {
    gestureOwner: {},
    activeUtility: "cut",
    interaction: { activeUtility: "cut" },
    cameraRef: { current: camera },
    cameraState: { position: [0, 0, 2], target: [0, 0, 0] },
    hostRef: { current: { getBoundingClientRect: () => new DOMRect(0, 0, 100, 100) } },
    node: { surfaceId: "cad/top" },
    selection: { engagementSessionActive: true },
    wasMarqueeDragRef: { current: true },
    instancesRef: { current: [] },
    meshesRef: { current: [] },
    gestureRecognizer: { down: pass, move: pass },
    beginHandleDrag: idle,
    dispatch: (action: string) => events.push(action),
    dispatchSettled: () => Promise.resolve(),
  };
  const hook = renderHook(() => useActiveUtilityState({ core: core as unknown as Parameters<typeof useActiveUtilityState>[0]["core"] }));
  await act(async () => hook.result.current.handlePointerDown({ pointerId: 1, currentTarget: {}, clientX: 50, clientY: 50, button: 0 } as unknown as Parameters<typeof hook.result.current.handlePointerDown>[0], () => true));
  expect(events).toEqual([]);
});

it("names the pointer ray as three.js casts it", () => {
  const camera = new PerspectiveCamera(45, 1, 0.1, 100);
  camera.position.set(3, -4, 5);
  camera.lookAt(0, 0, 0);
  camera.updateMatrixWorld();
  const ray = world3dPointerRay(70, 20, new DOMRect(10, 0, 100, 100), camera)!;
  const caster = new Raycaster();
  caster.setFromCamera(new Vector2(0.2, 0.6), camera);
  ray.rayOrigin.forEach((value, axis) => expect(value).toBeCloseTo(caster.ray.origin.getComponent(axis), 9));
  ray.rayDirection.forEach((value, axis) => expect(value).toBeCloseTo(caster.ray.direction.getComponent(axis), 9));
  expect(world3dPointerRay(70, 20, new DOMRect(0, 0, 0, 0), camera)).toBeNull();
});
