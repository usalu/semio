/** 📏️ Grid and ruler steps against the neutral fixture, tick positions checked against d3-array. */
import { expect,test } from "bun:test";
import { ticks } from "d3-array";
import fixture from "./🔣️.json";
import { CANVAS_GRID_MINIMUM_PX,canvasGuideIndexesV1,canvasGuideStepV1,canvasRulerLabelV1,canvasRulerStepV1,drawCanvasGridGuideV1 } from "../🟦️.ts";

for (const item of fixture.gridSteps) test(`grid ${item.spacing} at ${item.zoom}`,() => {
  const actual = canvasGuideStepV1(item.spacing,item.zoom,CANVAS_GRID_MINIMUM_PX);
  if (item.expected === null) expect(actual).toBeNull();
  else expect(actual!).toBeCloseTo(item.expected,9);
});

for (const item of fixture.rulerSteps) test(`ruler at ${item.zoom}`,() => expect(canvasRulerStepV1(item.zoom)!).toBeCloseTo(item.expected,9));

for (const item of fixture.ticks) test(`ticks ${item.from} to ${item.to}`,() => {
  const { first,last } = canvasGuideIndexesV1(item.from,item.to,item.step);
  const actual = Array.from({ length: last-first+1 },(_,index) => (first+index)*item.step);
  const oracle = ticks(item.from,item.to,Math.round((item.to-item.from)/item.step));
  expect(actual.length).toBe(item.expected.length);
  actual.forEach((value,index) => { expect(value).toBeCloseTo(item.expected[index]!,9); expect(value).toBeCloseTo(oracle[index]!,9); });
});

for (const item of fixture.labels) test(`label ${item.value}`,() => expect(canvasRulerLabelV1(item.value,item.step)).toBe(item.expected));

test("the grid line count follows the viewport at every zoom",() => {
  const ctx = new Proxy({},{ get: () => () => {},set: () => true }) as unknown as CanvasRenderingContext2D;
  for (const zoom of [0.05,0.3,1,7,32]) {
    const lines = drawCanvasGridGuideV1(ctx,{ spacing: 1 },{ x: 500,y: -900,zoom },1600,900);
    expect(lines).toBeGreaterThan(0);
    expect(lines).toBeLessThanOrEqual((1600+900)/CANVAS_GRID_MINIMUM_PX+2);
  }
});
