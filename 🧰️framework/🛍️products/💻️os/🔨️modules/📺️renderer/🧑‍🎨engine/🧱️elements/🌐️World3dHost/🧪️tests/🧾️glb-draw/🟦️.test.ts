/** 🧾️ Checks GLB child draw hooks against Three's concrete object types. */
import { afterEach, expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { BufferGeometry, Float32BufferAttribute, Group, InstancedMesh, Line, LineBasicMaterial, Mesh, MeshBasicMaterial, Points, PointsMaterial } from "three";
import { observeGlbDrawV1 } from "../../🧩️glb-surface/🧾️draw/🟦️.ts";
import fixture from "./cases.json";
import { watchWorldGlbDrawV1, hasWorldGlbDrawV1, subscribeWorldGlbDrawV1, retireWorldDrawV1, readWorldDrawSourceV1, recordWorldDraw } from "../../🧱️instance-layers/🧾️draw-receipts/🟦️.ts";

const geometryWithPositions = () => new BufferGeometry().setAttribute("position", new Float32BufferAttribute(fixture.position, 3));

function renderCallback(node: Mesh | Line | Points, group: { start: number; count: number } | null = null) {
  node.onAfterRender.call(node, {} as never, {} as never, {} as never, node.geometry, node.material as MeshBasicMaterial, group as never);
}

const closeSurfaces: Array<() => void> = [];
afterEach(() => {
  for (const close of closeSurfaces.splice(0)) close();
});
function createDrawSurface(revision: string) {
  const { window } = new JSDOM("<section data-meshes-json><canvas></canvas></section>");
  closeSurfaces.push(() => window.close());
  const surface = window.document.querySelector<HTMLElement>("section")!;
  surface.dataset.worldGeometryRevision = revision;
  return { canvas: surface.querySelector("canvas")!, surface };
}


test("renderable GLB children preserve their hooks and release the exact observation", () => {
  const root = new Group();
  const nodes = fixture.nodes.map(row => row.kind === "mesh" ? new Mesh(geometryWithPositions(), new MeshBasicMaterial()) : row.kind === "line" ? new Line(geometryWithPositions(), new LineBasicMaterial()) : row.kind === "points" ? new Points(geometryWithPositions(), new PointsMaterial()) : new Group());
  root.add(...nodes);
  const original: number[] = [], reported: number[] = [];
  nodes.forEach((node, index) => { node.onAfterRender = function () { expect(this).toBe(node); original.push(index); }; });
  const originals = nodes.map(node => node.onAfterRender);
  const stop = observeGlbDrawV1(root, function () { reported.push(nodes.indexOf(this)); });
  for (const node of nodes) {
    if (node instanceof Group) node.onAfterRender.call(node, {} as never, {} as never, {} as never, {} as never, {} as never, null);
    else renderCallback(node);
  }
  expect(original).toEqual([0, 1, 2, 3]);
  expect(reported).toEqual(fixture.nodes.flatMap((row, i) => row.drawn ? [i] : []));
  const retiredCallback = nodes[0]!.onAfterRender;
  const changed = () => {};
  nodes[0]!.onAfterRender = changed;
  stop(); stop();
  retiredCallback.call(nodes[0]!, {} as never, {} as never, {} as never, {} as never, {} as never, null);
  expect(nodes[0]!.onAfterRender).toBe(changed);
  expect(nodes[1]!.onAfterRender).toBe(originals[1]);
  nodes[1]!.onAfterRender.call(nodes[1]!, {} as never, {} as never, {} as never, {} as never, {} as never, null);
  expect(reported).toEqual([0, 1, 2]);
});


test("GLB draw diagnostics require the current revision and retain the source with its instance", async () => {
  const { canvas, surface } = createDrawSurface("2");
  const read = () => readWorldDrawSourceV1(canvas, surface, "2", "instance", "mesh");
  const record = (revision: string, current: boolean, source: string) => recordWorldDraw(canvas, surface, revision, current, "id", "instance", "mesh", 3, source);
  record("1", true, "old.glb");
  record("2", false, "stale.glb");
  await Promise.resolve();
  expect(read()).toBeUndefined();
  record("2", true, "live.glb");
  await Promise.resolve();
  expect(read()).toEqual({ revision: "2", instance: "instance", mesh: "mesh", source: "live.glb" });
  expect(readWorldDrawSourceV1(canvas, surface, "1", "instance", "mesh")).toBeUndefined();
  const other = createDrawSurface("2").surface;
  expect(readWorldDrawSourceV1(canvas, other, "2", "instance", "mesh")).toBeUndefined();
  surface.dataset.worldGeometryRevision = "3";
  record("3", true, "superseded.glb");
  surface.dataset.worldGeometryRevision = "4";
  await Promise.resolve();
  expect(read()).toBeUndefined();
});


test("ordered GLB and inline draws keep each exact source until its own replacement or revision", async () => {
  const { canvas, surface } = createDrawSurface("7");
  const draw = (instance: string, mesh: string, source?: string) => recordWorldDraw(canvas, surface, "7", true, instance, instance, mesh, 3, source);
  const root = new Group();
  const first = new Mesh(geometryWithPositions(), new MeshBasicMaterial());
  const second = new Mesh(geometryWithPositions(), new MeshBasicMaterial());
  root.add(first, second);
  const stop = observeGlbDrawV1(root, function () { if (this === first) draw("a", "mesh-a", "a.glb"); else draw("b", "mesh-b", "b.glb"); });
  renderCallback(first); renderCallback(second); draw("inline", "raw");
  await Promise.resolve();
  expect(readWorldDrawSourceV1(canvas, surface, "7", "a", "mesh-a")?.source).toBe("a.glb");
  expect(readWorldDrawSourceV1(canvas, surface, "7", "b", "mesh-b")?.source).toBe("b.glb");
  expect(readWorldDrawSourceV1(canvas, surface, "7", "a", "mesh-b")).toBeUndefined();
  draw("a", "mesh-a");
  await Promise.resolve();
  expect(readWorldDrawSourceV1(canvas, surface, "7", "a", "mesh-a")).toBeUndefined();
  expect(readWorldDrawSourceV1(canvas, surface, "7", "b", "mesh-b")?.source).toBe("b.glb");
  draw("b", "mesh-new", "new.glb");
  await Promise.resolve();
  expect(readWorldDrawSourceV1(canvas, surface, "7", "b", "mesh-b")).toBeUndefined();
  expect(readWorldDrawSourceV1(canvas, surface, "7", "b", "mesh-new")?.source).toBe("new.glb");
  surface.dataset.worldGeometryRevision = "8";
  expect(readWorldDrawSourceV1(canvas, surface, "7", "b", "mesh-b")).toBeUndefined();
  stop();
});


test("bounded receipts evict oldest and reject oversized replacements", async () => {
  const { canvas, surface } = createDrawSurface("1");
  for (let i = 0; i <= fixture.maxSources; i++) recordWorldDraw(canvas, surface, "1", true, String(i), String(i), "mesh", 3, `${i}.glb`);
  await Promise.resolve();
  expect(readWorldDrawSourceV1(canvas, surface, "1", "0", "mesh")).toBeUndefined();
  expect(readWorldDrawSourceV1(canvas, surface, "1", String(fixture.maxSources), "mesh")?.source).toBe(`${fixture.maxSources}.glb`);
  recordWorldDraw(canvas, surface, "1", true, String(fixture.maxSources), String(fixture.maxSources), "mesh", 3, "x".repeat(fixture.maxSourceBytes));
  await Promise.resolve();
  expect(readWorldDrawSourceV1(canvas, surface, "1", String(fixture.maxSources), "mesh")).toBeUndefined();
});

for (const law of fixture.submission) test("committed GLB draw handles " + law.name, () => {
  const shape = geometryWithPositions();
  shape.setDrawRange(law.range[0]!, law.range[1]!);
  if (law.index) shape.setIndex(law.index);
  const material = new MeshBasicMaterial();
  material.colorWrite = law.colorWrite ?? true;
  material.visible = law.visible ?? true;
  const object = law.instanceCount === undefined ? new Mesh(shape, material) : new InstancedMesh(shape, material, law.instanceCount);
  let previous = 0, reported = 0;
  object.onAfterRender = () => { previous++; };
  const dispose = observeGlbDrawV1(object, () => { reported++; });
  renderCallback(object, law.group ? { start: law.group[0]!, count: law.group[1]! } : null);
  dispose();
  shape.dispose();
  material.dispose();
  expect(previous).toBe(1);
  expect(reported).toBe(law.observed ? 1 : 0);
});

test("a canvas moved during a render batch cannot publish receipts for its previous surface", async () => {
  const {revision, stale, current, instance, mesh} = fixture.surfaceOwnership;
  const { window } = new JSDOM("<section data-meshes-json></section><section data-meshes-json></section>");
  try {
    const canvas = window.document.createElement("canvas");
    const [first, second] = [...window.document.querySelectorAll<HTMLElement>("section")];
    first!.dataset.worldGeometryRevision = revision;
    second!.dataset.worldGeometryRevision = revision;
    first!.append(canvas);
    recordWorldDraw(canvas, first!, revision, true, instance, instance, mesh, 3, current);
    await Promise.resolve();
    expect(readWorldDrawSourceV1(canvas, first!, revision, instance, mesh)?.source).toBe(current);
    recordWorldDraw(canvas, first!, revision, true, instance, instance, mesh, 3, stale);
    second!.append(canvas);
    await Promise.resolve();
    expect(canvas.dataset.worldGeometryDrawn).toBeUndefined();
    first!.append(canvas);
    expect(readWorldDrawSourceV1(canvas, first!, revision, instance, mesh)).toBeUndefined();
    second!.append(canvas);
    recordWorldDraw(canvas, second!, revision, true, instance, instance, mesh, 3, current);
    await Promise.resolve();
    expect(readWorldDrawSourceV1(canvas, second!, revision, instance, mesh)?.source).toBe(current);
    first!.append(canvas);
    expect(readWorldDrawSourceV1(canvas, second!, revision, instance, mesh)).toBeUndefined();
  } finally { window.close(); }
});

test("an oversized replacement mesh identity retires the instance's earlier source receipt", async () => {
  const {revision, stale, current, instance, mesh} = fixture.surfaceOwnership;
  const { canvas, surface } = createDrawSurface(revision);
  recordWorldDraw(canvas, surface, revision, true, instance, instance, mesh, 3, stale);
  await Promise.resolve();
  expect(readWorldDrawSourceV1(canvas, surface, revision, instance, mesh)?.source).toBe(stale);
  recordWorldDraw(canvas, surface, revision, true, instance, instance, mesh.repeat(fixture.maxSourceBytes), 3, current);
  await Promise.resolve();
  expect(readWorldDrawSourceV1(canvas, surface, revision, instance, mesh)).toBeUndefined();
});


test("a draw exposes committed revision only to its matching scoped lookup", async () => {
  const { canvas, surface } = createDrawSurface("9");
  const [committed, stale] = fixture.committedRevisions;
  recordWorldDraw(canvas, surface, "9", true, "i", "i", "m", 3, "mesh.glb");
  await Promise.resolve();
  expect(readWorldDrawSourceV1(canvas, surface, "9", "i", "m", committed)).toBeUndefined();
  recordWorldDraw(canvas, surface, "9", true, "i", "i", "m", 3, "mesh.glb", committed);
  await Promise.resolve();
  expect(readWorldDrawSourceV1(canvas, surface, "9", "i", "m", stale)).toBeUndefined();
  expect(readWorldDrawSourceV1(canvas, surface, "9", "i", "m", committed)?.committedRevision).toBe(committed);
  recordWorldDraw(canvas, surface, "9", true, "i", "i", "m", 3, "mesh.glb");
  await Promise.resolve();
  expect(readWorldDrawSourceV1(canvas, surface, "9", "i", "m", committed)).toBeUndefined();
  const invalid = "g".repeat(64);
  recordWorldDraw(canvas, surface, "9", true, "i", "i", "m", 3, "mesh.glb", invalid);
  await Promise.resolve();
  expect(readWorldDrawSourceV1(canvas, surface, "9", "i", "m", invalid)).toBeUndefined();
});

test("opening readiness requires an external draw from the exact live canvas and survives diagnostic eviction", async () => {
  const { revision, instance, mesh } = fixture.surfaceOwnership;
  const { canvas, surface } = createDrawSurface(revision);
  const sameRevisionElsewhere = createDrawSurface(revision);
  let notifications = 0;
  let otherNotifications = 0;
  const stop = subscribeWorldGlbDrawV1(canvas, () => { notifications++; });
  const stopElsewhere = subscribeWorldGlbDrawV1(sameRevisionElsewhere.canvas, () => { otherNotifications++; });
  const ready = () => hasWorldGlbDrawV1(canvas, surface, revision);
  try {
    recordWorldDraw(canvas, surface, revision, true, instance, instance, mesh, 3);
    await Promise.resolve();
    expect(ready()).toBe(false);
    expect(notifications).toBe(0);
    recordWorldDraw(canvas, surface, revision, true, instance, instance, mesh, 3, "x".repeat(fixture.maxSourceBytes));
    expect(ready()).toBe(false);
    await Promise.resolve();
    expect(ready()).toBe(true);
    expect(readWorldDrawSourceV1(canvas, surface, revision, instance, mesh)).toBeUndefined();
    expect(hasWorldGlbDrawV1(canvas, sameRevisionElsewhere.surface, revision)).toBe(false);
    expect(hasWorldGlbDrawV1(sameRevisionElsewhere.canvas, sameRevisionElsewhere.surface, revision)).toBe(false);
    expect([notifications, otherNotifications]).toEqual([1, 0]);

    recordWorldDraw(canvas, surface, revision, true, instance, instance, mesh, 3, "model.glb");
    await Promise.resolve();
    expect(notifications).toBe(1);
    retireWorldDrawV1(canvas);
    expect(ready()).toBe(false);
    recordWorldDraw(canvas, surface, revision, true, instance, instance, mesh, 3, "model.glb");
    retireWorldDrawV1(canvas);
    await Promise.resolve();
    expect(ready()).toBe(false);
    expect(notifications).toBe(1);

    recordWorldDraw(canvas, surface, revision, true, instance, instance, mesh, 3, "model.glb");
    await Promise.resolve();
    expect(ready()).toBe(true);
    expect(notifications).toBe(2);

    surface.dataset.worldGeometryRevision = String(Number(revision) + 1);
    expect(ready()).toBe(false);
  } finally { stop(); stopElsewhere(); }
});

test("an exact GLB draw watch is one-shot and survives oversized source diagnostics", async () => {
  const { revision, instance, mesh } = fixture.surfaceOwnership;
  const [committedRevision, staleCommitted] = fixture.committedRevisions;
  const { canvas, surface } = createDrawSurface(revision);
  const target = { surface, revision, instance, mesh, source: "x".repeat(fixture.maxSourceBytes), committedRevision };
  let hits = 0, abandoned = 0;
  const scan = (source = target.source, committed = target.committedRevision, renderedInstance = target.instance, repeated = false) =>
    recordWorldDraw(canvas, surface, revision, true, instance, renderedInstance, mesh, 3, source, committed, repeated);
  scan();
  await Promise.resolve();
  const first = watchWorldGlbDrawV1(canvas, target, () => { abandoned++; });
  scan();
  const witnessed: unknown[] = [];
  const stop = watchWorldGlbDrawV1(canvas, target, receipt => { hits++; witnessed.push(receipt); });
  first();
  await Promise.resolve();
  expect([abandoned, hits]).toEqual([0, 0]);

  scan("wrong.glb");
  scan(target.source, staleCommitted);
  scan(target.source, committedRevision, "other-instance");
  scan();
  scan("superseded-in-frame.glb");
  await Promise.resolve();
  expect(hits).toBe(0);
  scan(target.source, committedRevision, target.instance, true);
  scan(target.source, committedRevision, target.instance, true);
  expect(hits).toBe(0);
  await Promise.resolve();
  expect(hits).toBe(1);
  expect(witnessed).toEqual([{ revision, instance, mesh, source: target.source, committedRevision, vertices: 3 }]);
  expect(readWorldDrawSourceV1(canvas, surface, revision, instance, mesh)?.source).toBe("superseded-in-frame.glb");
  scan();
  await Promise.resolve();
  expect(hits).toBe(1);
  stop();

  watchWorldGlbDrawV1(canvas, target, () => { abandoned++; });
  scan();
  retireWorldDrawV1(canvas);
  await Promise.resolve();
  expect(abandoned).toBe(0);

  scan();
  await Promise.resolve();
  const next = String(Number(revision) + 1);
  surface.dataset.worldGeometryRevision = next;
  watchWorldGlbDrawV1(canvas, { ...target, revision: next }, () => { hits++; });
  expect(readWorldDrawSourceV1(canvas, surface, revision, instance, mesh)).toBeUndefined();
  recordWorldDraw(canvas, surface, next, true, instance, instance, mesh, 3, target.source, committedRevision);
  await Promise.resolve();
  expect(hits).toBe(2);
});
