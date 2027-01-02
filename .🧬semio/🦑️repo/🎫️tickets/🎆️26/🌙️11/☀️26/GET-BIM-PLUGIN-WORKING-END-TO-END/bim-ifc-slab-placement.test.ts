import { expect, test } from "bun:test";
import { mkdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { captureScopedBrowserSuiteV1 } from "./bim-scoped-browser-suite.ts";
import { ifcSlabPlacementExpectedV1 as expected, ifcSlabPlacementV1 } from "./bim-ifc-slab-placement-fixture.ts";
import { verifyIfcSlabPlacementV1 } from "./bim-ifc-slab-placement-model.ts";
import { ifcSlabPlacementProofV1, ifcSlabPlacementScopeFilesV1 } from "./bim-ifc-slab-placement-proof.ts";

function snapshot() {
  const storey = "ifc-0000000000000000000003";
  const typeId = (row: typeof expected.slabs[number], i: number) => "ifcTypeGuid" in row ? "ifc-" + row.ifcTypeGuid : "type-" + i;
  const types = Object.fromEntries(expected.slabs.map((row, i) => {
    const [, , [low, high]] = row.bounds;
    return [typeId(row, i), { name: "ifcTypeName" in row ? row.ifcTypeName : "Other type", layers: [{ thickness: high - low }] }];
  }));
  const slabs = Object.fromEntries(expected.slabs.map((item, i) => {
    const { guid, name, bounds: [[x0, x1], [y0, y1], [, top]] } = item;
    const boundary = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]].map(([x, y]) => ({ point: { x, y }, bulge: 0 }));
    return ["ifc-" + guid, { name, storey, slab_type: typeId(item, i), offset: top - expected.storeyElevation, boundary, holes: [] }];
  }));
  return { slabs, slab_types: types, storeys: { base: { name: "Base", building: "building", level: 0, height: 3 },
    [storey]: { name: "Datum", building: "building", level: 1, height: 3 } }, buildings: { building: { elevation: 0 } } };
}

test("physical IFC4 slab fixture and independent bounds match captured inputs", async () => {
  expect(await readFile(join(import.meta.dir, "ifc-slab-placement.ifc"), "utf8")).toBe(ifcSlabPlacementV1);
  expect(JSON.parse(await readFile(join(import.meta.dir, "ifc-slab-placement.json"), "utf8"))).toEqual(expected);
  expect(ifcSlabPlacementV1.match(/=IFCSLAB\(/g)).toHaveLength(2);
  expect(ifcSlabPlacementV1).toContain("IFCDIRECTION((0.,0.,-2.))");
  expect(ifcSlabPlacementV1).toContain("IFCDIRECTION((0.,0.,3.))");
});

test("native slab oracle checks the two independently authored volumes", () => {
  expect(verifyIfcSlabPlacementV1(snapshot())).toEqual({ slabs: 2 });
  for (const change of [
    (model: ReturnType<typeof snapshot>) => { model.slabs["ifc-0000000000000000000011"]!.offset += 0.2; },
    (model: ReturnType<typeof snapshot>) => { model.slab_types["type-1"]!.layers[0]!.thickness *= 3; },
    (model: ReturnType<typeof snapshot>) => { model.slabs["ifc-0000000000000000000012"]!.boundary[2]!.point.x = -2; },
    (model: ReturnType<typeof snapshot>) => { model.storeys.base.height = 2.5; },
    (model: ReturnType<typeof snapshot>) => { model.slab_types["ifc-0000000000000000000020"]!.name = "Wrong IFC type"; },
    (model: ReturnType<typeof snapshot>) => { model.slabs["ifc-0000000000000000000011"]!.boundary.pop(); },
  ]) {
    const model = snapshot();
    change(model);
    expect(() => verifyIfcSlabPlacementV1(model)).toThrow();
  }
});

test("mounted slab scope seals all authored inputs and refuses missing candidates", async () => {
  const folder = join(import.meta.dir, "🗑️generated");
  await mkdir(folder, { recursive: true });
  const suite = await captureScopedBrowserSuiteV1({ folder, sourceRoot: process.cwd(), supportRoot: import.meta.dir, paths: ifcSlabPlacementScopeFilesV1 });
  try {
    expect(suite.manifest.files.slice(-ifcSlabPlacementScopeFilesV1.length).map(row => row.path)).toEqual([...ifcSlabPlacementScopeFilesV1]);
    expect(await suite.verify()).toBe(true);
  } finally { await suite.close(); }
  await expect(ifcSlabPlacementProofV1("1".repeat(64), "2".repeat(64), AbortSignal.timeout(3_000)))
    .rejects.toThrow("requires an existing sealed candidate");
}, 30_000);
