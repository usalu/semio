import assert from "node:assert/strict";

export const points = (count, batch) => Array.from({ length: count }, (_, offset) => {
  const index = batch * count + offset;
  return { type: "Feature", id: `benchmark-${index}`, properties: { label: `Bern point ${index}` }, geometry: { type: "Point", coordinates: [7.4 + (index % 30) / 1000, 46.92 + Math.floor(index / 30) / 1000] } };
});
const canonical = (value) => Array.isArray(value) ? value.map(canonical) : value && typeof value === "object" ? Object.fromEntries(Object.keys(value).sort().map((key) => [key, canonical(value[key])])) : value;
export const reconcile = (baseline, batches, exported) => {
  assert.equal(exported.type, "FeatureCollection");
  assert.ok(Array.isArray(exported.features));
  const expected = [...baseline, ...batches.flat()];
  assert.equal(exported.features.length, baseline.length + batches.reduce((sum, batch) => sum + batch.length, 0), "Unexpected feature count");
  const normalize = (rows) => rows.map((row) => JSON.stringify(canonical(row))).sort();
  assert.deepEqual(normalize(exported.features), normalize(expected), "Exported feature semantics differ");
};
