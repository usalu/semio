import { expect, test } from "bun:test";
import loadManifold from "manifold-3d";
import { BoxGeometry, Vector3 } from "three";
import rows from "./import-solids.tsv" with { type: "text" };

const wasm = await loadManifold();
wasm.setup();

test("the compound volume is the sum of its solids", () => {
  for (const row of rows.trim().split("\n")) {
    const [sizes, expected] = row.split("\t");
    const boxes = sizes!.split(";").map((size) => size.split(" ").map(Number) as [number, number, number]);
    const apart = wasm.Manifold.compose(boxes.map((size, index) => wasm.Manifold.cube(size).translate([index * 100, 0, 0])));
    expect(apart.volume(), sizes).toBeCloseTo(Number(expected), 9);
    expect(apart.decompose().length, sizes).toBe(boxes.length);
    const measured = boxes.reduce((total, size) => {
      const extent = new BoxGeometry(...size);
      extent.computeBoundingBox();
      const { x, y, z } = extent.boundingBox!.getSize(new Vector3());
      return total + x * y * z;
    }, 0);
    expect(measured, sizes).toBeCloseTo(Number(expected), 9);
  }
});
