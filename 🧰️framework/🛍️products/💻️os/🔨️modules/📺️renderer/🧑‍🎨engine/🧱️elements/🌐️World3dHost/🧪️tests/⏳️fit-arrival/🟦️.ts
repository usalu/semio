/** ⏳️ Laws of the auto-fit while shapes arrive, on the neutral fit-arrival fixture, with Three's Box3 as the oracle of the framed box. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Box3, BufferGeometry, Float32BufferAttribute, Group, Mesh, OrthographicCamera, PerspectiveCamera, Vector3 } from "three";
import { renderHook } from "@testing-library/react";
import { frameWorldProjectionPose, worldProjectionDefaults, worldSceneContentBounds } from "@semio-tech/framework/infinite/world/r3f";
import { describe, expect, it } from "vitest";
import { WORLD_AUTO_FIT_PATIENCE_MS, WORLD_AUTO_FIT_UNFITTED_V1, worldAutoFitAppliedV1, worldAutoFitBoundsV1, worldAutoFitDueV1, worldAutoFitWholeV1, worldShapedContentBoundsV1 } from "../../⏳️fit-arrival/🟦️.ts";
import { fitCameraFromBounds, parseCameraState, world3dAutoFitKey, world3dBoundsRadius, world3dFramingInstances, type WorldInstanceRecord, type WorldMeshRecord, type WorldParsedCameraState } from "../../🔭️scene-schema/🟦️.ts";
import { useWorldPaintAndProjection } from "../../🔀️paint-and-projection/🟦️.ts";

const fixture = JSON.parse(readFileSync(resolve(import.meta.dirname, "../../🧫️fixtures/⏳️fit-arrival.json"), "utf8")) as {
  patienceMs: number;
  cube: number[];
  instances: WorldInstanceRecord[];
  bounds: Record<string, number[][]>;
  cases: { name: string; steps: { at: number; key?: string; meshes: string[]; userMoved?: boolean; phase: "partial" | "whole" | null; bounds?: string }[] }[];
};
const delivered = (ids: readonly string[]): WorldMeshRecord[] => ids.map((id) => ({ id, data: { positions: fixture.cube, normals: [], indices: [] } }));

function threeBounds(instances: readonly WorldInstanceRecord[]): number[][] {
  const geometry = new BufferGeometry().setAttribute("position", new Float32BufferAttribute(fixture.cube, 3));
  const group = new Group();
  for (const instance of instances) {
    const mesh = new Mesh(geometry);
    mesh.position.fromArray(instance.position!);
    group.add(mesh);
  }
  const box = new Box3().setFromObject(group);
  return [box.min.toArray(), box.max.toArray()];
}

describe("⏳️ the auto-fit waits for the shapes of the document", () => {
  it("states the patience of the fixture", () => expect(WORLD_AUTO_FIT_PATIENCE_MS).toBe(fixture.patienceMs));

  for (const entry of fixture.cases) it(entry.name, () => {
    let memory = WORLD_AUTO_FIT_UNFITTED_V1;
    for (const step of entry.steps) {
      const meshes = delivered(step.meshes);
      const key = step.key ?? "1:seed";
      const due = worldAutoFitDueV1(memory, key, step.userMoved === true, () => worldAutoFitWholeV1(fixture.instances, meshes), step.at);
      memory = due.phase ? worldAutoFitAppliedV1(due.memory, key, due.phase) : due.memory;
      expect(due.phase, `at ${step.at}`).toBe(step.phase);
      if (!step.bounds) continue;
      const bounds = worldAutoFitBoundsV1(fixture.instances, meshes);
      expect(bounds).toEqual(fixture.bounds[step.bounds]);
      expect(bounds).toEqual(threeBounds(fixture.instances.filter((instance) => step.meshes.includes(instance.meshId!))));
    }
  });

  it("counts a GLB as arrived once its corners are recorded and content as arrived once its data is there", () => {
    const instances: WorldInstanceRecord[] = [{ id: "a", meshId: "glb" }, { id: "b", meshId: "paged" }];
    const meshes: WorldMeshRecord[] = [{ id: "glb", url: "a.glb" }, { id: "paged", content: "hash" }];
    const corners = new Map([["a.glb", [[0, 0, 0], [2, 2, 2]] as const]]);
    expect(worldAutoFitWholeV1(instances, meshes, new Map())).toBe(false);
    expect(worldAutoFitWholeV1(instances, meshes, corners)).toBe(false);
    expect(worldAutoFitWholeV1(instances, [meshes[0]!, ...delivered(["paged"])], corners)).toBe(true);
    expect(worldAutoFitBoundsV1(instances, meshes, corners)).toEqual([[0, 0, 0], [2, 2, 2]]);
  });

  it("does not wait for an instance that names no mesh, and leaves its size to the drawn scene", () => {
    expect(worldAutoFitWholeV1([{ id: "marker" }], [])).toBe(true);
    expect(worldAutoFitBoundsV1([{ id: "marker" }], [])).toBeNull();
  });
});

type FirstVisit = { viewport: [number, number]; seedCamera: object; bounds: [number[], number[]]; instances: WorldInstanceRecord[]; portions: number[]; projections: ("threePoint" | "orthographic")[]; publishers: ("bounds" | "noBounds")[] };
const visit = (fixture as unknown as { firstVisit: FirstVisit }).firstVisit;

/** 🚶️ Walks the publishes of a first visit through the host's own rules, in the order one commit runs them: the projection content frame in the layout pass, then the auto-fit on the next frame. */
function firstVisit(projection: "threePoint" | "orthographic", publisher: "bounds" | "noBounds", movedAt: number | null) {
  const [width, height] = visit.viewport;
  const seed = parseCameraState(JSON.stringify({ ...visit.seedCamera, projection: worldProjectionDefaults(projection) }));
  let camera: WorldParsedCameraState = seed;
  let memory = WORLD_AUTO_FIT_UNFITTED_V1;
  let viewportOwned = false;
  let framed: WorldParsedCameraState | null = null;
  let userMoved = false;
  const publishes = [{ count: 0, extent: false }, { count: 0, extent: true }, ...visit.portions.map((count) => ({ count, extent: true }))];
  for (const [step, publish] of publishes.entries()) {
    if (step === movedAt) {
      userMoved = true;
      viewportOwned = true;
      framed = camera = { ...camera, position: [camera.position[0] + 7, camera.position[1], camera.position[2]] };
    }
    const instances = visit.instances.slice(0, publish.count);
    const meshes = delivered(instances.map((instance) => instance.meshId!));
    const bounds = publish.extent && publisher === "bounds" ? visit.bounds : null;
    const fit = { enabled: true, revision: 1 };
    const noop = () => {};
    const core = { hostRef: { current: null }, activeUtility: "select", adoptViewportCamera: noop, autoFitBounds: bounds, cameraNavigating: false, cameraState: camera, dispatch: noop, dispatchWorldCameraDebounced: noop, externalPendingProjectionSpec: null, fit, instances, noteUserMovedCamera: noop, pendingProjectionSpecRef: { current: null }, projectionContentFrameSeededRef: { current: viewportOwned }, projectionFramePending: false, retainViewport: noop, retainedPendingProjectionSpecRef: { current: null }, sceneCameraAttachJson: "seed", selection: {}, userMovedFitRevision: userMoved ? 1 : null, viewportOwned };
    const hook = renderHook(() => useWorldPaintAndProjection(core as never));
    const host = hook.result.current;
    hook.unmount();
    const content = worldSceneContentBounds(world3dFramingInstances(instances), []);
    if (host.fitProjectionContent && content) {
      camera = { ...camera, ...frameWorldProjectionPose(host.worldProjectionSpec, content, { viewportWidth: width, viewportHeight: height }) };
      viewportOwned = true;
    }
    const whole = bounds !== null || (publish.extent && publish.count === visit.instances.length);
    const shapes = publish.extent ? visit.instances.slice(0, publish.count) : [];
    const key = world3dAutoFitKey(1, "seed", bounds);
    const due = worldAutoFitDueV1(memory, key, host.autoFitUserMoved, () => whole && worldAutoFitWholeV1(shapes, meshes), step * 100);
    memory = due.memory;
    if (!due.phase) continue;
    const extent = bounds ?? worldAutoFitBoundsV1(shapes, meshes);
    if (!extent) continue;
    const [minimum, maximum] = extent;
    const center = [0, 1, 2].map((axis) => (minimum[axis]! + maximum[axis]!) / 2) as [number, number, number];
    camera = { ...camera, ...fitCameraFromBounds(center, world3dBoundsRadius(minimum, maximum), host.fitFramesCamera ? { ...camera, projectionFrame: "preserveCamera" } : camera, 1.25, width / height, { width, height }) };
    memory = worldAutoFitAppliedV1(memory, key, due.phase);
  }
  return { camera, framed };
}

function visibleCorners(camera: WorldParsedCameraState): number {
  const [width, height] = visit.viewport;
  const rig = camera.projection === "orthographic" ? new OrthographicCamera(-width / 2, width / 2, height / 2, -height / 2, 0.01, 100_000) : new PerspectiveCamera(camera.fov, width / height, 0.01, 100_000);
  rig.zoom = camera.projection === "orthographic" ? camera.zoom : 1;
  rig.up.fromArray(camera.up ?? [0, 0, 1]);
  rig.position.fromArray(camera.position);
  rig.lookAt(new Vector3().fromArray(camera.target));
  rig.updateMatrixWorld(true);
  rig.updateProjectionMatrix();
  const [minimum, maximum] = visit.bounds;
  return [0, 1, 2, 3, 4, 5, 6, 7].filter((corner) => {
    const point = new Vector3(...([0, 1, 2].map((axis) => ((corner >> axis) & 1 ? maximum : minimum)[axis]!) as [number, number, number])).project(rig);
    return Math.abs(point.x) <= 1 && Math.abs(point.y) <= 1 && Math.abs(point.z) <= 1;
  }).length;
}

describe("🚶️ a first visit ends on the whole model", () => {
  for (const projection of visit.projections) for (const publisher of visit.publishers) {
    it(`shows every corner of the example that replaced the empty document (${projection}, ${publisher})`, () => {
      expect(visibleCorners(firstVisit(projection, publisher, null).camera)).toBe(8);
    });

    it(`keeps a camera the user moved while the shapes arrived (${projection}, ${publisher})`, () => {
      const { camera, framed } = firstVisit(projection, publisher, 1);
      expect(camera).toEqual(framed);
    });
  }
});

describe("📐️ a projection pane frames the shapes, not the point they are placed at", () => {
  const baked: WorldInstanceRecord[] = ["a", "b"].map((id) => ({ id, meshId: id, position: [0, 0, 0] }) as WorldInstanceRecord);
  const shifted = (id: string, by: number): WorldMeshRecord => ({ id, data: { positions: fixture.cube.map((value, at) => value + (at % 3 === 0 ? by : 0)), normals: [], indices: [] } });
  const meshes = [shifted("a", 0), shifted("b", 20)];

  it("spans baked geometry like Three does", () => {
    const box = new Box3();
    for (const mesh of meshes) box.union(new Box3().setFromBufferAttribute(new Float32BufferAttribute(mesh.data!.positions, 3)));
    const framed = worldShapedContentBoundsV1(worldSceneContentBounds(baked), baked, meshes)!;
    expect(framed.center).toEqual(box.getCenter(new Vector3()).toArray());
    expect(framed.halfExtent[0]).toBeCloseTo(box.getSize(new Vector3()).x / 2, 6);
  });

  it("keeps the box of the places where the shapes are placed apart or not here yet", () => {
    const apart = baked.map((instance, at) => ({ ...instance, position: [at * 9, 0, 0] as [number, number, number] }));
    expect(worldShapedContentBoundsV1(worldSceneContentBounds(apart), apart, meshes)).toEqual(worldSceneContentBounds(apart));
    expect(worldShapedContentBoundsV1(worldSceneContentBounds(baked), baked, [])).toEqual(worldSceneContentBounds(baked));
  });
});
