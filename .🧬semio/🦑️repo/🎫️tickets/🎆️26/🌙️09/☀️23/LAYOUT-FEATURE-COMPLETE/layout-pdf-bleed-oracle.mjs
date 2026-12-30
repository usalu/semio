/** 📰️ Renders the PDF bleed fixture with PDF.js and compares it with an independent canvas reference. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join } from "node:path";
import { createCanvas, PDFDocument } from "@napi-rs/canvas";
import Ajv from "ajv";
import { getDocument } from "pdfjs-dist/legacy/build/pdf.mjs";

const { createCanvas: createPdfCanvas } = createRequire(import.meta.resolve("pdfjs-dist/legacy/build/pdf.mjs"))("@napi-rs/canvas");
const [mode, input, ...flags] = process.argv.slice(2);
const standalone = mode === "--standalone" || mode === "--standalone-writer";
assert.ok((standalone || mode === "--writer" || mode === "--exported") && input && flags.every(x => x === "--trimmed-forms"));
const editor = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const read = file => readFile(file, "utf8");
const fixture = JSON.parse(await read(join(editor, "⚙️engine/📤️export/🧪️tests/🗂️pages/bleed.json")));
const schema = JSON.parse(await read(join(editor, "🎮️commands/📕️export-pdf/🧬️schema/🔣️.json")));
const validate = new Ajv().compile(schema);
for (const item of fixture.cases) assert.ok(validate(item.input), item.id);
for (const item of fixture.invalidInputs) assert.equal(validate(item), false, JSON.stringify(item));

function writerFragment(source, anchor) {
  const line = source.split("\n").find(row => row.includes(anchor) && row.includes("format_args!"));
  const template = line?.match(/format_args!\(("(?:[^"\\]|\\.)*")/u)?.[1];
  assert.ok(template, `missing writer fragment ${anchor}`);
  const raw = JSON.parse(template);
  return replacements => raw.replace(/\{([a-z_]+)\}/giu, (original, key) => {
    assert.ok(Object.hasOwn(replacements, key), `unbound PDF writer field ${original}`);
    return String(replacements[key]);
  });
}

function trimLocalBox(width, height, points) {
  return `[${-points} ${-points} ${width + points} ${height + points}]`;
}

function writeObjects(objects) {
  let pdf = "%PDF-1.4\n";
  const offsets = [0];
  for (const [at, text] of objects.entries()) {
    offsets.push(Buffer.byteLength(pdf));
    pdf += `${at + 1} 0 obj\n${text}\nendobj\n`;
  }
  const start = Buffer.byteLength(pdf);
  pdf += `xref\n0 ${offsets.length}\n0000000000 65535 f \n`;
  for (const offset of offsets.slice(1)) pdf += `${String(offset).padStart(10, "0")} 00000 n \n`;
  pdf += `trailer\n<< /Size ${offsets.length} /Root 1 0 R >>\nstartxref\n${start}\n%%EOF\n`;
  return Buffer.from(pdf);
}

function writerPdf(source, choice, trimForms, pages = fixture.pages) {
  const pageHeader = writerFragment(source, "/MediaBox");
  const clip = writerFragment(source, " re W n 1 0 0 1 ");
  const formHeader = writerFragment(source, "/Subtype /Form /BBox");
  const objects = ["<< /Type /Catalog /Pages 2 0 R >>", ""];
  const kids = [];
  const points = choice.input.bleedPoints ?? 0;
  for (const page of pages) {
    const id = objects.length + 1;
    const { width, height, rectangle: [x, y, w, h], rgb } = page;
    const mediaWidth = width + 2 * points;
    const mediaHeight = height + 2 * points;
    const media = `[0 0 ${mediaWidth} ${mediaHeight}]`;
    const trim = `[${points} ${points} ${width + points} ${height + points}]`;
    const owner = pageHeader({ id, media, bleed: media, trim, fonts: 0 }).split("\n")[1]
      .replace(/\/Font (?:0 0 R|<<[^>]+>>) /u, "");
    const form = formHeader({ id: id + 2, form_bbox: trimLocalBox(width, height, trimForms ? 0 : points) }).split("\n")[1];
    const start = points ? clip({ inset: 0, width: mediaWidth, height: mediaHeight, offset: points }) : "";
    const body = `${start}q /Fm0 Do Q\n${points ? "Q\n" : ""}`;
    const drawing = `${rgb.map(x => x / 255).join(" ")} rg ${x} ${height - y - h} ${w} ${h} re f\n`;
    kids.push(`${id} 0 R`);
    objects.push(`${owner} /Fm0 ${id + 2} 0 R >> >> /Contents ${id + 1} 0 R >>`);
    objects.push(`<< /Length ${Buffer.byteLength(body)} >>\nstream\n${body}endstream`);
    objects.push(`${form} >> >> /Length ${Buffer.byteLength(drawing)} >>\nstream\n${drawing}endstream`);
  }
  objects[1] = `<< /Type /Pages /Kids [${kids.join(" ")}] /Count ${kids.length} >>`;
  return writeObjects(objects);
}

function compareBox(actual, expected) {
  assert.equal(actual.length, expected.length);
  for (const [at, value] of actual.entries()) assert.ok(Math.abs(value - expected[at]) < 1e-8, `${actual} ≠ ${expected}`);
}

function skiaPdf(choice) {
  const pdf = new PDFDocument();
  const offset = choice.input.bleedPoints ?? 0;
  for (const [index, page] of fixture.pages.entries()) {
    const [,, width, height] = choice.boxes[index].media;
    const ctx = pdf.beginPage(width * 8, height * 8);
    ctx.scale(8, 8);
    ctx.fillStyle = `rgb(${page.rgb.join(",")})`;
    const [x, y, w, h] = page.rectangle;
    ctx.fillRect(x + offset, y + offset, w, h);
    pdf.endPage();
  }
  return Buffer.from(pdf.close());
}

async function proof(bytes, choice, checkBoxes = true) {
  const dictionaries = [...bytes.toString("latin1").matchAll(/\/Type \/Page\b[^]*?(?=endobj)/gu)].map(match => match[0]);
  const loading = getDocument({ data: new Uint8Array(bytes), useSystemFonts: false, stopAtErrors: true });
  try {
    const pdf = await loading.promise;
    assert.equal(pdf.numPages, fixture.pages.length);
    if (checkBoxes) assert.equal(dictionaries.length, fixture.pages.length);
    for (const [index, reference] of fixture.pages.entries()) {
      if (checkBoxes) for (const [name, field] of [["MediaBox", "media"], ["TrimBox", "trim"], ["BleedBox", "bleed"]]) {
        const found = dictionaries[index].match(new RegExp(`/${name}\\s*\\[([^\\]]+)\\]`, "u"));
        assert.ok(found, `${choice.id}/${index}: missing ${name}`);
        compareBox(found[1].trim().split(/\s+/u).map(Number), choice.boxes[index][field]);
      }
      const page = await pdf.getPage(index + 1);
      const units = checkBoxes ? 1 : 8;
      compareBox(page.view.map(value => value / units), choice.boxes[index].media);
      const viewport = page.getViewport({ scale: 8 / units });
      const actual = createPdfCanvas(Math.ceil(viewport.width), Math.ceil(viewport.height));
      const expected = createCanvas(actual.width, actual.height);
      const [x, y, width, height] = reference.rectangle;
      const offset = choice.input.bleedPoints ?? 0;
      const expectedContext = expected.getContext("2d");
      expectedContext.fillStyle = "#fff";
      expectedContext.fillRect(0, 0, expected.width, expected.height);
      expectedContext.scale(8, 8);
      expectedContext.fillStyle = `rgb(${reference.rgb.join(",")})`;
      expectedContext.fillRect(x + offset, y + offset, width, height);
      await page.render({ canvasContext: actual.getContext("2d"), viewport, background: "rgb(255,255,255)" }).promise;
      for (const [x, y, painted] of choice.samples[index]) {
        const pixel = canvas => Array.from(canvas.getContext("2d").getImageData(Math.floor(x * 8), Math.floor(y * 8), 1, 1).data);
        const expectedPixel = pixel(expected);
        assert.deepEqual(expectedPixel, [...(painted ? reference.rgb : [255, 255, 255]), 255], `wrong fixture sample ${choice.id}/${index} at ${x},${y}`);
        assert.deepEqual(pixel(actual), expectedPixel, `wrong PDF paint ${choice.id}/${index} at ${x},${y}`);
      }
    }
  } finally {
    await loading.destroy();
  }
}

function inspectPageBoxes(bytes) {
  const info = execFileSync(process.env.SEMIO_PDFINFO ?? "pdfinfo", ["-box", "-"], {
    input: bytes, encoding: "utf8", timeout: 20_000, env: { ...process.env, LC_ALL: "C" },
  });
  assert.match(info, /^Pages:\s+1\s*$/mu, "Standalone Blank export must contain one page");
  const boxes = {};
  for (const [name, field] of [["MediaBox", "media"], ["TrimBox", "trim"], ["BleedBox", "bleed"]]) {
    const row = info.match(new RegExp(`^\\s*(?:Page\\s+1\\s+)?${name}:\\s*(.+)$`, "mu"));
    assert.ok(row, `Poppler did not read ${name}`);
    const coords = row[1].trim().split(/\s+/u).map(Number);
    assert.ok(coords.length === 4 && coords.every(Number.isFinite), row[0]);
    boxes[field] = coords;
  }
  return boxes;
}

async function standaloneProof(bytes, reference, choice) {
  const { width, height, rgb } = reference;
  const { points, samples } = choice;
  const media = [0, 0, width + 2 * points, height + 2 * points];
  const trim = [points, points, width + points, height + points];
  const expected = { media, trim, bleed: media };
  const [left, top, rectWidth, rectHeight] = reference.rectangle;
  const boxes = inspectPageBoxes(bytes);
  for (const [name, values] of Object.entries(boxes)) {
    assert.ok(values.every((value, i) => Math.abs(value - expected[name][i]) < 0.011),
      `${choice.id} ${name}: Poppler read ${values}, expected ${expected[name]}`);
  }
  const task = getDocument({ data: new Uint8Array(bytes), useSystemFonts: false, stopAtErrors: true });
  try {
    const pdf = await task.promise;
    assert.equal(pdf.numPages, 1);
    const page = await pdf.getPage(1);
    assert.ok(page.view.every((value, i) => Math.abs(value - media[i]) < 0.0001), "PDF.js effective page size");
    const scale = 2;
    const viewport = page.getViewport({ scale });
    const canvas = createPdfCanvas(Math.ceil(viewport.width), Math.ceil(viewport.height));
    const context = canvas.getContext("2d");
    await page.render({ canvasContext: context, viewport, background: "rgb(255,255,255)" }).promise;
    return samples.map(({ at: [x, y], painted }) => {
      assert.ok(x >= 0 && y >= 0 && x < media[2] && y < media[3]);
      assert.equal(painted, x > left + points && x < left + points + rectWidth &&
        y > top + points && y < top + points + rectHeight, "Fixture sample classification");
      const pixel = Array.from(context.getImageData(Math.floor(x * scale), Math.floor(y * scale), 1, 1).data);
      const expectedPixel = [...(painted ? rgb : [255, 255, 255]), 255];
      assert.ok(pixel.every((value, i) => Math.abs(value - expectedPixel[i]) <= 1),
        `${choice.id} PDF paint at (${x}, ${y}): ${pixel}, expected ${expectedPixel}`);
      return { x, y, pixel };
    });
  } finally {
    await task.destroy();
  }
}

const source = mode === "--writer" || mode === "--standalone-writer" ? await read(join(input, editor, "⚙️engine/📤️export/📕️pdf-png-and-package-encoding/🦀️.rs")) : null;
if (standalone) {
  const browser = JSON.parse(await read(new URL("./pages-pdf-bleed.json", import.meta.url)));
  const [width, height] = browser.trimMillimetres.map(mm => mm * 72 / 25.4);
  const reference = { width, height, rectangle: [...browser.rectangle.position, ...browser.rectangle.size], rgb: browser.rectangle.rgb };
  for (const locale of browser.locales) {
    for (const choice of browser.choices) {
      assert.ok(validate({ bleedPoints: choice.points }));
      const bytes = source === null
        ? await readFile(join(input, `${choice.id}-${locale.id}.pdf`))
        : writerPdf(source, { input: { bleedPoints: choice.points } }, flags.includes("--trimmed-forms"), [reference]);
      const samples = await standaloneProof(bytes, reference, choice);
      console.log(JSON.stringify({ locale: locale.id, choice: choice.id, boxes: "Poppler", samples }));
    }
  }
} else {
  for (const choice of fixture.cases) {
    const bytes = source === null ? await readFile(join(input, `${choice.id}.pdf`)) : writerPdf(source, choice, flags.includes("--trimmed-forms"));
    await proof(bytes, choice);
    await proof(skiaPdf(choice), choice, false);
  }
  console.log("PDF.js checked both mixed-size pages, all three boxes, and 20 trim and bleed paint samples");
}
