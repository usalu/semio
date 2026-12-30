/** 🕵️ A picked, pasted or dropped picture leaves the shell reader without its private metadata: passes with list `picture-shell-readers`. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import { readSelectedFilesBoundedV1 } from "../../🟦️.ts";
import pictureMime from "./picture-mime.json" with { type: "json" };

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

for (const row of pictureMime) {
  test(row.name, async () => {
    const format = row.format as "png" | "jpeg" | "gif" | "webp" | undefined;
    const source = format === undefined
      ? Buffer.from(row.text ?? "")
      : await sharp({ create: { width: 7, height: 5, channels: 3, background: "#336699" } })[format]().toBuffer();
    const file = new File([source], row.fileName);
    Object.defineProperty(file, "type", { value: row.declared });
    const control = {
      signal: new AbortController().signal,
      progress: () => {},
      accept: row.accept,
    };
    const [opened] = await readSelectedFilesBoundedV1([file], "dataUrl", 1 << 20, control);
    expect(opened!.name).toBe(row.fileName);
    const header = "data:" + row.expected + ";base64,";
    expect(opened!.contents.slice(0, opened!.contents.indexOf(",") + 1)).toBe(header);
    const bytes = Buffer.from(opened!.contents.slice(header.length), "base64");
    if (format === undefined) expect(bytes.equals(source)).toBe(true);
    else {
      const decoded = await sharp(bytes).metadata();
      expect([decoded.format, decoded.width, decoded.height]).toEqual([format, 7, 5]);
    }
  });
}

test("uses byte-array base64 for each bounded model range when the browser supports it", async () => {
  const block = 64 * 24 * 1024;
  const source = Buffer.alloc(block * 2 + 5);
  for (let i = 0; i < source.length; i++) source[i] = (i * 13 + 251) & 255;
  source.write("glTF");
  const file = new File([source], "scene.glb", { type: "model/gltf-binary" });
  const expected = "data:model/gltf-binary;base64," + source.toString("base64");
  const arrays = Uint8Array.prototype as Uint8Array & { toBase64?: () => string };
  const existing = Object.getOwnPropertyDescriptor(arrays, "toBase64");
  const ranges: number[] = [];
  const progress: number[] = [];
  const control = {
    signal: new AbortController().signal,
    progress: () => {},
    preparation: (phase: { phase: string; completed?: number }) => {
      if (phase.phase === "encoding") progress.push(phase.completed!);
    },
  };
  try {
    Object.defineProperty(arrays, "toBase64", { configurable: true, value: function (this: Uint8Array) {
      ranges.push(this.byteLength);
      return Buffer.from(this).toString("base64");
    } });
    const [native] = await readSelectedFilesBoundedV1([file], "dataUrl", 4 * block, control);
    expect(native!.contents).toBe(expected);
    expect(ranges).toEqual([block, block, 5]);
    expect(progress).toEqual([0, block, block * 2, source.length]);
    const cancel = new AbortController();
    const reason = new DOMException("Drop retired", "AbortError");
    ranges.length = 0;
    await expect(readSelectedFilesBoundedV1([file], "dataUrl", 4 * block, {
      signal: cancel.signal, progress: () => {},
      preparation: phase => {
        if (phase.phase === "encoding" && phase.completed === block) cancel.abort(reason);
      },
    })).rejects.toBe(reason);
    expect(ranges).toEqual([block]);
    Object.defineProperty(arrays, "toBase64", { configurable: true, value: undefined });
    progress.length = 0;
    const [fallback] = await readSelectedFilesBoundedV1([file], "dataUrl", 4 * block, control);
    expect(fallback!.contents).toBe(expected);
    expect(progress).toEqual([0, block, block * 2, source.length]);
  } finally {
    if (existing === undefined) Reflect.deleteProperty(arrays, "toBase64");
    else Object.defineProperty(arrays, "toBase64", existing);
  }
});
