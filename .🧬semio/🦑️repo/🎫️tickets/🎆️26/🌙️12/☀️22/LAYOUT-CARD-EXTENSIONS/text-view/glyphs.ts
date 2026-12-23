import { readFileSync, writeFileSync } from "node:fs";
import opentype from "opentype.js";

const [root, out] = process.argv.slice(2) as [string, string];
const card = `${root}/✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🔨️modules/🃏️card/🧩️extensions/🔤️text`;
const fonts = `${root}/🧰️framework/🔨️modules/🖼️assets/🔤️fonts`;
const faces: Record<string, string> = {
  "Layout Sans": `${root}/🧰️framework/🔨️modules/🖼️canvas/🖼️assets/🔤️MapLabelSans.ttf`,
  Anta: `${fonts}/🚀️anta/🏛️latin/📖️regular/🔤️outline.ttf`,
  "Kelly Slab": `${fonts}/🧱️kelly-slab/🏛️latin/📖️regular/🔤️outline.ttf`,
  "Share Tech Mono": `${fonts}/⌨️share-tech-mono/🏛️latin/📖️regular/🔤️outline.ttf`,
};
const chars = new Set([...readFileSync(`${card}/🧫️fixtures/🔣️cases.json`, "utf8"), ...readFileSync(`${card}/🦀️.rs`, "utf8"), ..."0123456789. #*"]);
const lines: string[] = [];
for (const [family, path] of Object.entries(faces)) {
  const bytes = readFileSync(path);
  const font = opentype.parse(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength));
  const scale = 1000 / font.unitsPerEm;
  lines.push(`F\t${family}\t${font.ascender * scale}\t${-font.descender * scale}`);
  for (const char of chars) {
    const glyph = font.charToGlyph(char);
    const found = glyph.index !== 0;
    const d = found
      ? glyph.getPath(0, 0, 1000).commands.map((c: any) => (c.type === "Z" ? "Z" : c.type === "C" ? `C ${c.x1} ${c.y1} ${c.x2} ${c.y2} ${c.x} ${c.y}` : c.type === "Q" ? `Q ${c.x1} ${c.y1} ${c.x} ${c.y}` : `${c.type} ${c.x} ${c.y}`)).join(";")
      : char.trim() ? "M 100 0;L 100 -700;L 900 -700;L 900 0;Z;M 160 -60;L 840 -60;L 840 -640;L 160 -640;Z" : "";
    lines.push(`G\t${char.codePointAt(0)}\t${found ? glyph.advanceWidth! * scale : char.trim() ? 1000 : 300}\t${d}`);
  }
}
writeFileSync(out, lines.join("\n"));
