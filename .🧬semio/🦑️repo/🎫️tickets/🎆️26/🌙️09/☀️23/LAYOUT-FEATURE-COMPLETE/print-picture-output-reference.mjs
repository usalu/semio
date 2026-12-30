/** 🖼️ Independent small reference files for smoke-testing the print picture reader. */
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { deflateSync } from "node:zlib";
import { zipSync } from "fflate";
import sharp from "sharp";

const [root, fixture, mode] = process.argv.slice(2);
assert.ok(root && fixture && (mode === undefined || mode === "--substitute-preview"));
const law = JSON.parse(await readFile(fixture, "utf8"));
await mkdir(root, { recursive: true });
law.placements.photo.source = [40, 40];
law.placements.photo.shown = [9.6, 9.6];
await writeFile(join(root, "fixture.json"), JSON.stringify(law));

function rgb(width, height) {
  const bytes = Buffer.alloc(width * height * 3);
  for (let at = 0; at < width * height; at++) {
    const color = (Math.floor((at % width) / 4) + Math.floor(Math.floor(at / width) / 6)) % 2 === 0;
    bytes.set(color ? [224, 36, 64] : [24, 80, 222], at * 3);
  }
  return bytes;
}

async function scene(key) {
  const { source: [width, height], shown: [w, h] } = law.placements[key];
  const body = rgb(width, height);
  const png = await sharp(body, { raw: { width, height, channels: 3 } }).withMetadata({ density: 300 }).png().toBuffer();
  const svg = Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${w}pt" height="${h}pt" viewBox="0 0 ${w} ${h}"><image width="${w}" height="${h}" href="data:image/png;base64,${png.toString("base64")}"/></svg>`);
  return { width, height, w, h, body, png, svg };
}

function stream(dict, bytes) {
  return Buffer.concat([Buffer.from(`<< ${dict} /Length ${bytes.length} >>\nstream\n`), bytes, Buffer.from("\nendstream")]);
}

function pdf(pages) {
  const objects = [Buffer.from("<< /Type /Catalog /Pages 2 0 R >>"), Buffer.from("<< /Type /Pages /Kids [3 0 R 6 0 R] /Count 2 >>")];
  for (const [index, original] of pages.entries()) {
    const { w, h } = original;
    const substitute = mode && original.width === 40;
    const { width, height, body } = substitute ? { width: 20, height: 20, body: rgb(20, 20) } : original;
    const id = 3 + index * 3;
    objects.push(Buffer.from(`<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${w} ${h}] /Resources << /XObject << /Im ${id + 2} 0 R >> >> /Contents ${id + 1} 0 R >>`));
    objects.push(stream("", Buffer.from(`q ${w} 0 0 ${h} 0 0 cm /Im Do Q`)));
    objects.push(stream(`/Type /XObject /Subtype /Image /ColorSpace /DeviceRGB /BitsPerComponent 8 /Width ${width} /Height ${height} /Filter /FlateDecode`, deflateSync(body)));
  }
  const bytes = [Buffer.from("%PDF-1.4\n")], xref = ["0000000000 65535 f \n"];
  let offset = bytes[0].length;
  for (const [index, body] of objects.entries()) {
    xref.push(`${String(offset).padStart(10, "0")} 00000 n \n`);
    const object = Buffer.concat([Buffer.from(`${index + 1} 0 obj\n`), body, Buffer.from("\nendobj\n")]);
    offset += object.length;
    bytes.push(object);
  }
  bytes.push(Buffer.from(`xref\n0 ${xref.length}\n${xref.join("")}trailer\n<< /Size ${xref.length} /Root 1 0 R >>\nstartxref\n${offset}\n%%EOF\n`));
  return Buffer.concat(bytes);
}

const [photo, badge] = await Promise.all(["photo", "badge"].map(scene));
for (const [order, pages] of [["photo-first", [photo, badge]], ["badge-first", [badge, photo]]]) {
  const archive = kind => zipSync(Object.fromEntries(pages.map((page, i) => [`print-page-0${i + 1}.${kind}`, page[kind]])));
  await Promise.all([
    writeFile(join(root, `print-${order}.pdf`), pdf(pages)),
    writeFile(join(root, `print-${order}-png.zip`), archive("png")),
    writeFile(join(root, `print-${order}-svg.zip`), archive("svg")),
  ]);
}
