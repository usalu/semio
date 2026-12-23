/** 🔭️ Zoom steps and artboard fitting traces, the fit checked against Three.js box union. */
import { expect,test } from "bun:test";
import { Box2,Vector2 } from "three";
import fixture from "../../../../🧪️tests/🧫️fixtures/🧮️geometry/🔭️view/🔣️.json";
import { drawingArtboardFit,drawingZoom } from "../../🟦️.ts";

for (const item of fixture.zoom) test(`${item.operation} at ${item.zoom}`,() => {
  const actual = drawingZoom(item.zoom,item.operation);
  if (item.expected === null) expect(actual).toBeNull();
  else expect(actual!).toBeCloseTo(item.expected,12);
});

for (const item of fixture.artboard) test(item.name,() => {
  const boxes = item.boxes as [number,number,number,number][];
  const actual = drawingArtboardFit(boxes);
  expect(actual).toEqual(item.expected as ReturnType<typeof drawingArtboardFit>);
  if (!actual) return;
  const union = boxes.reduce((box,[x0,y0,x1,y1]) => box.union(new Box2(new Vector2(x0,y0),new Vector2(x1,y1))),new Box2());
  const size = union.getSize(new Vector2());
  expect(actual.size).toEqual([Math.max(1,size.x),Math.max(1,size.y)]);
  expect(actual.offset).toEqual([0-union.min.x,0-union.min.y]);
});
