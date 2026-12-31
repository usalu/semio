/** 🧪️ Records the current preview decoder's source-pixel admission without decoding a huge image. */
import { expect, test } from "bun:test";
import { decodePendingPictureV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🫥️pending-picture/🟦️.ts";

test("the existing preview decoder admits a 100000 by 100000 source to the browser decoder", async () => {
  const head = new Uint8Array(33), view = new DataView(head.buffer);
  head.set([137,80,78,71,13,10,26,10]); view.setUint32(8,13); view.setUint32(12,0x49484452); view.setUint32(16,100000); view.setUint32(20,100000);
  let calls = 0; const old = globalThis.createImageBitmap;
  globalThis.createImageBitmap = (async (_source: unknown, options: ImageBitmapOptions) => { calls++; expect(options.resizeWidth).toBe(1024); return {width:1024,height:1024,close() {}} as ImageBitmap; }) as typeof createImageBitmap;
  try { const result = await decodePendingPictureV1(new File([head], "header.png", {type:"image/png"}), () => true); expect(calls).toBe(1); expect(result?.width).toBe(100000); expect(result?.height).toBe(100000); }
  finally { globalThis.createImageBitmap = old; }
});
