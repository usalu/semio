/** 🎨️ A material variant changes materials only: the same data and geometry, and back again without a selection. */
import { expect, test } from "bun:test";
import { buildMeshVisuals } from "../../../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import { worldMaterialVariant } from "../../🎨️variants/🟦️.ts";
import { readRigLane } from "../../🧬️lane/🟦️.ts";

const data = { positions: [0, 0, 0, 1, 0, 0, 0, 1, 0], normals: [0, 0, 1, 0, 0, 1, 0, 0, 1], indices: [0, 1, 2] };
const records = [{ id: "mesh-0-0", data, material: { baseColor: [1, 0, 0, 1] } }, { id: "mesh-1-0", data, material: { baseColor: [0, 0, 1, 1] } }];
const rig = readRigLane(JSON.stringify({ nodes: [], variants: [
  { name: "rich", materials: [{ meshId: "mesh-0-0", material: { baseColor: [0, 1, 0, 1] } }] },
  { name: "rich", materials: [{ meshId: "mesh-0-0", material: { baseColor: [1, 0, 1, 1] } }] },
] })).lane;

test("listed records take the variant material and keep their geometry", () => {
  const varied = worldMaterialVariant(records, rig, "variant-0");
  expect(varied.map((record) => record.material!.baseColor)).toEqual([[0, 1, 0, 1], [0, 0, 1, 1]]);
  expect(varied[1]).toBe(records[1]!);
  expect(worldMaterialVariant(records, rig, "variant-0")[0]).toBe(varied[0]!);
  const before = buildMeshVisuals(records[0]!);
  expect(buildMeshVisuals(varied[0]!, undefined, before).geometry).toBe(before.geometry);
});

test("no choice, an unknown identity or no rig leaves the records", () => {
  for (const [lane, name] of [[rig, null], [rig, "variant-2"], [rig, "rich"], [null, "variant-0"]] as const) expect(worldMaterialVariant(records, lane, name)).toBe(records);
});

test("duplicate labels select their independent materials by original ordinal", () => {
  const varied = worldMaterialVariant(records, rig, "variant-1");
  expect(varied[0]?.material?.baseColor).toEqual([1, 0, 1, 1]);
  expect(varied[1]).toBe(records[1]!);
});
