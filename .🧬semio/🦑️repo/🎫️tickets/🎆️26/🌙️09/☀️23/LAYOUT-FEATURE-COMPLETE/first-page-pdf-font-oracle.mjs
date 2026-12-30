import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import {createCanvas, DOMMatrix, ImageData, Path2D} from "@napi-rs/canvas";
import opentype from "opentype.js";
import sharp from "sharp";
import {XMLParser} from "fast-xml-parser";
Object.assign(globalThis, {DOMMatrix, ImageData, Path2D});
const {getDocument} = await import("pdfjs-dist/legacy/build/pdf.mjs");

const [cut, exportRoot, descriptorFile] = process.argv.slice(2);
const source = join(cut, exportRoot, "📕️pdf-png-and-package-encoding");
const native = await readFile(join(source, "🦀️.rs"), "utf8");
const {PDF_UNICODE_PREFIX, PDF_UNICODE_SUFFIX, PDF_ENCODING_CMAP, pdfUnicodeRange, pdfUnicodeScalar} =
  await import(pathToFileURL(join(source, "🔤️unicode/🟦️.ts")).href);
const fontBytes = await readFile(join(cut, "🧰️framework/🔨️modules/🖼️canvas/🖼️assets/🔤️MapLabelSans.ttf"));
const font = opentype.parse(fontBytes.buffer.slice(fontBytes.byteOffset, fontBytes.byteOffset + fontBytes.byteLength));
const {head, hhea, os2} = font.tables;
const toGlyph = value => value * 1000 / font.unitsPerEm;
const bbox = [head.xMin, head.yMin, head.xMax, head.yMax].map(toGlyph);
const descriptorBox = [Math.floor(bbox[0]), Math.floor(bbox[1]), Math.ceil(bbox[2]), Math.ceil(bbox[3])];
const correctedMetrics = {
  fontName: font.names.postScriptName.en,
  bbox,
  ascent: toGlyph(hhea.ascender),
  descent: toGlyph(hhea.descender),
  capHeight: toGlyph(os2.sCapHeight),
};
const original = native.match(/b"(<< \/Type \/FontDescriptor [^"]+ >>)"/u)[1];
const cid = native.match(/b"(<< \/Type \/Font \/Subtype \/CIDFontType2 [^"]+ >>)"/u)[1];
assert.ok(Number(original.match(/\/FontBBox \[[^\]]+ ([\d.]+) [\d.]+\]/u)[1]) < bbox[2]);
assert.notEqual(original.match(/\/FontName \/([^ ]+)/u)[1], correctedMetrics.fontName);

const width = 400;
const height = 500;
const baseline = 50;
const label = "Hello layout";
const fontSize = 12;
const outline = font.getPath(label, 10, baseline, fontSize);
const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}pt" height="${height}pt" viewBox="0 0 ${width} ${height}"><rect width="100%" height="100%" fill="white"/>${outline.toSVG(6)}</svg>`;
const {svg: parsed} = new XMLParser({ignoreAttributes: false}).parse(svg);
assert.deepEqual([parsed["@_width"], parsed["@_height"], parsed["@_viewBox"]], ["400pt", "500pt", "0 0 400 500"]);
function inkBounds(rgba) {
  let left = width, top = height, right = -1, bottom = -1, count = 0;
  for (let at = 0; at < rgba.length; at += 4) {
    if (rgba[at] >= 250) continue;
    const pixel = at / 4;
    const x = pixel % width;
    const y = Math.floor(pixel / width);
    left = Math.min(left, x); top = Math.min(top, y); right = Math.max(right, x); bottom = Math.max(bottom, y);
    count += 1;
  }
  return {bounds: [left, top, right, bottom], count};
}

const svgInk = inkBounds(await sharp(Buffer.from(svg), {density: 72}).ensureAlpha().raw().toBuffer());
const pngCanvas = createCanvas(width, height);
const pngContext = pngCanvas.getContext("2d");
pngContext.fillStyle = "white";
pngContext.fillRect(0, 0, width, height);
pngContext.fillStyle = "black";
pngContext.fill(new Path2D(outline.toPathData(6)));
const png = await sharp(pngCanvas.toBuffer("image/png")).withMetadata({density: 72}).png().toBuffer();
const pngInk = inkBounds(await sharp(png).ensureAlpha().raw().toBuffer());
const pngSize = await sharp(png).metadata();
assert.deepEqual([pngSize.width, pngSize.height, pngSize.density], [width, height, 72]);

let previous = [0, 0];
const path = outline.commands.map(command => {
  const end = [command.x, height - command.y];
  switch (command.type) {
    case "M": previous = end; return `${end.join(" ")} m`;
    case "L": previous = end; return `${end.join(" ")} l`;
    case "C": previous = end; return `${command.x1} ${height - command.y1} ${command.x2} ${height - command.y2} ${end.join(" ")} c`;
    case "Q": {
      const control = [command.x1, height - command.y1];
      const first = previous.map((at, index) => at + (control[index] - at) * 2 / 3);
      const second = end.map((at, index) => at + (control[index] - at) * 2 / 3);
      previous = end;
      return `${first.join(" ")} ${second.join(" ")} ${end.join(" ")} c`;
    }
    default: return "h";
  }
}).join("\n");
const utf16Family = Buffer.from("Layout Sans", "utf16le").swap16().toString("hex").toUpperCase();
const scale = font.getAdvanceWidth(label, fontSize) * 100 / label.length / fontSize;
const content = `/SemioLayoutText << /SemioFontFamily <FEFF${utf16Family}> /SemioFontWeight 400 /SemioItalic false >> BDC\nBT /F1 ${fontSize} Tf 3 Tr ${scale} Tz 1 0 0 1 10 ${height - baseline} Tm <${[...label].map(pdfUnicodeScalar).join("")}> Tj ET\n0 0 0 rg\n${path}\nf\nEMC`;
const toUnicode = PDF_UNICODE_PREFIX + Array.from({length: 1026}, (_, i) => pdfUnicodeRange(i)).join("") + PDF_UNICODE_SUFFIX;

function stream(bytes, metadata = "") {
  const body = Buffer.from(bytes);
  return Buffer.concat([Buffer.from(`<< /Length ${body.length} ${metadata} >>\nstream\n`), body, Buffer.from("\nendstream")]);
}

function witness(fontName, descriptor) {
  const objects = [
    "<< /Type /Catalog /Pages 2 0 R >>",
    "<< /Type /Pages /Kids [7 0 R] /Count 1 >>",
    `<< /Type /Font /Subtype /Type0 /BaseFont /${fontName} /Encoding 11 0 R /ToUnicode 10 0 R /DescendantFonts [4 0 R] >>`,
    cid.replace("/BaseFont /LayoutSans", "/BaseFont /" + fontName), descriptor,
    stream(fontBytes, `/Length1 ${fontBytes.length}`),
    `<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${width} ${height}] /Resources << /Font << /F1 3 0 R >> >> /Contents 8 0 R >>`,
    stream(content), "<< >>", stream(toUnicode), stream(PDF_ENCODING_CMAP),
  ];
  const pieces = [Buffer.from("%PDF-1.4\n")];
  const offsets = [0];
  let length = pieces[0].length;
  for (const [index, object] of objects.entries()) {
    offsets.push(length);
    const bytes = Buffer.concat([Buffer.from(`${index + 1} 0 obj\n`), Buffer.from(object), Buffer.from("\nendobj\n")]);
    pieces.push(bytes);
    length += bytes.length;
  }
  pieces.push(Buffer.from(`xref\n0 ${offsets.length}\n0000000000 65535 f \n${offsets.slice(1).map(offset => offset.toString().padStart(10, "0") + " 00000 n \n").join("")}trailer\n<< /Size ${offsets.length} /Root 1 0 R >>\nstartxref\n${length}\n%%EOF\n`));
  return new Uint8Array(Buffer.concat(pieces));
}

async function observe(pdfBytes) {
  const pdf = await getDocument({data: pdfBytes, fontExtraProperties: true, disableFontFace: true, useSystemFonts: false}).promise;
  try {
    const page = await pdf.getPage(1);
    assert.deepEqual(page.view, [0, 0, width, height]);
    const text = await page.getTextContent({includeMarkedContent: true});
    assert.equal(text.items.map(item => item.str || "").join(""), label);
    assert.equal(text.items.find(item => item.tag)?.tag, "SemioLayoutText");
    const span = text.items.find(item => item.str);
    const canvas = createCanvas(width, height);
    const context = canvas.getContext("2d");
    await page.render({canvasContext: context, viewport: page.getViewport({scale: 1}), background: "rgba(0,0,0,0)"}).promise;
    const fontObject = page.commonObjs.get(span.fontName);
    return {
      metrics: text.styles[span.fontName],
      textWidth: span.width, textHeight: span.height,
      observerFont: {name: fontObject.name, bbox: fontObject.bbox, missingFile: fontObject.missingFile, dataBytes: fontObject.data?.length},
      blankPixel: [...context.getImageData(0, 0, 1, 1).data],
      ink: inkBounds(context.getImageData(0, 0, width, height).data),
    };
  } finally {
    await pdf.destroy();
  }
}

const modified = original
  .replace("/LayoutSans", "/" + correctedMetrics.fontName)
  .replace(/\/FontBBox \[[^\]]+\]/u, "/FontBBox [" + descriptorBox.join(" ") + "]")
  .replace(/\/Ascent [^ ]+/u, "/Ascent " + correctedMetrics.ascent)
  .replace(/\/Descent [^ ]+/u, "/Descent " + correctedMetrics.descent)
  .replace(/\/CapHeight [^ ]+/u, "/CapHeight " + correctedMetrics.capHeight);
const pinned = await observe(witness("LayoutSans", original));
const descriptor = descriptorFile ? (await readFile(descriptorFile, "utf8")).trim() : modified;
assert.equal(descriptor, modified);
const corrected = await observe(witness(correctedMetrics.fontName, descriptor));
assert.deepEqual(corrected.observerFont.bbox, descriptorBox);
assert.equal(corrected.observerFont.name, correctedMetrics.fontName);
const pngCorner = await sharp(png).ensureAlpha().extract({left: 0, top: 0, width: 1, height: 1}).raw().toBuffer();
assert.deepEqual([...pngCorner], [255, 255, 255, 255]);
assert.deepEqual(pinned.blankPixel, [...pngCorner]);
assert.deepEqual(pinned.ink, corrected.ink);
for (const ink of [svgInk, pngInk]) {
  assert.ok(ink.bounds.every((coordinate, index) => Math.abs(coordinate - pinned.ink.bounds[index]) <= 1));
}
console.log(JSON.stringify({pdfBox: [0, 0, width, height], svgDimensions: [parsed["@_width"], parsed["@_height"]], svgInk, png: {width: pngSize.width, height: pngSize.height, dpi: pngSize.density, blankPixel: [...pngCorner], ink: pngInk}, pinned, corrected, correctedMetrics, descriptorBox}, null, 2));
