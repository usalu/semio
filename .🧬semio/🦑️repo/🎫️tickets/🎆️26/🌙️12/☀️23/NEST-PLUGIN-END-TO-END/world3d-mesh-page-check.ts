import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
const { advanceWorldMeshResidency } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/🧱️mesh-parsing-and-residency/🟦️.ts"));
const fixture = JSON.parse(readFileSync("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🖼️scene/🎨️paint/🧪️tests/🧫️fixtures/mesh-page-residency.json", "utf8"));
const mesh = (id: string, width: number) => ({
  id,
  data: { positions: [0, 0, 0, width, 0, 0, 0, 1, 0], normals: [0,0,1,0,0,1,0,0,1], indices: [0,1,2] },
});
let previous: ReturnType<typeof advanceWorldMeshResidency> | null = null;
const apply = (ids: string[], linkedWidth = 2) => {
  const sources = [mesh("unit", 1), ...ids.map((id) => mesh("part:" + id, id === "b" ? linkedWidth : 1))];
  const next = advanceWorldMeshResidency(previous, JSON.stringify(sources));
  assert.deepEqual(next.records.map((record: { id: string }) => record.id), sources.map(({ id }) => id));
  if (previous) assert.equal(next.records[0], previous.records[0]);
  previous = next;
  return next.records;
};
for (const { shown } of fixture.pages) apply(shown);
for (const { shown } of fixture.loading) apply(shown);
const before = apply(["a", "b"]);
const after = apply(["a", "b"], 3);
assert.equal(before[1], after[1]);
assert.notEqual(before[2], after[2]);
assert.deepEqual(after[2].data.positions.slice(3, 6), [3,0,0]);
console.log("Browser residency logic passed the Nest page sequence, playback and linked geometry replacement.");
