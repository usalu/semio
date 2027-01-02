import { expect, test } from "bun:test";
import { BufferAttribute, BufferGeometry, Float32BufferAttribute, Mesh, MeshBasicMaterial } from "three";
import { SurfaceByteBudget, SurfacePreparationOwner } from "./surface-preparation-owner.ts";

function mesh() { const geometry = new BufferGeometry(); geometry.setAttribute("position", new Float32BufferAttribute([0,0,0,1,0,0,0,1,0],3)); geometry.addGroup(0,3,0); return new Mesh(geometry,new MeshBasicMaterial()); }
const tick = () => Promise.resolve();
const config = (revision: () => number) => ({ poseRevision: revision, consumerRevision: revision, chunk: 1, maximumBytes: 1024, timeoutMs: 1000 });

test("one admitted owner, exact lease cancellation and retirement", async () => {
  const owner = new SurfacePreparationOwner(), source = mesh(); let revision = 1, resume!: () => void;
  const held = new Promise<void>(resolve => { resume = resolve; });
  const first = owner.prepare({ id: "A", revision: 1 }, source, { ...config(() => revision), yieldStep: () => held });
  await expect(owner.prepare({ id: "B", revision: 1 }, source, { ...config(() => revision), yieldStep: tick })).rejects.toThrow("busy");
  expect(owner.cancel({ id: "B", revision: 1 })).toBe(false);
  expect(owner.cancel({ id: "A", revision: 1 })).toBe(true);
  await expect(first).rejects.toMatchObject({ name: "AbortError" });
  resume();
  const ready = await owner.prepare({ id: "A", revision: 2 }, source, { ...config(() => revision), yieldStep: tick });
  expect(ready.cast({origin:[0.2,0.2,2],direction:[0,0,-1],sides:[2],near:0,far:10})).not.toBeNull();
  owner.dispose(); expect(() => ready.cast({origin:[0.2,0.2,2],direction:[0,0,-1],sides:[2],near:0,far:10})).toThrow();
  await expect(owner.prepare({ id: "A", revision: 3 }, source, { ...config(() => revision), yieldStep: tick })).rejects.toThrow("disposed");
  source.geometry.dispose(); source.material.dispose();
});

test("timeout, consumer change and source disposal refuse publication", async () => {
  const source = mesh();
  for (const mode of ["timeout", "revision", "disposed"]) {
    const owner = new SurfacePreparationOwner(); let revision = 1;
    const promise = owner.prepare({ id: mode, revision: 1 }, source, { ...config(() => revision), timeoutMs: mode === "timeout" ? 5 : 1000, yieldStep: mode === "timeout" ? () => new Promise(() => {}) : async () => { if (mode === "revision") revision++; else source.geometry.dispose(); } });
    await expect(promise).rejects.toThrow();
    owner.dispose();
  }
  source.geometry.dispose(); source.material.dispose();
});

test("bounded owner publishes progress and rejects excessive budgets", async () => {
  const owner = new SurfacePreparationOwner(), source = mesh();
  const seen: string[] = [];
  const ready = await owner.prepare({ id: "progress", revision: 1 }, source, { ...config(() => 1), yieldStep: tick, progress: (phase, done, total) => seen.push(`${phase}:${done}/${total}`) });
  expect(seen).toEqual(["sampling:1/3", "sampling:2/3", "sampling:3/3", "building:0/1", "building:1/1"]);
  expect(owner.cancel({ id: "progress", revision: 1 })).toBe(true);
  expect(() => ready.cast({origin:[0.2,0.2,2],direction:[0,0,-1],sides:[2],near:0,far:10})).toThrow();
  await expect(owner.prepare({ id: "oversized", revision: 1 }, source, { ...config(() => 1), chunk: 4097, yieldStep: tick })).rejects.toThrow("budget");
  await expect(owner.prepare({ id: "oversized", revision: 1 }, source, { ...config(() => 1), maximumBytes: 64 * 1024 * 1024 + 1, yieldStep: tick })).rejects.toThrow("budget");
  owner.dispose(); source.geometry.dispose(); source.material.dispose();
});

test("separate owners cannot concurrently admit workers", async () => {
  const firstOwner = new SurfacePreparationOwner(), secondOwner = new SurfacePreparationOwner(), source = mesh();
  const first = firstOwner.prepare({ id: "first", revision: 1 }, source, { ...config(() => 1), yieldStep: () => new Promise(() => {}) });
  await expect(secondOwner.prepare({ id: "second", revision: 1 }, source, { ...config(() => 1), yieldStep: tick })).rejects.toThrow("busy");
  firstOwner.cancel({ id: "first", revision: 1 });
  await expect(first).rejects.toMatchObject({ name: "AbortError" });
  const ready = await secondOwner.prepare({ id: "second", revision: 2 }, source, { ...config(() => 1), yieldStep: tick });
  ready.dispose(); firstOwner.dispose(); secondOwner.dispose(); source.geometry.dispose(); source.material.dispose();
});

test("ready leases retain exact owned bytes until their own retirement", async () => {
  const budget = new SurfaceByteBudget(1024 * 1024), firstOwner = new SurfacePreparationOwner(budget), secondOwner = new SurfacePreparationOwner(budget);
  const firstMesh = mesh(), secondMesh = mesh();
  const first = await firstOwner.prepare({ id: "first", revision: 1 }, firstMesh, { ...config(() => 1), yieldStep: tick });
  expect(first.retainedBytes).toBe(3 * 3 * 4 + 3 * 4 + first.workerBytes);
  expect(budget.used).toBe(first.retainedBytes);
  const second = await secondOwner.prepare({ id: "second", revision: 1 }, secondMesh, { ...config(() => 1), yieldStep: tick });
  expect(budget.used).toBe(first.retainedBytes + second.retainedBytes);
  expect(firstOwner.cancel({ id: "first", revision: 2 })).toBe(false);
  expect(budget.used).toBe(first.retainedBytes + second.retainedBytes);
  expect(firstOwner.cancel({ id: "first", revision: 1 })).toBe(true);
  expect(budget.used).toBe(second.retainedBytes);
  secondOwner.dispose(); expect(budget.used).toBe(0);
  firstOwner.dispose(); firstMesh.geometry.dispose(); firstMesh.material.dispose(); secondMesh.geometry.dispose(); secondMesh.material.dispose();
});

test("budget is returned after cancelled or oversized work and retry succeeds", async () => {
  const budget = new SurfaceByteBudget(1024 * 1024), owner = new SurfacePreparationOwner(budget), source = mesh();
  const pending = owner.prepare({ id: "cancel", revision: 1 }, source, { ...config(() => 1), yieldStep: () => new Promise(() => {}) });
  expect(budget.used).toBeGreaterThan(0);
  owner.cancel({ id: "cancel", revision: 1 }); await expect(pending).rejects.toThrow(); expect(budget.used).toBe(0);
  const tiny = new SurfaceByteBudget(121), tooSmall = new SurfacePreparationOwner(tiny);
  await expect(tooSmall.prepare({ id: "tiny", revision: 1 }, source, { ...config(() => 1), yieldStep: tick })).rejects.toThrow("worker result budget");
  expect(tiny.used).toBe(0);
  const ready = await owner.prepare({ id: "retry", revision: 2 }, source, { ...config(() => 1), yieldStep: tick });
  expect(budget.used).toBe(ready.retainedBytes); owner.dispose(); expect(budget.used).toBe(0);
  tooSmall.dispose(); source.geometry.dispose(); source.material.dispose();
});

test("group-heavy input keeps exact typed-buffer charges", async () => {
  const source = mesh(), budget = new SurfaceByteBudget(1024 * 1024), owner = new SurfacePreparationOwner(budget);
  source.geometry.clearGroups();
  const count = 1024, indices = new Uint16Array(count * 3);
  for (let i = 0; i < count; i++) { indices.set([0, 1, 2], i * 3); source.geometry.addGroup(i * 3, 3, 0); }
  source.geometry.setIndex(new BufferAttribute(indices, 1));
  const ready = await owner.prepare({ id: "groups", revision: 1 }, source, { ...config(() => 1), maximumBytes: 100_000, yieldStep: tick });
  expect(budget.used).toBe(ready.retainedBytes);
  expect(ready.cast({origin:[0.2,0.2,2],direction:[0,0,-1],sides:[2],near:0,far:10})).not.toBeNull();
  owner.dispose(); expect(budget.used).toBe(0); source.geometry.dispose(); source.material.dispose();
});

test("source disposal retires only its exact retained reservation", async () => {
  const budget = new SurfaceByteBudget(1024 * 1024), firstOwner = new SurfacePreparationOwner(budget), secondOwner = new SurfacePreparationOwner(budget);
  const firstMesh = mesh(), secondMesh = mesh();
  const first = await firstOwner.prepare({ id: "first", revision: 1 }, firstMesh, { ...config(() => 1), yieldStep: tick });
  const second = await secondOwner.prepare({ id: "second", revision: 1 }, secondMesh, { ...config(() => 1), yieldStep: tick });
  firstMesh.geometry.dispose();
  expect(budget.used).toBe(second.retainedBytes);
  expect(() => first.cast({origin:[0.2,0.2,2],direction:[0,0,-1],sides:[2],near:0,far:10})).toThrow();
  expect(second.cast({origin:[0.2,0.2,2],direction:[0,0,-1],sides:[2],near:0,far:10})).not.toBeNull();
  secondOwner.dispose(); expect(budget.used).toBe(0);
  firstOwner.dispose(); firstMesh.material.dispose(); secondMesh.geometry.dispose(); secondMesh.material.dispose();
});
