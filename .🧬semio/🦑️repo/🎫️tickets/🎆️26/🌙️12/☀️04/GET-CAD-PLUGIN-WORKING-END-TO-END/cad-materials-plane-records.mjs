/** 🔍️ Checks the persisted CAD records and viewport evidence for the plane and material qualification. */
import assert from "node:assert/strict";

const materialColours = { timber: "#b98a54", steel: "#8a929c" };

function recordById(records, id, noun) {
  const matches = records.filter(record => record.id === id);
  assert.equal(matches.length, 1, `Expected exactly one exported ${noun} with id ${id}`);
  return matches[0];
}

export const objectIn = (document, id) => recordById(document.models.flatMap(model => model.semioModel?.elements ?? []), id, "object");
export const authoredValue = (object, key) => object.psets?.find(set => set.name === "cad")?.properties?.find(property => property.key === key)?.value;

export function newConstructionPlane(before, after) {
  const prior = new Set(before.constructionPlanes.map(plane => plane.id));
  assert.equal(prior.size, before.constructionPlanes.length, "Duplicate plane IDs in original export");
  assert.equal(after.constructionPlanes.length, prior.size + 1, "The tool must commit exactly one plane");
  for (const plane of before.constructionPlanes) planeRecord(after, plane);
  const plane = after.constructionPlanes.find(row => !prior.has(row.id));
  assert.ok(plane?.id, "Export did not provide a new plane ID");
  const { origin, xAxis, yAxis } = plane;
  assert.ok([origin, xAxis, yAxis].every(axis => Array.isArray(axis) && axis.length === 3 && axis.every(Number.isFinite)), "Plane frame must contain three finite vectors");
  const dot = xAxis.reduce((sum, component, axis) => sum + component * yAxis[axis], 0);
  assert.ok(Math.abs(dot) < 1e-6 && [xAxis, yAxis].every(axis => Math.abs(Math.hypot(...axis) - 1) < 1e-6), "Plane axes must be orthonormal");
  return plane;
}

export function planeRecord(document, expected) {
  const plane = recordById(document.constructionPlanes, expected.id, "plane");
  assert.deepEqual(plane, expected, `Exported plane ${expected.id} changed unexpectedly`);
  return plane;
}

export function materialRecord(document, layer, rendered, override) {
  const storedLayer = recordById(document.layers, layer.id, "layer");
  const object = objectIn(document, rendered.id);
  assert.equal(storedLayer.material, layer.material, `Layer ${layer.id} material changed unexpectedly`);
  assert.equal(storedLayer.color, undefined, `Layer ${layer.id} has an explicit colour`);
  assert.deepEqual(authoredValue(object, "layer"), { kind: "text", value: layer.id });
  assert.deepEqual(authoredValue(object, "material"), override === undefined ? undefined : { kind: "text", value: override });
  const material = override ?? layer.material;
  assert.ok(materialColours[material], `Unknown material witness ${material}`);
  assert.equal(rendered.color, materialColours[material], `Object ${rendered.id} did not render material ${material}`);
  return { material, colour: rendered.color };
}
