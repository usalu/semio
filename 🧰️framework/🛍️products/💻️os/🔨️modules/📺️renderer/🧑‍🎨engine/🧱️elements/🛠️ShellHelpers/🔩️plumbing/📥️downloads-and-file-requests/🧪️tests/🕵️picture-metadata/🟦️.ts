/** 🕵️ A picked, pasted or dropped picture leaves the shell reader without its private metadata: passes with list `picture-shell-readers`. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import { readSelectedFilesBoundedV1 } from "../../🟦️.ts";

const MARKER = "TRACE-OWNER-4711";

test("no stored byte of a read picture holds the metadata marker", async () => {
  for (const [type, format] of [["image/jpeg", "jpeg"], ["image/png", "png"], ["image/webp", "webp"]] as const) {
    const source = await sharp({ create: { width: 8, height: 4, channels: 3, background: "#336699" } }).withExif({ IFD0: { Copyright: MARKER } })[format]().toBuffer();
    expect(source.includes(MARKER)).toBe(true);
    const [read] = await readSelectedFilesBoundedV1([new File([source], "photo", { type })], "dataUrl", 1 << 20, { signal: new AbortController().signal, progress: () => {} });
    const stored = Buffer.from(read!.contents.split(",")[1]!, "base64");
    expect(stored.includes(MARKER)).toBe(false);
    expect((await sharp(stored).metadata()).width).toBe(8);
  }
});
