/** 🧱️ Merged world-3d chunks on three.js objects, no GPU: draw calls, chunk ranges, the bytes an edit, a tint or a hidden element writes, picking against three.js' own ray cast of the separate meshes, the box tree against brute force, the mesh slices and the section-aware marquee. Pinned by `🌐️World3dHost/🧪️tests/🧫️fixtures/🧱️merged-chunks.json`. */
import { act, createRoot, extend } from "@react-three/fiber";
import { createElement } from "react";
import * as three from "three";
import { describe, expect, it, vi } from "vitest";
import fixture from "../../🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/🧱️merged-chunks.json" with { type: "json" };
import { type MeshStyleKind, type MeshStylePalette } from "../../🧱️elements/🌐️World3dHost/🎨️mesh-render/🖌️mesh-style-palette/🟦️.ts";
import { buildMeshVisuals, type MeshVisuals } from "../../🧱️elements/🌐️World3dHost/🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import { resolveClickInstanceId, resolveMarqueeInstanceIds } from "../../🧱️elements/🌐️World3dHost/🎯️marquee-and-bridges/🟦️.tsx";
import { buildWorldBoxTree, queryWorldBoxTreeRay } from "../../🧱️elements/🌐️World3dHost/🧱️instance-layers/🌳️box-tree/🟦️.ts";
import { planWorldInstanceDraws } from "../../🧱️elements/🌐️World3dHost/🧱️instance-layers/🧩️instance-batches/🟦️.ts";
import { WorldMergedChunks, type WorldMergedElement, type WorldMergedLook } from "../../🧱️elements/🌐️World3dHost/🧱️instance-layers/🧱️merged-chunks/🟦️.ts";
import { applyWorld3dSectionClipping, World3dSectionCapStencils, world3dSectionPlane } from "../../🧱️elements/🌐️World3dHost/📏️modelling/🟦️.tsx";
import { WorldMergedLayer } from "../../🧱️elements/🌐️World3dHost/🧱️instance-layers/🧩️merged-layer/🟦️.tsx";
import { createWorldInstanceChromeStore } from "../../🧱️elements/🌐️World3dHost/🧱️instance-layers/🪟️instance-chrome-store/🟦️.ts";
import { useWorldMeshVisuals } from "../../🧱️elements/🌐️World3dHost/🧱️instance-layers/🟦️.tsx";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
extend(three as never);

const BOX = {
  normals: [] as number[],
  positions: [-0.5, -0.5, -0.5, 0.5, -0.5, -0.5, 0.5, 0.5, -0.5, -0.5, 0.5, -0.5, -0.5, -0.5, 0.5, 0.5, -0.5, 0.5, 0.5, 0.5, 0.5, -0.5, 0.5, 0.5],
  indices: [0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 1, 2, 6, 1, 6, 5, 2, 3, 7, 2, 7, 6, 3, 0, 4, 3, 4, 7],
  faceIds: [10, 10, 11, 11, 12, 12, 13, 13, 14, 14, 15, 15],
};

const PALETTE = Object.fromEntries(Object.entries({ disabled: "#444444", provisional: "#555555", celebrated: "#666666", selected: "#ff0000", highlighted: "#00ff00", hovered: "#0000ff", neutral: "#cccccc" }).map(([kind, meshColor]) => [kind, { meshColor, lineColor: "#111111", emissiveIntensity: 0, opacity: 1 }])) as unknown as MeshStylePalette;

const VISUALS = buildMeshVisuals({ id: "box", data: BOX });
const kinds = new Map<string, MeshStyleKind>();
const look = (showEdges = true): WorldMergedLook => ({ palette: PALETTE, showEdges, kindOf: (id) => kinds.get(id) ?? "neutral" });
const element = (index: number, extra: Partial<WorldMergedElement> = {}, visuals: MeshVisuals = VISUALS): WorldMergedElement => ({ id: `e${index}`, position: [(index % 100) * 2, Math.floor(index / 100) * 2, 0], scale: [1, 1, 1], visuals, disabled: false, flatShading: false, ...extra });
const documentOf = (size: number): WorldMergedElement[] => Array.from({ length: size }, (_unused, index) => element(index));
const NONE: ReadonlySet<string> = new Set();

function drawn(set: WorldMergedChunks, elements: readonly WorldMergedElement[], suppressed: ReadonlySet<string> = NONE, showEdges = true): WorldMergedChunks {
  set.setLook(look(showEdges));
  set.sync(elements, suppressed);
  while (set.fill(Infinity));
  return set;
}

const drawCalls = (set: WorldMergedChunks): number => set.root.children.filter((child) => child.visible).length;
const triangles = (set: WorldMergedChunks): number => set.meshes.reduce((sum, mesh) => sum + mesh.geometry.drawRange.count / 3, 0);
const attributes = (set: WorldMergedChunks) => [...set.meshes, ...set.outlines].flatMap((object) => [...Object.values((object as three.Mesh).geometry.attributes), (object as three.Mesh).geometry.index!] as three.BufferAttribute[]);
const uploaded = (set: WorldMergedChunks): number => attributes(set).reduce((sum, attribute) => sum + attribute.updateRanges.reduce((bytes, range) => bytes + range.count * attribute.array.BYTES_PER_ELEMENT, 0), 0);
const uploadsDone = (set: WorldMergedChunks) => attributes(set).forEach((attribute) => attribute.clearUpdateRanges());

describe("🧱️ world-3d merged chunks", () => {
  for (const expected of fixture.documents) {
    it(`draws ${expected.elements} distinct elements in ${expected.drawCalls} draw calls instead of ${expected.drawCallsUnmerged}`, () => {
      const set = drawn(new WorldMergedChunks(), documentOf(expected.elements));
      expect(set.meshes).toHaveLength(expected.chunks);
      expect(drawCalls(set)).toBe(expected.drawCalls);
      expect(triangles(set)).toBe(expected.elements * 12);
      expect(set.progress).toEqual({ drawn: expected.elements, total: expected.elements, outlined: expected.elements, outlinable: expected.elements });
      set.dispose();
    }, 120_000);
  }

  it("writes a large document in slices and drops what waits when the document is replaced", () => {
    const set = new WorldMergedChunks();
    set.setLook(look(false));
    set.sync(documentOf(4096), NONE);
    let time = 0;
    expect(set.fill(1, () => (time += 2))).toBe(true);
    const first = set.progress.drawn;
    expect(first).toBeGreaterThan(0);
    expect(first).toBeLessThanOrEqual(64);
    expect(triangles(set)).toBe(first * 12);
    set.sync(documentOf(128), NONE);
    let slices = 0;
    while (set.fill(time + 1, () => (time += 2))) slices += 1;
    expect(slices).toBeLessThanOrEqual(8);
    expect(set.progress).toMatchObject({ drawn: 128, total: 128 });
    expect(triangles(set)).toBe(128 * 12);
  });

  it("rewrites only the ranges of an edited element", () => {
    const elements = documentOf(2000);
    const set = drawn(new WorldMergedChunks(), elements);
    uploadsDone(set);
    const before = { ...set.stats };
    const chunk = set.meshes[0];
    drawn(set, elements.map((entry, index) => (index === 1234 ? element(1234, { position: [3, 4, 5] }) : entry)));
    expect(set.stats.geometry - before.geometry).toBe(fixture.edit.surfaceBytes);
    expect(set.stats.tint - before.tint).toBe(fixture.edit.tintBytes);
    expect(set.stats.edge - before.edge).toBe(fixture.edit.edgeBytes);
    expect(set.stats.index - before.index).toBe(fixture.edit.indexBytes);
    expect(uploaded(set)).toBe(fixture.edit.surfaceBytes + fixture.edit.tintBytes + fixture.edit.edgeBytes + fixture.edit.indexBytes);
    expect(set.meshes[0]).toBe(chunk);
    expect(triangles(set)).toBe(2000 * 12);
  });

  it("writes nothing when the same elements arrive again, as when only the selection or fit lane changed", () => {
    const set = drawn(new WorldMergedChunks(), documentOf(2000));
    uploadsDone(set);
    const before = { ...set.stats };
    drawn(set, documentOf(2000));
    set.paint();
    expect(set.stats).toEqual(before);
    expect(uploaded(set)).toBe(0);
  });

  it("tints hover and selection without touching geometry", () => {
    const set = drawn(new WorldMergedChunks(), documentOf(2000));
    uploadsDone(set);
    const before = { ...set.stats };
    const versions = () => set.meshes.map((mesh) => [mesh.geometry.getAttribute("position"), mesh.geometry.getAttribute("normal"), mesh.geometry.index].map((attribute) => (attribute as three.BufferAttribute).version));
    const held = versions();
    kinds.set("e7", "hovered").set("e900", "selected");
    set.paint(["e7", "e900"]);
    expect(set.stats).toEqual({ ...before, tint: before.tint + 2 * fixture.edit.tintBytes });
    expect(versions()).toEqual(held);
    expect(uploaded(set)).toBe(2 * fixture.edit.tintBytes);
    expect(set.outlinePositions(["e900"])).toHaveLength(24 * 3);
    kinds.clear();
    set.paint(["e7", "e900"]);
  });

  it("leaves an element drawn elsewhere out of the draw and keeps its range", () => {
    const elements = documentOf(600);
    const set = drawn(new WorldMergedChunks(), elements);
    const geometry = set.stats.geometry;
    drawn(set, elements, new Set(["e5"]));
    expect(triangles(set)).toBe(599 * 12);
    drawn(set, elements);
    expect(triangles(set)).toBe(600 * 12);
    expect(set.stats.geometry).toBe(geometry);
  });

  it("bakes the same vertices and picks the same element and triangle as three.js does on separate meshes", () => {
    const elements = [element(0), element(1, { position: [2, 0, 0], rotation: [0, 0, Math.sin(0.4), Math.cos(0.4)], scale: [1, 2, 0.5] }), element(2, { position: [4, 0, 0], scale: [-1, 1, 1] })];
    const set = drawn(new WorldMergedChunks(), elements);
    const oracles = elements.map((entry) => {
      const mesh = new three.Mesh(entry.visuals.geometry!, new three.MeshBasicMaterial({ side: three.DoubleSide }));
      mesh.position.fromArray(entry.position as number[]);
      mesh.quaternion.fromArray((entry.rotation ?? [0, 0, 0, 1]) as number[]);
      mesh.scale.fromArray(entry.scale as number[]);
      mesh.name = entry.id;
      mesh.updateMatrixWorld(true);
      return mesh;
    });
    const positions = set.meshes[0]!.geometry.getAttribute("position").array;
    const expected = new three.Vector3().fromArray(oracles[1]!.geometry.getAttribute("position").array, 0).applyMatrix4(oracles[1]!.matrixWorld);
    expect(Array.from({ length: positions.length / 3 }, (_unused, at) => new three.Vector3().fromArray(positions, at * 3)).some((point) => point.distanceTo(expected) < 1e-5)).toBe(true);
    set.root.updateMatrixWorld(true);
    for (const [index, entry] of elements.entries()) {
      for (const offset of [[0.11, 0.07], [-0.23, 0.31]]) {
        const raycaster = new three.Raycaster(new three.Vector3(entry.position[0]! + offset[0]!, offset[1]!, 10), new three.Vector3(0, 0, -1));
        const own = raycaster.intersectObject(set.root, true)[0];
        const reference = raycaster.intersectObjects(oracles, false)[0];
        expect(set.elementAt(own?.object, own?.instanceId), `element ${index}`).toBe(reference?.object.name);
        expect(own?.faceIndex).toBe(reference?.faceIndex);
        expect(own?.distance).toBeCloseTo(reference!.distance, 5);
      }
    }
  });

  it("finds what lies behind a section instead of the cut-away triangles", () => {
    const set = drawn(new WorldMergedChunks(), [element(0)]);
    (set.meshes[0]!.material as three.Material).clippingPlanes = [new three.Plane(new three.Vector3(0, 0, -1), 0)];
    const hit = new three.Raycaster(new three.Vector3(0.1, 0.2, 10), new three.Vector3(0, 0, -1)).intersectObject(set.root, true)[0]!;
    expect(hit.point.z).toBeCloseTo(-0.5);
    expect(BOX.faceIds[hit.faceIndex!]).toBe(10);
  });

  it("clips and caps the chunks, with stencil passes that draw the same ranges", () => {
    const set = drawn(new WorldMergedChunks(), documentOf(600));
    const root = new three.Group();
    root.userData = { world3dInstanceRoot: true };
    root.add(set.root);
    const plane = world3dSectionPlane(fixture.section.section as never);
    expect(applyWorld3dSectionClipping(root, [plane])).toBeGreaterThan(0);
    expect((set.meshes[0]!.material as three.Material).clippingPlanes).toEqual([plane]);
    const stencils = new World3dSectionCapStencils(plane);
    stencils.sync(root);
    expect(set.meshes[0]!.children.map((pass) => (pass as three.Mesh).geometry)).toEqual([set.meshes[0]!.geometry, set.meshes[0]!.geometry]);
    stencils.dispose();
  });

  it("splits by material and render state and keeps source triangle numbers", () => {
    const glassy = buildMeshVisuals({ id: "pane", data: { ...BOX, colors: Array.from({ length: 8 }, (_unused, at) => [1, 1, 1, at < 4 ? 0.3 : 1]).flat() } });
    const set = drawn(new WorldMergedChunks(), [element(0, {}, glassy), element(1, { disabled: true }), element(2)]);
    expect(set.meshes).toHaveLength(4);
    const blended = set.meshes.filter((mesh) => (mesh.material as three.Material).transparent);
    expect(blended).toHaveLength(1);
    expect(blended[0]!.castShadow).toBe(false);
    set.root.updateMatrixWorld(true);
    const hit = new three.Raycaster(new three.Vector3(0.1, 0.2, -10), new three.Vector3(0, 0, 1)).intersectObject(set.root, true)[0]!;
    expect(BOX.faceIds[hit.faceIndex!]).toBe(10);
  });

  it("drops parts too small to see, never a selected or hovered one", () => {
    const elements = [element(0), element(1, { position: [2, 0, 0], scale: [0.001, 0.001, 0.001] }), element(2, { position: [4, 0, 0], scale: [0.001, 0.001, 0.001] })];
    const set = drawn(new WorldMergedChunks(), elements);
    const camera = new three.PerspectiveCamera(50, 1, 0.1, 10_000);
    camera.position.set(0, 0, 100);
    expect(set.cull(camera, 800, new Set(["e2"]))).toBe(true);
    expect(triangles(set)).toBe(24);
    camera.position.set(2, 0, 0.01);
    camera.near = 0.001;
    set.cull(camera, 800, new Set(["e2"]));
    expect(triangles(set)).toBe(36);
  });

  it("finds exactly the boxes brute force finds", () => {
    let seed = 7;
    const random = () => (seed = (seed * 48271) % 2147483647) / 2147483647;
    const boxes: number[] = [];
    for (let item = 0; item < 500; item += 1) {
      const centre = [random() * 100, random() * 100, random() * 20];
      boxes.push(...centre.map((value) => value - 1), ...centre.map((value) => value + 1));
    }
    const tree = buildWorldBoxTree(boxes, Array.from({ length: 500 }, (_unused, item) => item));
    for (let run = 0; run < 50; run += 1) {
      const origin = new three.Vector3(random() * 100, random() * 100, 50), direction = new three.Vector3(random() - 0.5, random() - 0.5, -1).normalize();
      const found = new Set<number>();
      queryWorldBoxTreeRay(tree, boxes, origin.toArray(), direction.toArray(), (item) => found.add(item), 0);
      const ray = new three.Ray(origin, direction);
      const brute = Array.from({ length: 500 }, (_unused, item) => item).filter((item) => ray.intersectsBox(new three.Box3(new three.Vector3().fromArray(boxes, item * 6), new three.Vector3().fromArray(boxes, item * 6 + 3))));
      expect([...found].sort((a, b) => a - b)).toEqual(brute);
    }
  });

  it("plans merged, instanced and separate draws", () => {
    const plan = planWorldInstanceDraws(fixture.plan.instances, { structural: (instance) => fixture.plan.structural.includes(instance.id), transient: (instance) => fixture.plan.transient.includes(instance.id), bakeable: () => true }, fixture.plan.threshold, fixture.plan.instancing);
    const ids = (indexes: readonly number[]) => indexes.map((index) => fixture.plan.instances[index]!.id);
    expect(ids(plan.merged)).toEqual(fixture.plan.merged);
    expect([...plan.suppressed]).toEqual(fixture.plan.suppressed);
    expect(plan.batches.map((batch) => ids(batch.indexes))).toEqual(fixture.plan.instanced);
    expect(ids(plan.detailed)).toEqual(fixture.plan.detailed);
  });

  it("selects nothing the section has cut away", () => {
    const camera = new three.OrthographicCamera(-10, 10, 10, -10, 0.1, 100);
    camera.position.set(0, 0, 10);
    camera.updateMatrixWorld(true);
    const rect = { width: 200, height: 200 } as DOMRect;
    const instances = fixture.section.elements.map(({ id, x }) => ({ id, meshId: "box", position: [x, 0, 0] as [number, number, number] }));
    const meshes = [{ id: "box", data: BOX }];
    const section = fixture.section.section as never;
    for (const { name, from, to, coverage, hits } of fixture.section.rectangles) {
      expect(resolveMarqueeInstanceIds(instances, meshes, [{ x: from[0]!, y: from[1]! }, { x: to[0]!, y: to[1]! }], rect, camera, "rectangle", coverage as "full", section), name).toEqual(hits);
      expect(resolveMarqueeInstanceIds(instances, meshes, [{ x: from[0]!, y: from[1]! }, { x: to[0]!, y: from[1]! }, { x: to[0]!, y: to[1]! }, { x: from[0]!, y: to[1]! }], rect, camera, "lasso", coverage as "full", section), `lasso ${name}`).toEqual(hits);
    }
    expect(resolveClickInstanceId(instances, meshes, { x: 140, y: 100 }, rect, camera, section)).toBeNull();
    expect(resolveClickInstanceId(instances, meshes, { x: 140, y: 100 }, rect, camera)).toBe("cut");
  });
});

const canvas = () => ({ style: {}, width: 1, height: 1, addEventListener() {}, removeEventListener() {} }) as unknown as HTMLCanvasElement;
async function mount() {
  const element = canvas();
  const gl = { render() {}, setSize() {}, setPixelRatio() {}, domElement: element, shadowMap: {}, xr: { addEventListener() {}, removeEventListener() {} } };
  const root = createRoot(element);
  await root.configure({ gl: gl as never, frameloop: "never", size: { width: 800, height: 600, top: 0, left: 0 } });
  return root;
}

describe("🧱️ world-3d merged layer and mesh slices", () => {
  it("picks face ids in place, tints from the chrome and ignores a lane that moves no element", async () => {
    const instances = documentOf(1000).map((entry) => ({ id: entry.id, meshId: "box", position: entry.position as [number, number, number], disabled: entry.id === "e999" }));
    const meshVisuals = new Map([["box", VISUALS]]), meshDataById = new Map([["box", BOX]]);
    const chrome = createWorldInstanceChromeStore();
    const picks: unknown[] = [];
    const root = await mount();
    let store!: ReturnType<typeof root.render>;
    const render = (indexes: readonly number[]) => act(async () => {
      store = root.render(createElement(WorldMergedLayer, { indexes, suppressed: new Set<string>(), instances, meshVisuals, meshDataById, palette: PALETTE, chrome, celebrating: NONE, targets: { mesh: true, face: true, edge: false, vertex: false } as never, pickEnabled: true, showEdges: true, onStatus: () => {}, onInstancePointerDown: () => {}, onInstancePointerMove: () => {}, onWorldPick: (args) => picks.push(args), onComponentHover: () => {}, mergeMode: () => "replace" }));
    });
    const indexes = instances.map((_instance, index) => index);
    await render(indexes);
    while (await act(async () => store.getState().advance(16)), meshesOf(store.getState().scene).reduce((sum, mesh) => sum + mesh.geometry.drawRange.count, 0) < 1000 * 36);
    const scene = store.getState().scene;
    const meshes = meshesOf(scene);
    scene.updateMatrixWorld(true);
    const target = instances[777]!;
    const hit = new three.Raycaster(new three.Vector3(target.position[0] + 0.1, target.position[1] + 0.2, 10), new three.Vector3(0, 0, -1)).intersectObjects(meshes, false)[0]!;
    let node: three.Object3D & { __r3f?: { handlers: { onClick?: (event: unknown) => void } } } = hit.object;
    while (!node.__r3f?.handlers.onClick) node = node.parent!;
    await act(async () => node.__r3f!.handlers.onClick!({ object: hit.object, instanceId: hit.instanceId, faceIndex: hit.faceIndex, shiftKey: false, ctrlKey: false, metaKey: false, stopPropagation() {} }));
    expect(picks).toEqual([{ granularity: "face", id: 11, merge: "replace", objectId: "e777" }]);

    const versions = () => meshes.map((mesh) => (mesh.geometry.getAttribute("position") as three.BufferAttribute).version);
    const tint = () => meshes.map((mesh) => (mesh.geometry.getAttribute("world3dTint") as three.BufferAttribute).version);
    const held = versions(), tinted = tint();
    await render([...indexes]);
    expect(versions()).toEqual(held);
    expect(tint()).toEqual(tinted);
    await act(async () => chrome.setSnapshot({ selectedIds: new Set(["e777"]), previewInstanceIds: null, hoveredId: null, hoveredIds: null, hoveredKindId: null }));
    expect(versions()).toEqual(held);
    expect(tint()).not.toEqual(tinted);
    const camera = store.getState().camera as three.PerspectiveCamera;
    const cull = vi.spyOn(WorldMergedChunks.prototype, "cull");
    const worldJoin = vi.spyOn(camera.matrixWorld.elements, "join");
    const projectionJoin = vi.spyOn(camera.projectionMatrix.elements, "join");
    try {
      await act(async () => store.getState().advance(32));
      expect(cull).toHaveBeenCalledTimes(1);
      await act(async () => store.getState().advance(48));
      expect(cull).toHaveBeenCalledTimes(1);
      camera.position.z += 1;
      await act(async () => store.getState().advance(64));
      expect(cull).toHaveBeenCalledTimes(2);
      camera.zoom *= 1.1;
      camera.updateProjectionMatrix();
      await act(async () => store.getState().advance(80));
      expect(cull).toHaveBeenCalledTimes(3);
      await act(async () => store.getState().setSize(1600, 1200));
      await act(async () => store.getState().advance(96));
      expect(cull).toHaveBeenCalledTimes(4);
      await act(async () => chrome.setSnapshot({ selectedIds: new Set(["e777", "e999"]), previewInstanceIds: null, hoveredId: null, hoveredIds: null, hoveredKindId: null }));
      await act(async () => store.getState().advance(112));
      expect(cull).toHaveBeenCalledTimes(5);
      expect(cull.mock.lastCall?.[2].has("e999")).toBe(true);
      await act(async () => chrome.setSnapshot({ selectedIds: new Set(["e777"]), previewInstanceIds: null, hoveredId: null, hoveredIds: null, hoveredKindId: null }));
      await act(async () => store.getState().advance(128));
      expect(cull).toHaveBeenCalledTimes(6);
      expect(cull.mock.lastCall?.[2].has("e999")).toBe(false);
      expect(worldJoin).not.toHaveBeenCalled();
      expect(projectionJoin).not.toHaveBeenCalled();
    } finally {
      worldJoin.mockRestore();
      projectionJoin.mockRestore();
      cull.mockRestore();
      await act(async () => root.unmount());
    }
  }, 60_000);

  it("builds the visuals of a large document in slices and only the edited one afterwards", async () => {
    const records = Array.from({ length: 2000 }, (_unused, index) => ({ id: `m${index}`, data: BOX }));
    const sizes: number[] = [];
    let latest!: ReadonlyMap<string, MeshVisuals>;
    function Probe({ meshes }: { readonly meshes: typeof records }) {
      latest = useWorldMeshVisuals(meshes);
      sizes.push(latest.size);
      return null;
    }
    let time = 0;
    const clock = vi.spyOn(performance, "now").mockImplementation(() => (time += 0.05));
    const root = await mount();
    await act(async () => void root.render(createElement(Probe, { meshes: records })));
    expect(sizes[0]).toBeLessThan(records.length);
    await vi.waitFor(async () => {
      await act(async () => void (await new Promise((resolve) => setTimeout(resolve, 5))));
      expect(latest.size).toBe(records.length);
    });
    const held = latest.get("m3");
    await act(async () => void root.render(createElement(Probe, { meshes: records.map((record, index) => (index === 9 ? { ...record } : record)) })));
    expect(latest.get("m3")).toBe(held);
    expect(latest.size).toBe(records.length);
    clock.mockRestore();
    await act(async () => root.unmount());
  }, 60_000);
});

function meshesOf(scene: three.Object3D): three.Mesh[] {
  const found: three.Mesh[] = [];
  scene.traverse((object) => {
    if ((object as three.Mesh).isMesh) found.push(object as three.Mesh);
  });
  return found;
}
