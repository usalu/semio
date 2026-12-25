/** 🧩️ Batched world-3d drawing against `🌐️World3dHost/🧪️tests/🧫️fixtures/🧩️instance-batches.json`, with three.js as the independent matrix oracle. */
import { Matrix4, Quaternion, Vector3 } from "three";
import { describe, expect, it } from "vitest";
import fixture from "../../🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/🧩️instance-batches.json" with { type: "json" };
import { advanceWorldBatchFill, partitionWorldInstances, WORLD_INSTANCE_BATCH_CHUNK, worldBatchCapacity, worldBatchStatusText, worldOutlineAllowance, writeWorldInstanceMatrix, writeWorldInstanceOutline } from "../../🧱️elements/🌐️World3dHost/🧱️instance-layers/🧩️instance-batches/🟦️.ts";

const oracle = (entry: (typeof fixture)["matrices"][number]): Matrix4 => new Matrix4().compose(new Vector3(...(entry.position as [number, number, number])), new Quaternion(...(entry.rotation as [number, number, number, number])), new Vector3(...(entry.scale as [number, number, number])));

describe("🧩️ world-3d instance batches", () => {
  it("groups by mesh, lock state and shading in bounded chunks", () => {
    const { instances, detailedIds, batches, threshold, chunk } = fixture.partition;
    const partition = partitionWorldInstances(instances, (instance) => detailedIds.includes(instance.id), threshold, chunk);
    expect(partition.batches.map((batch) => ({ key: batch.key, ids: batch.indexes.map((index) => instances[index]!.id) }))).toEqual(batches);
    expect(partition.detailed.map((index) => instances[index]!.id)).toEqual(detailedIds);
  });

  it("keeps every instance its own node at or below the threshold", () => {
    const { instances } = fixture.partition;
    const partition = partitionWorldInstances(instances, () => false, instances.length, 2);
    expect(partition.batches).toEqual([]);
    expect(partition.detailed).toHaveLength(instances.length);
  });

  for (const size of fixture.schemaSizes) {
    it(`batches all ${size} instances of a schema sized document and keeps slots stable on append`, () => {
      const instances = Array.from({ length: size }, (_unused, index) => ({ id: `${index}`, meshId: `tile:${index % 3}` }));
      const before = partitionWorldInstances(instances.slice(0, size - 10), () => false);
      const after = partitionWorldInstances(instances, () => false);
      expect(after.batches.reduce((sum, batch) => sum + batch.indexes.length, 0)).toBe(size);
      expect(Math.max(...after.batches.map((batch) => batch.indexes.length))).toBeLessThanOrEqual(WORLD_INSTANCE_BATCH_CHUNK);
      const slots = new Map(after.batches.map((batch) => [batch.key, batch.indexes]));
      for (const batch of before.batches) expect(slots.get(batch.key)!.slice(0, batch.indexes.length)).toEqual(batch.indexes);
    });
  }

  it("grows buffers in powers of two within one chunk", () => {
    for (const [count, capacity] of fixture.capacities) expect(worldBatchCapacity(count!)).toBe(capacity);
  });

  it("composes the same matrices as three.js", () => {
    const target = new Float32Array(16 * fixture.matrices.length);
    fixture.matrices.forEach((entry, index) => writeWorldInstanceMatrix(target, index * 16, entry.position, entry.rotation, entry.scale));
    fixture.matrices.forEach((entry, index) => oracle(entry).elements.forEach((value, element) => expect(target[index * 16 + element]).toBeCloseTo(value, 5)));
  });

  it("places outline vertices where three.js places them", () => {
    const source = fixture.outlineSegments;
    const matrices = new Float32Array(16 * fixture.matrices.length);
    const target = new Float32Array(source.length * fixture.matrices.length);
    fixture.matrices.forEach((entry, slot) => {
      writeWorldInstanceMatrix(matrices, slot * 16, entry.position, entry.rotation, entry.scale);
      writeWorldInstanceOutline(target, slot, source, matrices, slot * 16);
    });
    fixture.matrices.forEach((entry, slot) => {
      for (let vertex = 0; vertex < source.length; vertex += 3) {
        const expected = new Vector3(source[vertex], source[vertex + 1], source[vertex + 2]).applyMatrix4(oracle(entry)).toArray();
        expected.forEach((value, axis) => expect(target[slot * source.length + vertex + axis]).toBeCloseTo(value, 4));
      }
    });
  });

  it("writes a long buffer over several frames and always advances", () => {
    const written: number[] = [];
    let time = 0;
    let next = 0;
    let frames = 0;
    while (next < 1000) {
      next = advanceWorldBatchFill(next, 1000, (index) => written.push(index), () => (time += 10), 6, 128);
      frames += 1;
    }
    expect(frames).toBe(8);
    expect(written).toEqual(Array.from({ length: 1000 }, (_unused, index) => index));
  });

  it("bounds outlines by the vertex budget", () => {
    for (const entry of fixture.allowance) {
      expect(worldOutlineAllowance(entry.batches.map(([count, verticesPerInstance]) => ({ count: count!, verticesPerInstance: verticesPerInstance! })), entry.budget)).toEqual({ allowed: entry.allowed, shown: entry.shown, total: entry.total });
    }
  });

  it("states progress and the outline limit in English and German", () => {
    for (const { en, de, ...status } of fixture.status) {
      expect(worldBatchStatusText(status, "en")).toBe(en);
      expect(worldBatchStatusText(status, "de-CH")).toBe(de);
      expect(worldBatchStatusText(status, "")).toBe(en === null ? null : `${en} | ${de}`);
    }
  });
});
