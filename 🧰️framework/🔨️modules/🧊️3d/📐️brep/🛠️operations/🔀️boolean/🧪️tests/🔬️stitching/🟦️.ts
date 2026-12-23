/** 🧵️ Third-party oracle of `🧫️fixtures/stitching`: `manifold-3d` and `three` give every case's volume and area. */
import { expect, test } from "bun:test";
import ManifoldModule from "manifold-3d";
import { Box3, Vector3 } from "three";
import fixture from "../🧫️fixtures/stitching/🔣️.json";

type Vec = [number, number, number];

test("manifold-3d and three reproduce every stitched volume and area", async () => {
  const wasm = await ManifoldModule();
  wasm.setup();
  for (const row of fixture.cases) {
    if (row.oracle === "rectangle") {
      const [box] = row.boxes;
      const size = new Box3(new Vector3(...(box!.at as Vec)), new Vector3(...(box!.at as Vec)).add(new Vector3(...(box!.size as Vec)))).getSize(new Vector3());
      expect([row.id, size.x * size.y]).toEqual([row.id, row.expected.area]);
      continue;
    }
    const [first, second] = row.boxes.map((box) => wasm.Manifold.cube(box.size as Vec).translate(box.at as Vec));
    const result = row.oracle === "difference" ? first!.subtract(second!) : first!.add(second!);
    expect([row.id, Math.abs(result.volume() - row.expected.volume!) < 1e-9, Math.abs(result.surfaceArea() - row.expected.area) < 1e-9]).toEqual([row.id, true, true]);
  }
});
