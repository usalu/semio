import { expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "./document-export-fixture.json" with { type: "json" };
import { checkPdf, checkSvg, expected } from "./raster-document-export-gate.ts";

function fixturePdf(): Buffer {
  const rgb = Buffer.alloc(fixture.width * fixture.height * 3);
  for (let i = 0; i < fixture.width * fixture.height; i++) expected.copy(rgb, i * 3, i * 4, i * 4 + 3);
  const content = `q ${fixture.width} 0 0 ${fixture.height} 0 0 cm /Im0 Do Q`;
  const objects = [
    Buffer.from("<< /Type /Catalog /Pages 2 0 R >>"),
    Buffer.from("<< /Type /Pages /Kids [3 0 R] /Count 1 >>"),
    Buffer.from(`<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${fixture.width} ${fixture.height}] /Resources << /XObject << /Im0 4 0 R >> >> /Contents 5 0 R >>`),
    Buffer.concat([Buffer.from(`<< /Type /XObject /Subtype /Image /Width ${fixture.width} /Height ${fixture.height} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Length ${rgb.length} >>\nstream\n`), rgb, Buffer.from("\nendstream")]),
    Buffer.from(`<< /Length ${Buffer.byteLength(content)} >>\nstream\n${content}\nendstream`),
  ];
  const parts = [Buffer.from("%PDF-1.4\n")], offsets = [0];
  let length = parts[0]!.length;
  for (const [index, object] of objects.entries()) {
    offsets.push(length);
    const part = Buffer.concat([Buffer.from(`${index + 1} 0 obj\n`), object, Buffer.from("\nendobj\n")]);
    parts.push(part); length += part.length;
  }
  const entries = offsets.slice(1).map(offset => `${String(offset).padStart(10, "0")} 00000 n \n`).join("");
  parts.push(Buffer.from(`xref\n0 ${objects.length + 1}\n0000000000 65535 f \n${entries}trailer\n<< /Size ${objects.length + 1} /Root 1 0 R >>\nstartxref\n${length}\n%%EOF\n`));
  return Buffer.concat(parts);
}

test("document decoders accept independently assembled fixture and reject corruption", async () => {
  const png = await sharp(expected, { raw: { width: fixture.width, height: fixture.height, channels: 4 } }).png().toBuffer();
  const svg = Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${fixture.width}" height="${fixture.height}"><image width="${fixture.width}" height="${fixture.height}" href="data:image/png;base64,${png.toString("base64")}"/></svg>`);
  await checkSvg(svg);
  await checkPdf(fixturePdf());
  await expect(checkSvg(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="4" height="3"/>`))).rejects.toThrow();
  const bad = fixturePdf();
  const rgb = Buffer.alloc(fixture.width * fixture.height * 3);
  for (let i = 0; i < fixture.width * fixture.height; i++) expected.copy(rgb, i * 3, i * 4, i * 4 + 3);
  bad[bad.indexOf(rgb)] = 1;
  await expect(checkPdf(bad)).rejects.toThrow();
});
