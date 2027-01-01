import rootRayCases from "./root-ray-cases.json";
import { describe, expect, it, vi } from "vitest";
import { Box3, BoxGeometry, BufferGeometry, Float32BufferAttribute, InstancedMesh, Matrix4, Mesh, MeshBasicMaterial, Object3D, OrthographicCamera, Ray, Raycaster, Vector3 } from "three";
import { act, cleanup, renderHook } from "@testing-library/react";
import fixture from "./🔣️.json";
import { worldInstancedRaycast } from "../🟦️.ts";
import { buildWorldSurfaceIndexV1, raycastWorldSurfaceIndexV1, raycastWorldTrianglesV1, worldAffineLocalRayV1, worldRayMeetsBoundsV1, worldSurfaceIndexV1 } from "../🍰️sliced-index/🟦️.ts";
import { raycastSurfaceHit } from "../../../📐️working-plane/🧱️surface/🟦️.ts";
import { worldMarkerSurfaceHitV1 } from "../../../🧱️instance-layers/🌪️vortex-markers/🧲️surface-drag/🟦️.ts";
import { useWorldSurfaceBrush } from "../../../🖌️surface-brush/🪝️use-surface-brush.tsx";

describe("instanced surface raycast", () => {
  it("agrees with Three on the hit instance", () => {
    const mesh = new InstancedMesh(new BoxGeometry(), new MeshBasicMaterial(), 2);
    mesh.setMatrixAt(0, new Matrix4());
    mesh.setMatrixAt(1, new Matrix4().makeTranslation(3, 0, 0));
    mesh.updateMatrixWorld();
    for (const [index, origin] of fixture.origins.entries()) {
      const ray = new Raycaster(new Vector3(...origin as [number, number, number]), new Vector3(0, 0, -1));
      mesh.raycast = InstancedMesh.prototype.raycast;
      const native = ray.intersectObject(mesh).map(hit => hit.instanceId);
      mesh.raycast = worldInstancedRaycast;
      const actual = ray.intersectObject(mesh).map(hit => hit.instanceId);
      expect(actual).toEqual(native);
      expect([...new Set(actual)]).toEqual(fixture.expected[index]);
    }
  });
});

it.each([false, true])("resumes the newest brush hover after leave while a previous dispatch settles (reject: %s)", async (reject) => {
  const frames = new Map<number, FrameRequestCallback>();
  let next = 0;
  vi.stubGlobal("requestAnimationFrame", (callback: FrameRequestCallback) => { frames.set(++next, callback); return next; });
  vi.stubGlobal("cancelAnimationFrame", (id: number) => frames.delete(id));
  const geometry = new BufferGeometry().setAttribute("position", new Float32BufferAttribute([-2, -2, 0, 2, -2, 0, 0, 2, 0], 3));
  const mesh = new Mesh(geometry, new MeshBasicMaterial());
  const root = new Object3D();
  root.userData.world3dInstanceRoot = true;
  root.userData.world3dInstanceId = "face";
  root.add(mesh);
  await worldMarkerSurfaceHitV1(root, { origin: new Vector3(0, 0, 2), direction: new Vector3(0, 0, -1) }, null).ready();
  const camera = new OrthographicCamera(-1, 1, 1, -1, 0.1, 10);
  camera.position.z = 2;
  camera.updateMatrixWorld();
  const held = Promise.withResolvers<void>();
  const actions: string[] = [];
  const host = document.createElement("div");
  host.getBoundingClientRect = () => new DOMRect(0, 0, 100, 100);
  const hook = renderHook(() => useWorldSurfaceBrush({ active: true, hostRef: { current: host }, cameraRef: { current: camera }, surfaces: () => ({ root, cut: null }), dispatch: (action) => { actions.push(action); return action === "worldSurfaceHover" && actions.filter(value => value === action).length === 1 ? held.promise : undefined; } }));
  const move = (clientX: number) => hook.result.current.move({ pointerId: 1, clientX, clientY: 50, button: 0, buttons: 0, target: host, currentTarget: host });
  const frame = () => { const [id, callback] = [...frames][0]!; frames.delete(id); callback(0); };
  try {
    await act(async () => { move(45); frame(); });
    expect(actions).toEqual(["worldSurfaceHover"]);
    await act(async () => { hook.result.current.leave(); move(55); frame(); });
    await act(async () => { if (reject) held.reject(new Error("old hover")); else held.resolve(); await held.promise.catch(() => {}); });
    expect(frames.size).toBe(1);
    expect(hook.result.current.refusal).toBeNull();
    await act(async () => { frame(); });
    expect(actions).toEqual(["worldSurfaceHover", "worldSurfaceLeave", "worldSurfaceHover"]);
  } finally { hook.unmount(); cleanup(); vi.unstubAllGlobals(); geometry.dispose(); }
});

describe("surface ray in instance coordinates", () => {
  it("skips a cold fallback when a completed root excludes the ray", () => {
    vi.useFakeTimers();
    let clock = 0, reads = 0;
    vi.spyOn(performance, "now").mockImplementation(() => clock += 3);
    try {
      const positions = new Proxy(Array.from({ length: 100000 }, () => [0, 0, 0, 2, 0, 0, 0, 2, 0]).flat(), { get(target, key, receiver) { if (typeof key === "string" && /^\d+$/.test(key)) reads++; return Reflect.get(target, key, receiver); } });
      const data = { positions, indices: [], normals: [] };
      const state = () => worldSurfaceIndexV1(data, 0, () => ({ positions, indices: null }));
      state();
      for (let turn = 0; turn < 256 && !state().root && vi.getTimerCount() > 0; turn++) {
        vi.advanceTimersToNextTimer();
      }
      expect(state().root).not.toBeNull();
      expect(state().index).toBeNull();
      reads = 0;
      expect(raycastSurfaceHit({ origin: new Vector3(3, 0.5, 2), direction: new Vector3(0, 0, -1) }, [{ id: "face" }], [{ id: "face", data }], null)).toBeNull();
      expect(reads).toBe(0);
      expect(raycastSurfaceHit({ origin: new Vector3(0.5, 0.5, 2), direction: new Vector3(0, 0, -1) }, [{ id: "face" }], [{ id: "face", data }], null)?.distance).toBe(2);
    } finally { vi.restoreAllMocks(); vi.useRealTimers(); }
  });
  it("publishes a conservative root only after every triangle is bounded", () => {
    const positions = Array.from({ length: 4100 }, () => [0, 0, 0, 2, 0, 0, 0, 2, 0]).flat();
    let root: Float64Array | undefined;
    const build = buildWorldSurfaceIndexV1({ positions, indices: null }, value => { root = value; });
    expect(build.next().done).toBe(false);
    expect(root).toBeUndefined();
    while (!root) expect(build.next().done).toBe(false);
    const box = new Box3(new Vector3(0, 0, 0), new Vector3(2, 2, 0));
    for (const { name, origin, direction, limit, hit } of rootRayCases) {
      const start = new Vector3().fromArray(origin);
      const heading = new Vector3().fromArray(direction);
      const ray = { origin: start.toArray(), direction: heading.toArray() };
      const intersection = new Ray(start, heading).intersectBox(box, new Vector3());
      expect(intersection !== null && (limit === null || start.distanceTo(intersection) <= limit), name).toBe(hit);
      expect(worldRayMeetsBoundsV1(root, ray, limit ?? Infinity), name).toBe(hit);
    }
  });
  it("agrees with Three under nonuniform and reflected affine transforms", () => {
    const triangles = { positions: [0, 0, 0, 2, 0, 0, 0, 2, 0], indices: null };
    for (const scale of [new Vector3(2, 3, 4), new Vector3(-2, 3, 4)]) {
      const matrix = new Matrix4().makeScale(scale.x, scale.y, scale.z).setPosition(5, 6, 7);
      const origin = new Vector3(5 + scale.x * 0.25, 6 + scale.y * 0.25, 19);
      const direction = new Vector3(0, 0, -1);
      const ray = { origin: origin.toArray() as [number, number, number], direction: direction.toArray() as [number, number, number] };
      const local = worldAffineLocalRayV1(matrix.elements, ray)!;
      const expected = new Ray(origin, direction).intersectTriangle(new Vector3(0, 0, 0).applyMatrix4(matrix), new Vector3(2, 0, 0).applyMatrix4(matrix), new Vector3(0, 2, 0).applyMatrix4(matrix), false, new Vector3());
      expect(expected).not.toBeNull();
      const distance = expected!.distanceTo(origin);
      const build = buildWorldSurfaceIndexV1(triangles);
      let step = build.next();
      while (!step.done) step = build.next();
      expect(raycastWorldTrianglesV1(triangles, local)?.distance).toBeCloseTo(distance);
      expect(raycastWorldSurfaceIndexV1(step.value, local)?.distance).toBeCloseTo(distance);
      expect(raycastWorldTrianglesV1(triangles, local, () => false)).toBeNull();
      const boundary = { origin: [0, 0.25, 3] as const, direction: [0, 0, -1] as const };
      expect(raycastWorldSurfaceIndexV1(step.value, boundary)).toEqual(raycastWorldTrianglesV1(triangles, boundary));
      expect(raycastWorldSurfaceIndexV1(step.value, boundary)?.distance).toBe(3);
    }
    expect(worldAffineLocalRayV1(new Matrix4().makeScale(0, 1, 1).elements, { origin: [0, 0, 1], direction: [0, 0, -1] })).toBeNull();
    const projective = new Matrix4();
    projective.elements[3] = 1;
    expect(worldAffineLocalRayV1(projective.elements, { origin: [0, 0, 1], direction: [0, 0, -1] })).toBeNull();
  });
});
