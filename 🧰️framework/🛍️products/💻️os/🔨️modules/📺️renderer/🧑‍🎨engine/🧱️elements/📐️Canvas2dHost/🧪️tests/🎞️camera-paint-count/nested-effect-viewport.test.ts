import { createCanvas } from "@napi-rs/canvas";
import { expect, test } from "bun:test";
import { CanvasEffectCache, paintCompositedLayers, type CanvasSceneNode } from "../../🎨️paint/🟦️.ts";
import fixture from "./nested-effect-viewport.json";

const makeSurface = (width = 1, height = 1) => createCanvas(width, height).getContext("2d") as unknown as CanvasRenderingContext2D;

for (const row of fixture.cases) test(`viewport effects: ${row.name}`, () => {
  const [width, height] = fixture.viewport as [number, number];
  const [x, y, w, h] = fixture.rect as [number, number, number, number];
  const [tx, ty] = row.camera as [number, number];
  const sample = row.sample as [number, number];
  const [dx, dy] = row.offsets.reduce(([hx, hy], [ox, oy]) => [hx + ox!, hy + oy!], [0, 0] as [number, number]);
  const reference = makeSurface(width, height);
  reference.shadowColor = "#f00";
  reference.shadowOffsetX = dx;
  reference.shadowOffsetY = dy;
  reference.fillStyle = "#000";
  reference.fillRect(x + tx, y + ty, w, h);
  const expected = [...reference.getImageData(...sample, 1, 1).data];
  expect(expected).toEqual([255, 0, 0, 255]);

  const root = makeSurface(width, height);
  root.setTransform(1, 0, 0, 1, tx, ty);
  const cache = new CanvasEffectCache(makeSurface, () => {});
  const layer: CanvasSceneNode = {
    groups: [{ id: "outer", opacity: 1, blendMode: "normal", effect: { blur: 0 } }, ...row.offsets.map(([ox, oy], i) => ({
      id: `shadow-${i}`, opacity: 1, blendMode: "normal",
      effect: { blur: 0, shadow: { dx: ox!, dy: oy!, blur: 0, color: fixture.shadow as [number, number, number, number] } },
    }))],
    segments: [{ kind: "move", to: [x, y] }, { kind: "line", to: [x + w, y + h] }],
  };
  try {
    paintCompositedLayers(root, [layer], ctx => { ctx.fillStyle = "#000"; ctx.fillRect(x, y, w, h); },
      (_depth, columns, rows) => makeSurface(columns, rows), { cache, draft: false, stamp: "nested-shadow" });
    expect([...root.getImageData(...sample, 1, 1).data]).toEqual(expected);
  } finally { cache.clear(); }
});

test("an offset shadow only expands the retained buffer in the direction it paints", () => {
  const { viewport, offset, sample, bitmap } = fixture.sparseShadow;
  const [x, y, w, h] = fixture.rect as [number, number, number, number];
  const [width, height] = viewport as [number, number];
  const [dx, dy] = offset as [number, number];
  const [sx, sy] = sample as [number, number];
  const reference = makeSurface(width, height);
  reference.shadowColor = "#f00";
  reference.shadowOffsetX = dx;
  reference.shadowOffsetY = dy;
  reference.fillStyle = "#000";
  reference.fillRect(x, y, w, h);
  const expected = [...reference.getImageData(sx, sy, 1, 1).data];
  expect(expected).toEqual([255, 0, 0, 255]);

  const cache = new CanvasEffectCache(makeSurface, () => {});
  try {
    const result = cache.show("offset-shadow", {
      sources: [], effect: { blur: 0, shadow: { dx, dy, blur: 0, color: fixture.shadow as [number, number, number, number] } },
      view: [0, 0, width, height], content: [x, y, x + w, y + h], scaleX: 1, scaleY: 1, draft: false, stamp: "offset-shadow",
    }, surface => {
      surface.fillStyle = "#000";
      surface.fillRect(x, y, w, h);
    })!;
    const root = makeSurface(width, height);
    root.drawImage(result.bitmap, result.region[0], result.region[1]);
    expect([...root.getImageData(sx, sy, 1, 1).data]).toEqual(expected);
    expect([result.bitmap.width, result.bitmap.height]).toEqual(bitmap);
  } finally { cache.clear(); }
});
