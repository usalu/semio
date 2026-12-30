import { expect, test } from "bun:test";
import polygonClipping from "polygon-clipping";
import { Triangle, Vector3 } from "three";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🧪️tests/🧫️fixtures/🔺️section-caps/🔣️.json";

for (const sample of fixture.cases) test(sample.name, () => {
  if (!sample.loops.length) { expect(sample.area).toBe(0); return; }
  const rings = sample.loops.map(loop => [...loop, loop[0]].map(p => [p[0], p[1]] as [number, number]));
  const polygon = polygonClipping.difference([rings[0]], ...rings.slice(1).map(ring => [ring]));
  const area = polygon.flat().reduce((sum, ring) => sum + ring.slice(1).reduce((a, p, i) => a + ring[i][0] * p[1] - p[0] * ring[i][1], 0) / 2, 0);
  expect(Math.abs(area)).toBeCloseTo(sample.area, 10);
  if ("kept" in sample && sample.kept) {
    const kept = sample.kept;
    expect(new Triangle(...kept.points.map(p => new Vector3().fromArray(p)) as [Vector3, Vector3, Vector3]).getArea()).toBeCloseTo(kept.area, 10);
    expect([kept.source, kept.materialSource, kept.sourceFace, kept.modelFace, kept.primitive]).toEqual([3, 7, 11, 0, 2]);
  }
  if (sample.accepted) {
    const loop = sample.loops[0];
    let fan = 0;
    for (let i = 1; i + 1 < loop.length; i++) fan += new Triangle(...[loop[0], loop[i], loop[i+1]].map(p => new Vector3().fromArray(p)) as [Vector3, Vector3, Vector3]).getArea();
    expect(fan).toBeCloseTo(sample.area, 10);
  }
});
