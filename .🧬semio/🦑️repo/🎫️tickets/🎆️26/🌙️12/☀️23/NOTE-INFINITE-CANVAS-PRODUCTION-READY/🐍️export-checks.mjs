/** 🔬️ Byte-level checks of every note export format, each against a third-party reader where one is installed (pngjs, pdf.js,
 * jsdom). `node 🐍️export-checks.mjs --self-test` proves the checks on generated and repository files, good and broken. */
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { PNG } from "pngjs";
import { JSDOM } from "jsdom";
import { workspace } from "./🐍️journey-lib.mjs";

const need = (condition, message) => {
  if (!condition) throw new Error(message);
};
const decode = (bytes) => new TextDecoder("utf-8", { fatal: true }).decode(bytes);
const words = (text, expected) => {
  for (const word of expected) need(text.includes(word), `the export misses ${JSON.stringify(word)}`);
};

function png(bytes) {
  need(Buffer.from(bytes.subarray(0, 8)).equals(Buffer.from([137, 80, 78, 71, 13, 10, 26, 10])), "no PNG signature");
  const image = PNG.sync.read(Buffer.from(bytes));
  const colours = new Set();
  for (let at = 0; at < image.data.length && colours.size < 3; at += 4) colours.add(image.data.readUInt32BE(at));
  need(colours.size > 1, "the picture is one flat colour");
  return { width: image.width, height: image.height };
}

function xml(bytes, root) {
  const document = new new JSDOM("").window.DOMParser().parseFromString(decode(bytes), "image/svg+xml");
  need(!document.querySelector("parsererror"), `not well-formed XML: ${document.querySelector("parsererror")?.textContent.slice(0, 200)}`);
  need(document.documentElement.localName === root, `root is ${document.documentElement.localName}`);
  return document;
}

function svg(bytes, expected) {
  const root = xml(bytes, "svg").documentElement;
  const box = (root.getAttribute("viewBox") ?? "").split(/[ ,]+/).map(Number);
  need((box.length === 4 && box[2] > 0 && box[3] > 0) || Number.parseFloat(root.getAttribute("width")) > 0, "no size");
  const shapes = root.querySelectorAll("path, rect, text, line, polyline, polygon, circle, ellipse, image").length;
  need(shapes > 0, "no shapes");
  const text = root.textContent;
  for (const word of expected) need(text.includes(word) || text.replace(/\s+/g, "").includes(word.replace(/\s+/g, "")), `the drawing misses the text ${JSON.stringify(word)}`);
  return { viewBox: box, shapes };
}

async function pdf(bytes, expected) {
  const head = Buffer.from(bytes.subarray(0, 8)).toString("latin1");
  need(/^%PDF-1\.\d/.test(head), `no PDF header: ${head}`);
  need(Buffer.from(bytes.subarray(-1024)).toString("latin1").includes("%%EOF"), "no %%EOF");
  const { getDocument } = await import("pdfjs-dist/legacy/build/pdf.mjs");
  const task = getDocument({ data: new Uint8Array(bytes), verbosity: 0, stopAtErrors: true });
  const document = await task.promise;
  need(document.numPages >= 1, "no page");
  const page = await document.getPage(1);
  const [x0, y0, x1, y1] = page.view;
  need(x1 > x0 && y1 > y0, "empty page box");
  const operators = (await page.getOperatorList()).fnArray.length;
  need(operators > 0, "the page draws nothing");
  const text = (await page.getTextContent()).items.map((item) => item.str).join("");
  for (const word of expected) need(text.replace(/\s+/g, "").includes(word.replace(/\s+/g, "")), `the page misses the text ${JSON.stringify(word)}`);
  const result = { pages: document.numPages, width: x1 - x0, height: y1 - y0, operators };
  await task.destroy();
  return result;
}

function delimited(bytes, separator, expected) {
  const text = decode(bytes);
  words(text, expected);
  const rows = text.trimEnd().split(/\r?\n/);
  need(rows.length >= 2 && rows[0].includes(separator), "no header and rows");
  return { rows: rows.length };
}

function dxf(bytes) {
  const lines = decode(bytes).trimEnd().split(/\r?\n/);
  need(lines.length % 2 === 0, "group codes and values are not paired");
  for (let at = 0; at < lines.length; at += 2) need(/^\s*\d+\s*$/.test(lines[at]), `line ${at + 1} is no group code: ${lines[at]}`);
  need(lines.some((line) => line.trim() === "ENTITIES"), "no ENTITIES section");
  need(lines.at(-1).trim() === "EOF", "no EOF");
  return { pairs: lines.length / 2 };
}

function dwg(bytes) {
  const version = Buffer.from(bytes.subarray(0, 6)).toString("latin1");
  need(version === "AC1024", `DWG version is ${version}`);
  need(bytes.length > 1024, "too short for a drawing");
  return { version };
}

/** ✅️ Throws with the reason when the bytes are not a valid export of `format`; `expected` are words the file must carry. */
export async function checkExport(format, bytes, expected = []) {
  need(bytes.length > 0, "empty file");
  switch (format) {
    case "png":
      return png(bytes);
    case "svg":
      return svg(bytes, expected);
    case "pdf":
      return pdf(bytes, expected);
    case "csv":
      return delimited(bytes, ",", expected);
    case "tsv":
      return delimited(bytes, "\t", expected);
    case "dxf":
      return dxf(bytes);
    case "dwg":
      return dwg(bytes);
    case "json": {
      const document = JSON.parse(decode(bytes));
      need(document.schema === "note.document" && Array.isArray(document.blocks), `not a note document: ${document.schema}`);
      words(JSON.stringify(document), expected);
      return { blocks: document.blocks.length };
    }
    case "html": {
      const text = decode(bytes);
      const { document } = new JSDOM(text).window;
      need(/^\s*<!doctype html>/i.test(text) && document.body.children.length > 0, "not an HTML page with content");
      words(document.body.textContent, expected);
      return { elements: document.body.querySelectorAll("*").length };
    }
    default: {
      const text = decode(bytes);
      words(text, expected);
      return { characters: text.length };
    }
  }
}

/** 📇️ Id, extension and menu labels of every format, read from the command that offers them. */
export function exportFormats() {
  const path = "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/💾️save-download/🦀️.rs";
  return [...readFileSync(join(workspace, path), "utf8").matchAll(/NoteExportFormat \{ id: "([^"]+)", label_en: "([^"]+)", label_de: "([^"]+)", extension: "([^"]+)"/g)].map(([, id, en, de, extension]) => ({ id, en, de, extension }));
}

async function selfTest() {
  let failed = 0;
  const test = async (label, format, bytes, good, expected = []) => {
    const error = await checkExport(format, bytes, expected).then(() => null, (reason) => String(reason.message).slice(0, 160));
    const pass = good ? !error : Boolean(error);
    failed += pass ? 0 : 1;
    console.log(`${pass ? "PASS" : "FAIL"} ${label}${error ? ` (${error})` : ""}`);
  };
  const picture = new PNG({ width: 4, height: 3 });
  picture.data.fill(255);
  const flat = PNG.sync.write(picture);
  picture.data.fill(0, 0, 4);
  const painted = PNG.sync.write(picture);
  await test("a painted png passes", "png", painted, true);
  await test("a flat png fails", "png", flat, false);
  await test("a truncated png fails", "png", painted.subarray(0, 24), false);
  const root = join(workspace, "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets");
  const files = readdirSync(root, { recursive: true }).map(String);
  for (const extension of ["svg", "dxf"]) {
    for (const path of files.filter((file) => file.endsWith(`.${extension}`)).slice(0, 2)) await test(`repository ${extension} ${path.split("/").at(-2)}`, extension, readFileSync(join(root, path)), true);
  }
  await test("a broken svg fails", "svg", Buffer.from("<svg><path></svg>"), false);
  await test("a svg without the expected text fails", "svg", Buffer.from('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1"><text>a</text></svg>'), false, ["missing"]);
  await test("repository pdf", "pdf", readFileSync(join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🖼️assets/🗺️site.pdf")), true);
  await test("a truncated pdf fails", "pdf", Buffer.from("%PDF-1.4\n1 0 obj\n"), false);
  await test("csv", "csv", Buffer.from("a,b\r\n1,2\r\n"), true, ["a", "2"]);
  await test("dxf without EOF fails", "dxf", Buffer.from("0\nSECTION\n2\nENTITIES\n"), false);
  await test("dwg of another version fails", "dwg", Buffer.from(`AC1015${"x".repeat(2000)}`), false);
  await test("sample note json", "json", Buffer.from(readFileSync(join(root, "✳️any/✏️editor/📚️examples/🎬️demo-session/🖼️assets/🔣️sample-en.json"))), true);
  await test("html", "html", Buffer.from("<!doctype html><title>t</title><p>word</p>"), true, ["word"]);
  const formats = exportFormats();
  const pass = formats.length === 12;
  failed += pass ? 0 : 1;
  console.log(`${pass ? "PASS" : "FAIL"} the command declares twelve formats ${formats.map((format) => format.id).join(" ")}`);
  console.log(failed ? `${failed} failed` : "all passed");
  process.exitCode = failed ? 1 : 0;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href && process.argv.includes("--self-test")) await selfTest();
