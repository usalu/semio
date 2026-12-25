/** 🧪️ A zoomed picture is drawn from its stored original: the part its preview shows, gray and faded as the preview is.
 * `sharp` cuts the same part out of the same picture and is the oracle for which pixels that is. */
import assert from "node:assert/strict";
import { test } from "bun:test";
import sharp from "sharp";

import { drawCanvasOriginalV1 } from "../../🎨️paint/🟦️.ts";

const WINDOW = [0.25, 0.5, 0.5, 0.25] as const;
const picture = () => {
  const data = new Uint8Array(400 * 200 * 3);
  for (let at = 0; at < data.length; at += 3) data.set([(at / 3) % 400 & 255, Math.floor(at / 1200), 7], at);
  return sharp(data, { raw: { width: 400, height: 200, channels: 3 } });
};

const recorder = () => {
  const drawn: { source: number[]; filter: string; alpha: number }[] = [];
  const state: Record<string, unknown> = { filter: "none", globalAlpha: 1 };
  const stack: Record<string, unknown>[] = [];
  const context = new Proxy(state, {
    get: (target, key: string) => {
      if (key === "save") return () => void stack.push({ ...target });
      if (key === "restore") return () => void Object.assign(target, stack.pop());
      if (key === "drawImage") return (_image: unknown, x: number, y: number, width: number, height: number) => void drawn.push({ source: [x, y, width, height], filter: target.filter as string, alpha: target.globalAlpha as number });
      return key in target ? target[key] : () => undefined;
    },
    set: (target, key: string, value) => ((target[key] = value), true),
  }) as unknown as CanvasRenderingContext2D;
  return { context, drawn };
};

test("the original is cut to the part the preview shows, gray and faded", async () => {
  const meta = await picture().png().toBuffer().then((bytes) => sharp(bytes).metadata());
  const original = { naturalWidth: meta.width!, naturalHeight: meta.height!, complete: true } as HTMLImageElement;
  const { context, drawn } = recorder();
  const layer = { image: { src: "data:preview", width: 10, height: 5, originalWindow: WINDOW }, documentOriginal: { linkId: "link", hash: "blake3:0", grayscale: true, opacity: 0.5 } };
  drawCanvasOriginalV1(context, layer, original, new Map());
  assert.equal(drawn.length, 1);
  assert.deepEqual([drawn[0]!.filter, drawn[0]!.alpha], ["grayscale(1)", 0.5]);
  const [left, top, width, height] = drawn[0]!.source;
  const cut = await picture().extract({ left: left!, top: top!, width: width!, height: height! }).raw().toBuffer();
  const expected = await picture().extract({ left: 100, top: 100, width: 200, height: 50 }).raw().toBuffer();
  assert.deepEqual(cut, expected);
});

test("a picture shown whole is drawn whole and unfiltered", () => {
  const original = { naturalWidth: 400, naturalHeight: 200, complete: true } as HTMLImageElement;
  const { context, drawn } = recorder();
  drawCanvasOriginalV1(context, { image: { src: "data:preview", width: 10, height: 5 }, documentOriginal: { linkId: "link", hash: "blake3:0" } }, original, new Map());
  assert.deepEqual([drawn[0]!.filter, drawn[0]!.alpha], ["none", 1]);
});
