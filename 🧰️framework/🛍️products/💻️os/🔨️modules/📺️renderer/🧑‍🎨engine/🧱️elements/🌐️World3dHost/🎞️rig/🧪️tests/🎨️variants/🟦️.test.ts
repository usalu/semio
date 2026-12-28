/** 🎨️ A material variant changes materials only: the same data and geometry, and back again without a name. */
import { expect, test } from "bun:test";
import { buildMeshVisuals } from "../../../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import { worldMaterialVariant } from "../../🎨️variants/🟦️.ts";

const data = { positions: [0, 0, 0, 1, 0, 0, 0, 1, 0], normals: [0, 0, 1, 0, 0, 1, 0, 0, 1], indices: [0, 1, 2] };
const records = [{ id: "mesh-0-0", data, material: { baseColor: [1, 0, 0, 1] } }, { id: "mesh-1-0", data, material: { baseColor: [0, 0, 1, 1] } }];
const rig = JSON.stringify({ nodes: [], variants: [{ name: "rich", materials: [{ meshId: "mesh-0-0", material: { baseColor: [0, 1, 0, 1] } }] }] });

test("listed records take the variant material and keep their geometry", () => {
  const varied = worldMaterialVariant(records, rig, "rich");
  expect(varied.map((record) => record.material!.baseColor)).toEqual([[0, 1, 0, 1], [0, 0, 1, 1]]);
  expect(varied[1]).toBe(records[1]!);
  expect(worldMaterialVariant(records, rig, "rich")[0]).toBe(varied[0]!);
  const before = buildMeshVisuals(records[0]!);
  expect(buildMeshVisuals(varied[0]!, undefined, before).geometry).toBe(before.geometry);
});

test("no name, an unknown name or no rig leaves the records", () => {
  for (const [json, name] of [[rig, null], [rig, "poor"], [undefined, "rich"]] as const) expect(worldMaterialVariant(records, json, name)).toBe(records);
});
