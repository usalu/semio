import { expect, test } from "bun:test";
import { createCanvas } from "@napi-rs/canvas";
import { effectFilter, effectOutsets } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/✨️effects/🟦️.ts";
import fixture from "./raster-effect-outsets.json";

for (const row of fixture.cases) test(row.name, () => {
  const { canvas: size } = fixture;
  const [x0, y0, x1, y1] = fixture.source as [number, number, number, number];
  const effect = row.effect as Parameters<typeof effectOutsets>[0];
  const outsets = effectOutsets(effect);
  expect(outsets).toEqual(row.outsets);

  const context = createCanvas(size, size).getContext("2d");
  context.filter = effectFilter(effect);
  context.fillRect(x0, y0, x1 - x0, y1 - y0);
  const rgba = context.getImageData(0, 0, size, size).data;
  let left = size, top = size, right = 0, bottom = 0;
  for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) {
    if (rgba[(y * size + x) * 4 + 3] < 2) continue;
    left = Math.min(left, x);
    top = Math.min(top, y);
    right = Math.max(right, x + 1);
    bottom = Math.max(bottom, y + 1);
  }
  expect(left).toBeGreaterThanOrEqual(x0 - outsets[0]);
  expect(top).toBeGreaterThanOrEqual(y0 - outsets[1]);
  expect(right).toBeLessThanOrEqual(x1 + outsets[2]);
  expect(bottom).toBeLessThanOrEqual(y1 + outsets[3]);
  if (effect.shadow?.dx && effect.shadow.dx > 0) expect(right).toBeGreaterThan(x1);
  if (effect.shadow?.dx && effect.shadow.dx < 0) expect(left).toBeLessThan(x0);
  if (!effect.shadow && !effect.blur) expect([left, top, right, bottom]).toEqual(fixture.source);
});
