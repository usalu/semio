import { expect, test } from "bun:test";
import { BoxGeometry, BufferAttribute, InstancedMesh, Mesh, MeshBasicMaterial, PerspectiveCamera, PlaneGeometry, Raycaster, SkinnedMesh, Vector2, Vector3 } from "three";
import { bindWorldStaticSurfacePickV1, createWorldStaticSurfacePickerV1 } from "../../🧱️instance-layers/🧊️instance-node/👷️surface-pick-binding.ts";
import type { WorldSurfacePreparationOwnerV1, WorldSurfacePreparationLeaseV1 } from "../../🎨️mesh-render/🌲️surface-raycast/👷️preparation/🟦️.ts";
import { createWorldPickGateV1, type WorldPickSurfaceV1 } from "../../🛑️pick-gate/🟦️.ts";
import fixture from "./static-binding.json";

function thresholdMesh(mesh = new Mesh(new BoxGeometry())) {
  const indices = new Uint32Array(fixture.triangles * 3);
  for (let at = 0; at < indices.length; at += 3) indices.set([0, 1, 2], at);
  mesh.geometry.setIndex(Array.from(indices));
  mesh.geometry.computeBoundingSphere();
  return mesh;
}

function mounted(mesh = new Mesh(new BoxGeometry())) {
  thresholdMesh(mesh);
  let snapshot: ReturnType<WorldSurfacePreparationLeaseV1["snapshot"]> = { generation: 0, state: "pending", progress: 0 };
  let registration: WorldPickSurfaceV1 | undefined;
  let queued = 0, rays = 0, released = 0, retired = 0;
  let resolve: () => void = () => {};
  const owner: WorldSurfacePreparationOwnerV1 = {
    acquire: () => ({
      snapshot: () => snapshot,
      subscribe: () => () => {},
      invalidate: () => { retired++; snapshot = { generation: snapshot.generation + 1, state: "pending", progress: 0 }; },
      prepare: () => { queued++; return new Promise<void>(done => { resolve = done; }); },
      raycast: () => { rays++; return snapshot.state === "ready"; },
      release: () => { released++; },
    }),
    dispose() {},
  };
  const binding = bindWorldStaticSurfacePickV1(mesh, { register(entry) { registration = entry; return () => { registration = undefined; }; } }, owner)!;
  return {
    mesh, binding, entry: () => registration!,
    counts: () => ({ queued, rays, released, retired }),
    progress: (progress: number) => { snapshot = { ...snapshot, progress }; },
    ready: () => { snapshot = { ...snapshot, state: "ready", progress: 1 }; resolve(); },
    fail: () => { snapshot = { ...snapshot, state: "failed" }; resolve(); },
  };
}

test("a mounted static mesh prepares only on demand and releases its registration", async () => {
  const sample = mounted();
  expect(sample.entry().snapshot().state).toBe("idle");
  expect(sample.entry().snapshot().bounds?.containsPoint(sample.mesh.geometry.boundingSphere!.center)).toBe(true);
  sample.entry().start();
  sample.entry().start();
  expect(sample.counts().queued).toBe(1);
  expect(sample.entry().snapshot().state).toBe("pending");
  sample.ready();
  await Promise.resolve();
  expect(sample.entry().snapshot().state).toBe("ready");
  expect(sample.binding.raycast(new Raycaster(), [])).toBe(true);
  expect(sample.counts().rays).toBe(1);
  sample.binding.dispose();
  sample.binding.dispose();
  expect(sample.entry()).toBeUndefined();
  expect(sample.counts().released).toBe(1);
  sample.mesh.geometry.dispose();
});

for (const mutation of fixture.mutations) test(`a ${mutation} change retires the prepared answer before hit dispatch`, () => {
  const sample = mounted();
  sample.entry().start();
  sample.ready();
  const geometry = sample.mesh.geometry;
  if (mutation === "position") geometry.getAttribute("position").needsUpdate = true;
  if (mutation === "index") geometry.index!.needsUpdate = true;
  if (mutation === "group") geometry.addGroup(0, 3, 0);
  if (mutation === "range") geometry.setDrawRange(0, 3);
  if (mutation === "morph") geometry.morphAttributes.position = [geometry.getAttribute("position").clone()];
  if (mutation === "skin") sample.mesh.getVertexPosition = SkinnedMesh.prototype.getVertexPosition;
  const updated = sample.entry().snapshot();
  expect(updated).toMatchObject({ state: "failed", fallback: true, current: true });
  expect(sample.counts().retired).toBe(1);
  expect(sample.binding.raycast(new Raycaster(), [])).toBe(false);
  expect(sample.counts().rays).toBe(0);
  sample.binding.dispose();
  geometry.dispose();
});

test("a refused preparation delegates the surface to its existing exact raycast", async () => {
  const sample = mounted();
  sample.entry().start();
  sample.fail();
  await Promise.resolve();
  expect(sample.entry().snapshot()).toMatchObject({ state: "failed", current: true, fallback: true });
  expect(sample.binding.raycast(new Raycaster(), [])).toBe(false);
  sample.binding.dispose();
  sample.mesh.geometry.dispose();
});

for (const kind of fixture.delegatedKinds) test(`a ${kind} surface delegates to its own picker`, () => {
  const shape = new BoxGeometry();
  const material = new MeshBasicMaterial();
  const mesh = kind === "instanced" ? new InstancedMesh(shape, material, 1)
    : kind === "skinned" ? new SkinnedMesh(shape, material)
    : new Mesh(shape, material);
  if (kind === "morphed") shape.morphAttributes.position = [shape.getAttribute("position").clone()];
  const sample = mounted(mesh);
  expect(sample.binding === null).toBe(true);
  expect(sample.entry()).toBeUndefined();
  expect(sample.counts().queued).toBe(0);
  shape.dispose();
  material.dispose();
});

test("surface preparation shares one admission slot within a canvas", () => {
  function canvas() {
    const surfaces: WorldPickSurfaceV1[] = [];
    return { surfaces, register(entry: WorldPickSurfaceV1) {
      surfaces.push(entry);
      return () => { surfaces.splice(surfaces.indexOf(entry), 1); };
    } };
  }
  const first = canvas(), second = canvas();
  const meshes = fixture.canvasSlots.map(() => thresholdMesh());
  const bindings = meshes.map((mesh, i) => bindWorldStaticSurfacePickV1(mesh, i === 2 ? second : first));
  try {
    const surfaces = [...first.surfaces, ...second.surfaces];
    expect(surfaces.length).toBe(3);
    for (const surface of surfaces) surface.start();
    expect<string[]>(surfaces.map(surface => surface.snapshot().state)).toEqual(fixture.canvasSlots);
  } finally {
    for (const binding of bindings) binding?.dispose();
    for (const mesh of meshes) mesh.geometry.dispose();
  }
  expect(first.surfaces.length + second.surfaces.length).toBe(0);
});

test("cached bounds cannot exclude a surface edited before registration", () => {
  const mesh = new Mesh(new BoxGeometry());
  mesh.geometry.computeBoundingBox();
  const position = mesh.geometry.getAttribute("position");
  position.setX(0, 100);
  position.needsUpdate = true;
  const sample = mounted(mesh);
  try {
    expect(sample.entry().snapshot().bounds === null).toBe(true);
  } finally {
    sample.binding.dispose();
    mesh.geometry.dispose();
  }
});

test("a threshold-sized surface settles through the real worker and recasts only hover", async () => {
  const { grid, size, cameraZ, canvasSize, pointer, sharedEdge } = fixture.readyHover;
  const geometry = new PlaneGeometry(size, size, grid, grid);
  geometry.computeBoundingBox();
  const material = new MeshBasicMaterial();
  const mesh = new Mesh(geometry, material);
  const gate = createWorldPickGateV1();
  const camera = new PerspectiveCamera(50, 1, 0.1, 100);
  camera.position.z = cameraZ;
  camera.updateMatrixWorld(true);
  gate.bindView(camera, () => ({ left: 0, top: 0, width: canvasSize, height: canvasSize }));
  const event = { clientX: pointer[0], clientY: pointer[1], buttons: 0, pointerId: 7 } as unknown as MouseEvent;
  gate.bindR3fPoint(event, pointer[0]!, pointer[1]!, canvasSize, canvasSize, camera, () => ({ camera, width: canvasSize, height: canvasSize }));
  const binding = bindWorldStaticSurfacePickV1(mesh, gate);
  expect(Boolean(binding)).toBe(true);
  let stop = () => {};
  try {
    const hover = new Promise<MouseEvent>((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error("Surface hover did not settle")), 8000);
      stop = () => clearTimeout(timer);
      gate.bindRecast(resolve);
    });
    expect(gate.allow("onPointerMove", event)).toBe(false);
    expect(await hover).toBe(event);
    expect(gate.allow("onPointerMove", event)).toBe(true);
    for (const [[x, y], count] of [[pointer, 1], [sharedEdge, 2]] as const) {
      const raycaster = new Raycaster();
      raycaster.setFromCamera(new Vector2(x! / canvasSize * 2 - 1, 1 - y! / canvasSize * 2), camera);
      const direct = raycaster.intersectObject(mesh);
      const nearest = direct[0]!;
      const closestFaces = direct.filter(hit => Math.abs(hit.distance - nearest.distance) < 1e-10).map(hit => hit.faceIndex);
      expect(closestFaces.length).toBe(count);
      const accelerated: ReturnType<Raycaster["intersectObject"]> = [];
      expect(binding!.raycast(raycaster, accelerated)).toBe(true);
      expect(closestFaces).toContain(accelerated[0]?.faceIndex);
      expect(accelerated[0]?.distance).toBeCloseTo(nearest.distance, 8);
      expect(accelerated[0]?.point.distanceTo(nearest.point)).toBeCloseTo(0, 8);
    }
  } finally {
    stop();
    binding?.dispose();
    geometry.dispose();
    material.dispose();
  }
}, 10_000);

test("cancelling published preparation progress exposes the exact fallback immediately", async () => {
  const sample = mounted();
  const surface = sample.entry();
  try {
    surface.start();
    sample.progress(fixture.cancelAt);
    expect(surface.snapshot()).toMatchObject({ state: "pending", progress: fixture.cancelAt });
    surface.cancel!();
    expect(surface.snapshot()).toMatchObject({ state: "failed", fallback: true });
    expect(sample.counts().retired).toBe(1);
    sample.ready();
    await Promise.resolve();
    surface.start();
    expect(sample.counts().queued).toBe(1);
    expect(sample.binding.raycast(new Raycaster(), [])).toBe(false);
  } finally {
    sample.binding.dispose();
    sample.mesh.geometry.dispose();
  }
});

test("an idle binding answers a proven miss without preparing or calling its fallback", () => {
  const sample = mounted();
  sample.mesh.geometry.computeBoundingBox();
  try {
    for (const { origin, direction, handled } of fixture.idleRays) {
      const ray = new Raycaster(new Vector3().fromArray(origin), new Vector3().fromArray(direction));
      const hits: ReturnType<Raycaster["intersectObject"]> = [];
      expect(sample.binding.raycast(ray, hits)).toBe(handled);
      expect(hits.length).toBe(0);
    }
    expect(sample.counts()).toMatchObject({ queued: 0, rays: 0 });
  } finally {
    sample.binding.dispose();
    sample.mesh.geometry.dispose();
  }
});

test("the render callback retires old meshes and preserves the exact fallback", () => {
  const mesh = thresholdMesh();
  const next = new Mesh(new BoxGeometry());
  const surfaces = new Set<WorldPickSurfaceV1>();
  const gate = { register(surface: WorldPickSurfaceV1) {
    surfaces.add(surface);
    return () => { surfaces.delete(surface); };
  } };
  const picker = createWorldStaticSurfacePickerV1(gate, mesh.geometry);
  try {
    picker.onSurfaceMesh(mesh);
    picker.onSurfaceMesh(mesh);
    expect(surfaces.size).toBe(1);
    picker.onSurfaceMesh(next);
    expect(surfaces.size).toBe(0);
    const raycaster = new Raycaster(new Vector3(0, 0, 3), new Vector3(0, 0, -1));
    const direct = raycaster.intersectObject(next);
    const fallback: ReturnType<Raycaster["intersectObject"]> = [];
    picker.raycast.call(next, raycaster, fallback);
    expect(fallback.map(hit => [hit.faceIndex, hit.distance])).toEqual(direct.map(hit => [hit.faceIndex, hit.distance]));
    picker.onSurfaceMesh(mesh);
    picker.onSurfaceMesh(null);
    expect(surfaces.size).toBe(0);
  } finally {
    picker.onSurfaceMesh(null);
    mesh.geometry.dispose();
    next.geometry.dispose();
  }
});

for (const attribute of fixture.precisionAttributes) test(`a higher precision ${attribute} attribute keeps its native picker`, () => {
  const mesh = new Mesh(new BoxGeometry());
  const source = mesh.geometry.getAttribute(attribute);
  mesh.geometry.setAttribute(attribute, new BufferAttribute(new Float64Array(source.array), source.itemSize));
  const sample = mounted(mesh);
  try {
    expect(sample.binding === null).toBe(true);
    expect(sample.entry()).toBeUndefined();
  } finally {
    sample.binding?.dispose();
    mesh.geometry.dispose();
  }
});
