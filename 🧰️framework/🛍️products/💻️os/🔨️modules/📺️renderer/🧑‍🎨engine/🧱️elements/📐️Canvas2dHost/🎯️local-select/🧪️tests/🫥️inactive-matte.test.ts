/** 🎯️ Empty matte scopes suppress the host's local selection while mixed mattes retain content. */
import { expect, it } from "vitest";
import { polygonContains } from "d3-polygon";
import fixture from "./🧫️fixtures/🫥️inactive-matte.json";
import { hitLayerAt, hitLayersAt, layersInPolygon, pathHitLayerAt, pickSelectArgs } from "../🟦️.ts";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";
import type { CanvasLayerRecord } from "../../🖍️layer-paint/🟦️.ts";

const point = fixture.point as [number, number];
const polygon = fixture.polygon as [number, number][];
const parent = { id: "parent", opacity: 1, blendMode: "normal" };
const geometry = [{kind: "move", to: [0, 0]}, {kind: "line", to: [20, 0]}, {kind: "line", to: [20, 20]}, {kind: "line", to: [0, 20]}, {kind: "close"}] as const;

for (const mode of ["maskAlpha", "maskLuminance"]) for (const example of fixture.cases) it(mode + ": " + example.name, () => {
  const mask = { id: "parent#mask", opacity: 1, blendMode: mode };
  const layers: CanvasLayerRecord[] = [
    { role: "meta", localSelect: true, pickSelect: true, pick: {domainId: "drawing", granularity: "object"} },
    { id: "unmasked", segments: geometry, fill: {color: [0, 0, 1, 1]} },
    { id: "content", segments: geometry, fill: {color: [1, 0, 0, 1]}, groups: [parent] },
    { id: "point", kind: "circle", x: 8, y: 8, width: 4, height: 4, groups: [parent] },
    ...example.mattes.map((matte, index) => ({id: "matte-" + index, role: "overlay", ...matte, segments: geometry, fill: {color: [1, 1, 1, 1]}, groups: [parent, mask]})),
  ];
  expect(polygonContains(polygon, point)).toBe(true);
  expect(hitLayersAt(layers, point, 0)).toContain("unmasked");
  expect(hitLayersAt(layers, point, 0).includes("content")).toBe(example.hit);
  expect(hitLayerAt(layers, point, 0) === "point").toBe(example.hit);
  expect(pathHitLayerAt(layers, point, 0)).toBe(example.hit ? "content" : "unmasked");
  expect(layersInPolygon(layers, polygon, true).includes("point")).toBe(example.hit);
  const args = pickSelectArgs(layers, point, 0, "replace");
  expect(JSON.parse(args!.targets).some((target: {id: string}) => target.id === "point")).toBe(example.hit);
  const session = new JsonLayersCanvasSession(() => JSON.stringify(layers), {x: 0, y: 0, zoom: 1}, () => undefined, () => Promise.resolve());
  session.setSize(100, 100, 1);
  expect(session.contextTarget(60, 60).hits.some(hit => hit.id === "content")).toBe(example.hit);
  (session as unknown as {hoverLocally(at: readonly [number, number]): void}).hoverLocally([60, 60]);
  expect(session.localHoverId() === "point").toBe(example.hit);
});
