import { expect, test } from "bun:test";
import loadManifold from "manifold-3d";
import { Box3, BoxGeometry, Vector3 } from "three";
import rows from "./import-units.tsv" with { type: "text" };

const wasm = await loadManifold();
wasm.setup();

const metres: Record<string, number> = { ".MICRO.": 1e-6, ".MILLI.": 1e-3, ".CENTI.": 1e-2, ".DECI.": 1e-1, $: 1, ".KILO.": 1e3 };

test("SI prefixes give the millimetre factors and box measures of the fixture", () => {
  for (const row of rows.trim().split("\n")) {
    const [prefix, millimetres] = row.split("\t");
    const factor = Number(millimetres);
    expect(metres[prefix] * 1000, prefix).toBeCloseTo(factor, 12);
    const solid = wasm.Manifold.cube([2, 3, 4]).scale([factor, factor, factor]);
    expect(solid.volume() / (24 * factor ** 3), prefix).toBeCloseTo(1, 9);
    const region = new Box3().setFromBufferAttribute(new BoxGeometry(2, 3, 4).scale(factor, factor, factor).getAttribute("position") as never);
    expect(region.getSize(new Vector3()).y / factor, prefix).toBeCloseTo(3, 9);
  }
});
