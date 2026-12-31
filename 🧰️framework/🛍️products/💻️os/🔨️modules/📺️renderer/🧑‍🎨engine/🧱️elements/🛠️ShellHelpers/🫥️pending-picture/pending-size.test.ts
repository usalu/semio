import { File } from "node:buffer";
import { afterEach, expect, test, vi } from "vitest";
import { decodePendingPictureV1 } from "./🟦️.ts";
afterEach(() => vi.unstubAllGlobals());
test.each([[4000, 3000, 768], [3000, 4000, 768], [200, 100, 100]])("bounds either orientation of %i by %i", async (width, height, expected) => {
  const head = new Uint8Array(33); const view = new DataView(head.buffer);
  view.setUint32(0, 0x89504e47); view.setUint32(4, 0x0d0a1a0a); view.setUint32(8, 13); view.setUint32(12, 0x49484452); view.setUint32(16, width); view.setUint32(20, height);
  const file = new File([head], "photo.png", { type: "image/png" });
  file.slice = () => ({ arrayBuffer: async () => head.buffer }) as unknown as Blob;
  const decode = vi.fn(async () => ({ width: expected, height: expected, close() {} }));
  vi.stubGlobal("createImageBitmap", decode);
  await decodePendingPictureV1(file, () => true);
  expect(decode).toHaveBeenCalledWith(file, { resizeWidth: expected, resizeQuality: "medium" });
});
