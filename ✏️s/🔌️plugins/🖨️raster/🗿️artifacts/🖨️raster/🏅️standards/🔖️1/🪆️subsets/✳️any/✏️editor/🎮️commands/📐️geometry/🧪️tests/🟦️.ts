/** 🧪️ The whole-document rows against Sharp: the doubled image, the scaled placements and the moved selection. */
import { expect, test } from "bun:test";
import sharp from "sharp";

import fixture from "./🧫️fixtures/🔣️.json";

const [paint] = fixture.document.layers;

test("the resized rows are the document doubled, with Sharp's nearest image extent", async () => {
  const factor = fixture.commands.resizeImage.width / fixture.document.canvas.width;
  const { info } = await sharp({ create: { width: fixture.source.width, height: fixture.source.height, channels: 4, background: "#123456" } })
    .resize(fixture.source.width * factor, fixture.source.height * factor, { kernel: "nearest" })
    .raw()
    .toBuffer({ resolveWithObject: true });
  const { resized } = fixture;
  expect([resized.paint.width, resized.paint.height]).toEqual([info.width, info.height]);
  expect([resized.paint.x, resized.paint.y]).toEqual([paint!.transform.x * factor, paint!.transform.y * factor]);
  expect(resized.guides).toEqual(fixture.document.guides.map(({ axis, position }) => ({ axis, position: position * factor })));
});

test("the moved selection is Sharp's composite of the selected region at its new place", async () => {
  const { translateX, translateY } = fixture.commands.transformSelection.controls;
  const { width, height } = fixture.selectionMoved;
  const data = await sharp({ create: { width, height, channels: 3, background: "#000000" } })
    .composite([{ input: { create: { width: 2, height: 2, channels: 3, background: "#ffffff" } }, left: translateX, top: translateY }])
    .raw()
    .toBuffer();
  const covered = new Set(fixture.selectionMoved.spans.flatMap(span => Array.from({ length: span.length }, (_, at) => span.start + at)));
  for (let at = 0; at < width * height; at++) expect(data[at * (data.length / (width * height))] === 255).toBe(covered.has(at));
});
