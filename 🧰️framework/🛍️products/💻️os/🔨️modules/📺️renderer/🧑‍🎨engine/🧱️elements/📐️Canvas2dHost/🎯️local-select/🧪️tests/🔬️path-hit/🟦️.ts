import { expect, test } from "bun:test";
import { polygonContains } from "d3-polygon";
import fixture from "../🧫️fixtures/🧿️path-hit.json";
import { pathHitLayerAt } from "../../🟦️.ts";
import type { CanvasLayerRecord } from "../../../🖍️layer-paint/🟦️.ts";

test("path records are picked topmost first, by fill and by outline", () => {
  const layers = fixture.layers as unknown as CanvasLayerRecord[];
  for (const probe of fixture.probes) expect(pathHitLayerAt(layers, probe.at as [number, number], fixture.tolerance)).toBe(probe.hit);
  for (const probe of fixture.probes) {
    const inside = fixture.layers.filter((layer) => layer.fill && !layer.role).reverse().find((layer) => polygonContains(layer.segments.filter((segment) => segment.to).map((segment) => [segment.to![0]! + layer.transform[4]!, segment.to![1]! + layer.transform[5]!] as [number, number]), probe.at as [number, number]));
    if (inside) expect(probe.hit).toBe(inside.id);
  }
});
