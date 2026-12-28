/** 🧪️ Every unsupported BMP, TIFF and WebP variant reaches a person under its own fault code, in the decoder's own English and German sentence. */
import { describe, expect, it } from "bun:test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";

const editor = join(import.meta.dir, "../../..");
let root = import.meta.dir;
while (!Bun.file(join(root, "bunfig.toml")).size && dirname(root) !== root) root = dirname(root);
const pixels = join(root, "🧰️framework/🔨️modules/🔲️pixels");
const sources = ["🧇️bmp/📥️decode/🦀️.rs", "🗂️tiff/📥️decode/🦀️.rs", "🗂️tiff/📥️decode/🗜️stream/🦀️.rs", "🕸️webp/📥️decode/🦀️.rs", "🕸️webp/📥️decode/🌫️lossy/🦀️.rs", "🕸️webp/📥️decode/🪶️lossless/🦀️.rs"];
const refused = sources.flatMap((path) => [...readFileSync(join(pixels, path), "utf8").matchAll(/DecodeError::Unsupported\("([^"]+) \| ([^"]+)"\)/g)].map((match) => ({ en: match[1]!, de: match[2]! })))
  .concat([...readFileSync(join(pixels, "🌈️colour/🦀️.rs"), "utf8").matchAll(/Self::(?:Unsupported|Damaged) => "([^"]+) \| ([^"]+)",/g)].map((match) => ({ en: match[1]!, de: match[2]! })));
const ingress = readFileSync(join(editor, "🎞️reserved-import/🪜️base64/🦀️.rs"), "utf8");
const codes = [...ingress.match(/const UNSUPPORTED_REFUSAL_CODES[^=]*=\[(.*)\];/)![1]!.matchAll(/\("([^"]+)","([^"]+)"\)/g)].map((match) => ({ start: match[1]!, code: match[2]! }));
const notices = readFileSync(join(editor, "../🧬️schema/📢️fault-notices/🦀️.rs"), "utf8");

describe("unsupported image variants", () => {
  it("each have exactly one code", () => {
    expect(refused.length).toBe(codes.length);
    for (const { en } of refused) expect(codes.filter(({ start }) => en.startsWith(start))).toHaveLength(1);
  });

  for (const { en, de } of refused) {
    it(en, () => {
      const code = codes.find(({ start }) => en.startsWith(start))!.code;
      expect(notices).toContain(`("${code}", LocalizedLabel::native("${en}", "${de}")),`);
    });
  }
});
