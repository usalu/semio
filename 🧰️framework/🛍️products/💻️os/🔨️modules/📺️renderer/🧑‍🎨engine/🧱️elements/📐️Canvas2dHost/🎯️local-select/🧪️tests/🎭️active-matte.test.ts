/** 🎭️ Local point picking follows active matte geometry and nested scopes. */
import { expect, it } from "vitest";
import { polygonContains } from "d3-polygon";
import fixture from "./🧫️fixtures/🎭️active-matte.json";
import { hitLayersAt, hitLayerAt, pickSelectArgs } from "../🟦️.ts";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";
import type { CanvasLayerRecord } from "../../🖍️layer-paint/🟦️.ts";

const rect = (w: number, h: number) => [{kind: "move", to: [0, 0]}, {kind: "line", to: [w, 0]}, {kind: "line", to: [w, h]}, {kind: "line", to: [0, h]}, {kind: "close"}] as CanvasLayerRecord["segments"];
const parent = {id: "parent", opacity: 1, blendMode: "normal"};
const inner = {id: "inner", opacity: 1, blendMode: "normal"};
const innerMask = {id: "inner#mask", opacity: 1, blendMode: "maskAlpha"};
const fill = {color: [1, 1, 1, 1]};

for (const example of fixture.cases) it(example.name, () => {
  const groups = example.inner ? [parent, inner] : [parent];
  const outerMask = {id: "parent#mask", opacity: 1, blendMode: example.luminance ? "maskLuminance" : "maskAlpha"};
  const outer: CanvasLayerRecord = example.outer === "image" ? {image: {width: 12, height: 20}} : example.outer === "circle" ? {kind: "circle", x: 0, y: 0, width: 12, height: 20} : {segments: rect(12, 20), fill: {color: example.luminance ? [0, 0, 0, 1] : [1, 1, 1, example.alpha ?? 1]}, transform: [1, 0, 0, 1, example.translate ?? 0, 0]};
  const layers: CanvasLayerRecord[] = [
    {role: "meta", localSelect: true, pickSelect: true, pick: {domainId: "drawing", granularity: "object"}},
    {id: "background", segments: rect(20, 20), fill},
    {id: "content", kind: "circle", x: 0, y: 0, width: 20, height: 20, groups},
    ...(example.inner ? [{id: "inner-matte", segments: rect(20, 12), fill, groups: [parent, inner, innerMask]}] : []),
    {id: "hidden-matte", segments: rect(20, 20), fill, visible: false, groups: [parent, outerMask]},
    {id: "outer-matte", ...outer, groups: [parent, outerMask]},
  ];
  const point = example.point as [number, number];
  if(example.outer === "path") {
    const x = example.translate ?? 0;
    expect(polygonContains([[x,0],[x+12,0],[x+12,20],[x,20]], point) && (!example.inner || polygonContains([[0,0],[20,0],[20,12],[0,12]], point)) && example.alpha !== 0 && !example.luminance).toBe(example.hit);
  }
  const hits = hitLayersAt(layers, point, 0);
  expect(hits.includes("content")).toBe(example.hit);
  expect(hits).toContain("background");
  expect(hits.some(id => id.includes("matte"))).toBe(false);
  expect(hitLayerAt(layers, point, 0) === "content").toBe(example.hit);
  const targets = JSON.parse(pickSelectArgs(layers, point, 0, "replace")!.targets);
  expect(targets.some((target: {id: string}) => target.id === "content")).toBe(example.hit);
  const session = new JsonLayersCanvasSession(() => JSON.stringify(layers), {x: 0, y: 0, zoom: 1}, () => undefined, () => Promise.resolve());
  session.setSize(100, 100, 1);
  expect(session.contextTarget(point[0] + 50, point[1] + 50).hits.some(hit => hit.id === "content")).toBe(example.hit);
  (session as unknown as {hoverLocally(at: readonly [number, number]): void}).hoverLocally([point[0] + 50, point[1] + 50]);
  expect(session.localHoverId() === "content").toBe(example.hit);
});
