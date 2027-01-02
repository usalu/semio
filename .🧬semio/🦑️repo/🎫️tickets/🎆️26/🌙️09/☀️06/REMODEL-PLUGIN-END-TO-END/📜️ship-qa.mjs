/**
 * 🚢️ Drives every user flow of a served Remodel site in headless Chromium and reports each step as pass, fail or blocked.
 * Usage: node ship-qa.mjs <base url> <output folder> [--only=<flow or step id>,...] [--big-count=60] [--video=<file>] [--run-minutes=20]
 * Writes results.md, results.json, console.log, shots/, downloads/ and photos/ into the output folder.
 */
import { createRequire } from "node:module";
import fs from "node:fs";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { inflateRawSync } from "node:zlib";
import { execSync } from "node:child_process";

const ticket = dirname(fileURLToPath(import.meta.url));
const repo = ticket.slice(0, ticket.indexOf("/.🧬semio/"));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= `${repo}/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright`;
const require = createRequire(`${repo}/package.json`);
const { chromium } = require("@playwright/test");

const [base, outArg, ...flags] = process.argv.slice(2);
if (!base || !outArg) throw Error("usage: node ship-qa.mjs <base url> <output folder> [--only=a,b] [--video=file] [--run-minutes=20]");
const option = (name, fallback) => flags.find(flag => flag.startsWith(`--${name}=`))?.slice(name.length + 3) ?? fallback;
const only = option("only", "")?.split(",").filter(Boolean);
const video = option("video", join(ticket, "🗑️generated/live-journey/after-build/video/orbit.mp4"));
const runMinutes = Number(option("run-minutes", "20"));
const bigCount = Number(option("big-count", "60"));
const out = resolve(outArg);
for (const folder of ["shots", "downloads", "photos"]) fs.mkdirSync(join(out, folder), { recursive: true });
fs.writeFileSync(join(out, "console.log"), "");

const results = [];
const errors = [];
let browser, context, page, helper, started = Date.now();

const sleep = ms => new Promise(done => setTimeout(done, ms));
const note = text => { errors.push(text); fs.appendFileSync(join(out, "console.log"), `${((Date.now() - started) / 1000).toFixed(1)} ${text}\n`); };
const expect = (condition, message) => { if (!condition) throw Error(message); };
const until = async (test, seconds, message, every = 500) => {
  const end = Date.now() + seconds * 1000;
  for (;;) {
    const value = await test();
    if (value) return value;
    if (Date.now() > end) throw Error(`${message} (after ${seconds} s)`);
    await sleep(every);
  }
};

async function open({ width = 1440, height = 900, locale = "en-US", scheme = "light" } = {}) {
  if (!browser?.isConnected()) browser = await chromium.launch({ headless: true, channel: "chromium", args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
  await context?.close().catch(() => {});
  context = await browser.newContext({ viewport: { width, height }, locale, colorScheme: scheme, acceptDownloads: true, hasTouch: width < 500 });
  context.setDefaultTimeout(20000);
  page = await context.newPage();
  page.on("crash", () => note("PAGE CRASHED"));
  page.on("dialog", dialog => dialog.accept().catch(() => {}));
  page.on("console", message => { if (message.type() === "error") note(`console ${message.text().slice(0, 500)}`); });
  page.on("pageerror", error => note(`pageerror ${String(error).slice(0, 500)}`));
  page.on("response", response => { if (response.status() >= 400) note(`http ${response.status()} ${decodeURIComponent(response.url())}`); });
  await page.goto(base, { timeout: 120000 });
}

async function step(flow, id, run, { seconds = 120 } = {}) {
  if (only?.length && !only.includes(flow) && !only.includes(id)) return false;
  const began = Date.now();
  const from = errors.length;
  const result = { flow, id, status: "pass", seconds: 0, detail: "", shot: `shots/${String(results.length + 1).padStart(2, "0")}-${id}.png`, errors: [] };
  let timer;
  try {
    const limit = new Promise((_, reject) => { timer = setTimeout(() => reject(Error(`step exceeded ${seconds} s`)), seconds * 1000); });
    result.detail = (await Promise.race([run(), limit])) ?? "";
  } catch (error) {
    result.status = error.blocked ? "blocked" : "fail";
    result.detail = String(error.message ?? error).split("\n")[0].slice(0, 300);
  }
  clearTimeout(timer);
  result.seconds = Math.round((Date.now() - began) / 100) / 10;
  await Promise.race([page?.screenshot({ path: join(out, result.shot) }).catch(() => { result.shot = ""; }), sleep(20000)]);
  result.errors = errors.slice(from);
  results.push(result);
  console.log(`${result.status.toUpperCase().padEnd(7)} ${id} ${result.seconds}s ${result.detail}`);
  report();
  return result.status === "pass";
}
const need = (condition, message) => { if (!condition) throw Object.assign(Error(message), { blocked: true }); };

function report() {
  const count = status => results.filter(result => result.status === status).length;
  fs.writeFileSync(join(out, "results.json"), JSON.stringify({ base, started: new Date(started).toISOString(), results }, null, 2));
  const rows = results.map(r => `| ${r.flow} | ${r.id} | ${r.status} | ${r.seconds} | ${r.errors.length} | ${r.detail.replaceAll("|", "/")} | ${r.shot} |`);
  fs.writeFileSync(join(out, "results.md"), [`# Ship QA of ${base}`, "", `pass ${count("pass")}, fail ${count("fail")}, blocked ${count("blocked")}`, "", "| flow | step | status | s | console errors | detail | screenshot |", "|---|---|---|---|---|---|---|", ...rows, ""].join("\n"));
}

const byId = id => page.locator(`[id="${id}"]`).first();
const bySuffix = suffix => page.locator(`[id$="${suffix}"]`);
const live = suffix => page.locator(`[id$="${suffix}"]:not([disabled])`);
const seen = async locator => (await locator.count()) > 0 && locator.first().isVisible().catch(() => false);
const text = async () => (await page.evaluate(() => document.body.innerText)).replace(/\n+/g, " | ");
const card = name => page.getByRole("button", { name }).first();
const VERDICT = /(Your model is ready|The result is poor|Das Modell ist fertig|Das Ergebnis ist schwach)[^|]*/;
const CARD_MODEL = /Look at a finished model|Fertiges Modell ansehen/;
const CARD_PHOTOS = /Reconstruct sample photos|Beispielfotos rekonstruieren/;

async function panel(name) {
  const id = name === "toolRun" ? "framework.panel.toolRun" : `remodeling.${name}`;
  const content = page.locator(`[id^="panel:${id}/"]`);
  if (!(await seen(content))) {
    const menu = page.locator('select[data-slot$="-tab-menu"]:visible').filter({ has: page.locator(`option[value="${id}"]`) }).first();
    if (await byId(id).click({ trial: true, timeout: 5000 }).then(() => true, () => false) || !(await menu.count())) await byId(id).click({ timeout: 60000 });
    else await menu.selectOption(id);
  }
  await until(() => seen(content), 15, `panel ${name} shows nothing`, 250);
}
async function closePanels() {
  for (const name of ["run", "media", "results", "export", "mesh", "align", "parameters"]) {
    if (await seen(page.locator(`[id^="panel:remodeling.${name}/"]`))) await byId(`remodeling.${name}`).click().catch(() => {});
  }
  if (await seen(page.locator('[id^="panel:framework.panel.toolRun/"]'))) await byId("framework.panel.toolRun").click().catch(() => {});
  await sleep(600);
}

async function canvasClip() {
  const box = await page.locator('[id="framework.window.remodelingMain"] canvas').first().boundingBox();
  return { x: box.x + box.width * 0.04, y: box.y + box.height * 0.12, width: box.width * 0.84, height: box.height * 0.76 };
}
async function view() {
  const clip = await canvasClip();
  const png = (await page.screenshot({ clip })).toString("base64");
  helper ??= await (await browser.newContext()).newPage();
  const found = await helper.evaluate(async png => {
    const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${png}`)).blob());
    const canvas = new OffscreenCanvas(image.width, image.height);
    const draw = canvas.getContext("2d");
    draw.drawImage(image, 0, 0);
    const { data, width, height } = draw.getImageData(0, 0, image.width, image.height);
    const tally = new Map();
    for (let i = 0; i < data.length; i += 4 * 97) { const key = `${data[i]},${data[i + 1]},${data[i + 2]}`; tally.set(key, (tally.get(key) ?? 0) + 1); }
    const bg = [...tally].sort((a, b) => b[1] - a[1])[0][0].split(",").map(Number);
    const mask = new Uint8Array(width * height);
    for (let i = 0; i < mask.length; i++) mask[i] = Math.abs(data[4 * i] - bg[0]) + Math.abs(data[4 * i + 1] - bg[1]) + Math.abs(data[4 * i + 2] - bg[2]) > 45 ? 1 : 0;
    const solid = [];
    for (let y = 2; y < height - 2; y++) for (let x = 2; x < width - 2; x++) {
      let all = 1;
      for (let dy = -2; dy <= 2 && all; dy++) for (let dx = -2; dx <= 2; dx++) if (!mask[(y + dy) * width + x + dx]) { all = 0; break; }
      if (all) solid.push([x, y]);
    }
    if (!solid.length) return { area: 0, bg };
    const xs = solid.map(p => p[0]).sort((a, b) => a - b), ys = solid.map(p => p[1]).sort((a, b) => a - b);
    const at = (list, share) => list[Math.floor((list.length - 1) * share)];
    const left = at(xs, 0.002), right = at(xs, 0.998), top = at(ys, 0.002), bottom = at(ys, 0.998);
    const mean = [xs.reduce((a, b) => a + b, 0) / xs.length, ys.reduce((a, b) => a + b, 0) / ys.length];
    const centre = solid.reduce((best, p) => (p[0] - mean[0]) ** 2 + (p[1] - mean[1]) ** 2 < (best[0] - mean[0]) ** 2 + (best[1] - mean[1]) ** 2 ? p : best);
    return { bg, area: solid.length, wide: right - left, tall: bottom - top, fill: Math.max((right - left) / width, (bottom - top) / height), centre };
  }, png);
  if (found.centre) found.point = [clip.x + found.centre[0], clip.y + found.centre[1]];
  return { ...found, png };
}
const modelInView = (seconds = 60) => until(async () => { const v = await view(); return v.area > 400 ? v : null; }, seconds, "no model drawn in the view", 1000);

const exportRow = format => `panel:remodeling.export/remodeling-export.${format}`;
async function canExport(format) {
  await panel("export");
  const button = page.locator(`[id="${exportRow(format)}"] button`).last();
  return (await button.count()) > 0 && button.isEnabled();
}
async function download(format, tag) {
  await panel("export");
  const button = page.locator(`[id="${exportRow(format)}"] button`).last();
  await until(() => button.isEnabled(), 30, `export ${format} is disabled`);
  const [file] = await Promise.all([page.waitForEvent("download", { timeout: 90000 }), button.click()]);
  const path = join(out, "downloads", `${tag}-${format}-${file.suggestedFilename()}`);
  await file.saveAs(path);
  return { path, bytes: fs.readFileSync(path), name: file.suggestedFilename() };
}

function unzip(bytes) {
  let end = bytes.length - 22;
  while (end >= 0 && bytes.readUInt32LE(end) !== 0x06054b50) end--;
  expect(end >= 0, "not a zip archive");
  const entries = new Map();
  let at = bytes.readUInt32LE(end + 16);
  for (let i = 0; i < bytes.readUInt16LE(end + 10); i++) {
    const method = bytes.readUInt16LE(at + 10), size = bytes.readUInt32LE(at + 20), nameLength = bytes.readUInt16LE(at + 28);
    const local = bytes.readUInt32LE(at + 42), name = bytes.toString("utf8", at + 46, at + 46 + nameLength);
    const data = local + 30 + bytes.readUInt16LE(local + 26) + bytes.readUInt16LE(local + 28);
    const packed = bytes.subarray(data, data + size);
    entries.set(name, method === 8 ? inflateRawSync(packed) : packed);
    at += 46 + nameLength + bytes.readUInt16LE(at + 30) + bytes.readUInt16LE(at + 32);
  }
  return entries;
}
function stored(bytes) {
  let end = bytes.length - 22;
  while (end >= 0 && bytes.readUInt32LE(end) !== 0x06054b50) end--;
  expect(end >= 0, "not a zip archive");
  const entries = [];
  let at = bytes.readUInt32LE(end + 16);
  for (let i = 0; i < bytes.readUInt16LE(end + 10); i++) {
    const method = bytes.readUInt16LE(at + 10), size = bytes.readUInt32LE(at + 20), nameLength = bytes.readUInt16LE(at + 28), local = bytes.readUInt32LE(at + 42);
    const offset = local + 30 + bytes.readUInt16LE(local + 26) + bytes.readUInt16LE(local + 28);
    entries.push({ name: bytes.toString("utf8", at + 46, at + 46 + nameLength), method, offset, data: bytes.subarray(offset, offset + size) });
    at += 46 + nameLength + bytes.readUInt16LE(at + 30) + bytes.readUInt16LE(at + 32);
  }
  return entries;
}
function extent(points) {
  const min = [Infinity, Infinity, Infinity], max = [-Infinity, -Infinity, -Infinity];
  for (const point of points) for (let i = 0; i < 3; i++) { expect(Number.isFinite(point[i]), "non-finite coordinate"); min[i] = Math.min(min[i], point[i]); max[i] = Math.max(max[i], point[i]); }
  return max.map((value, i) => value - min[i]);
}
const buffer = bytes => bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength);
const three = name => import(require.resolve(`three/examples/jsm/loaders/${name}.js`));
const coordinates = attribute => Array.from({ length: attribute.count }, (_, i) => [attribute.getX(i), attribute.getY(i), attribute.getZ(i)]);

const validate = {
  async obj(bytes) {
    const zip = unzip(bytes), names = [...zip.keys()];
    const file = suffix => names.find(name => name.toLowerCase().endsWith(suffix));
    expect(file(".obj") && file(".mtl"), `zip lacks obj or mtl: ${names}`);
    const source = zip.get(file(".obj")).toString("utf8");
    const vertices = source.split("\n").filter(line => line.startsWith("v ")).map(line => line.split(/\s+/).slice(1, 4).map(Number));
    const faces = source.split("\n").filter(line => line.startsWith("f ")).length;
    const { OBJLoader } = await three("OBJLoader");
    let loaded = 0;
    new OBJLoader().parse(source).traverse(node => { if (node.isMesh) loaded += node.geometry.getAttribute("position").count / 3; });
    expect(vertices.length > 0 && faces > 0 && loaded === faces, `obj ${vertices.length} v, ${faces} f, three.js reads ${loaded}`);
    const textured = names.some(name => /\.(png|jpe?g)$/i.test(name));
    return { triangles: faces, vertices: vertices.length, size: extent(vertices), up: 1, info: textured ? "textured" : "no texture file" };
  },
  async stl(bytes) {
    const { STLLoader } = await three("STLLoader");
    const count = bytes.readUInt32LE(80);
    expect(bytes.length === 84 + 50 * count && count > 0, `binary STL length ${bytes.length} does not match ${count} triangles`);
    const points = coordinates(new STLLoader().parse(buffer(bytes)).getAttribute("position"));
    expect(points.length === 3 * count, "three.js reads another triangle count");
    return { triangles: count, size: extent(points), up: 2 };
  },
  async ply(bytes) {
    const { PLYLoader } = await three("PLYLoader");
    const header = bytes.subarray(0, bytes.indexOf("end_header")).toString("latin1");
    const vertices = Number(/element vertex (\d+)/.exec(header)?.[1] ?? 0), triangles = Number(/element face (\d+)/.exec(header)?.[1] ?? 0);
    const geometry = new PLYLoader().parse(buffer(bytes));
    expect(vertices > 0, "PLY has no vertices");
    const colour = geometry.getAttribute("color");
    const coloured = !!colour && coordinates(colour).some(c => c[0] + c[1] + c[2] > 0.01);
    return { triangles, vertices, size: extent(coordinates(geometry.getAttribute("position"))), up: 2, coloured };
  },
  async "3mf"(bytes) {
    const zip = unzip(bytes);
    const model = [...zip.keys()].find(name => name.endsWith(".model"));
    expect(model && zip.has("[Content_Types].xml"), `3MF parts: ${[...zip.keys()]}`);
    const source = zip.get(model).toString("utf8");
    const points = [...source.matchAll(/<vertex x="([^"]+)" y="([^"]+)" z="([^"]+)"/g)].map(match => match.slice(1, 4).map(Number));
    const triangles = source.split("<triangle ").length - 1;
    expect(points.length > 0 && triangles > 0 && source.includes('unit="millimeter"'), `3MF ${points.length} v, ${triangles} t`);
    return { triangles, vertices: points.length, size: extent(points), up: 2 };
  },
  async glb(bytes) {
    expect(bytes.toString("latin1", 0, 4) === "glTF" && bytes.readUInt32LE(8) === bytes.length, "bad GLB header");
    const json = JSON.parse(bytes.toString("utf8", 20, 20 + bytes.readUInt32LE(12)));
    const primitives = json.meshes.flatMap(mesh => mesh.primitives);
    const positions = primitives.map(primitive => json.accessors[primitive.attributes.POSITION]);
    const triangles = primitives.reduce((sum, primitive) => sum + json.accessors[primitive.indices ?? primitive.attributes.POSITION].count / 3, 0);
    const size = [0, 1, 2].map(i => Math.max(...positions.map(a => a.max[i])) - Math.min(...positions.map(a => a.min[i])));
    expect(triangles > 0, "GLB without triangles");
    return { triangles, size, up: 1, info: json.images?.length ? "textured" : "no texture" };
  },
  async usdz(bytes) {
    const zip = stored(bytes);
    const scene = zip[0];
    expect(/\.usd[ac]?$/.test(scene.name), `first USDZ entry is ${scene.name}`);
    const compressed = zip.filter(entry => entry.method !== 0).map(entry => entry.name);
    const misaligned = zip.filter(entry => entry.offset % 64).map(entry => `${entry.name}@${entry.offset}`);
    expect(!compressed.length && !misaligned.length, `compressed: ${compressed}; not 64-byte aligned: ${misaligned}`);
    const source = scene.data.toString("utf8");
    expect(source.startsWith("#usda 1.0"), "no #usda 1.0 header");
    let depth = 0;
    for (const c of source.replace(/"[^"\n]*"|@[^@\n]*@/g, "")) { depth += "{[(".includes(c) ? 1 : "}])".includes(c) ? -1 : 0; expect(depth >= 0, "usda brackets unbalanced"); }
    expect(depth === 0, "usda brackets unbalanced");
    const list = name => new RegExp(`${name}\\s*=\\s*\\[([^\\]]*)\\]`).exec(source)?.[1] ?? "";
    const points = [...list("points").matchAll(/\(([^)]*)\)/g)].map(m => m[1].split(",").map(Number));
    const counts = list("faceVertexCounts").split(",").filter(v => v.trim()).map(Number);
    const indices = list("faceVertexIndices").split(",").filter(v => v.trim()).map(Number);
    expect(points.length && counts.length && counts.reduce((a, b) => a + b, 0) === indices.length && indices.every(i => i >= 0 && i < points.length), `usda mesh: ${points.length} points, ${counts.length} faces, ${indices.length} indices`);
    const textures = [...source.matchAll(/@([^@\n]+\.(?:png|jpe?g))@/gi)].map(m => m[1].replace(/^\.\//, ""));
    for (const texture of textures) {
      const entry = zip.find(e => e.name === texture);
      expect(entry && (entry.data.readUInt16BE(0) === 0xffd8 || entry.data.readUInt32BE(0) === 0x89504e47), `texture ${texture} missing or not an image`);
    }
    expect(textures.length, "no texture referenced");
    const up = /upAxis\s*=\s*"(\w)"/.exec(source)?.[1] ?? "Y";
    return { triangles: counts.length, vertices: points.length, size: extent(points), up: up === "Y" ? 1 : 2, info: `${zip.length} stored entries, aligned, textures ${textures}, up ${up}` };
  },
  async colmap(bytes) {
    const zip = unzip(bytes), names = [...zip.keys()];
    const read = file => { const name = names.find(n => n.endsWith(file)); expect(name, `zip lacks ${file}: ${names}`); return zip.get(name).toString("utf8").split("\n").filter(line => !line.startsWith("#")); };
    const cameras = new Map(read("cameras.txt").filter(Boolean).map(line => { const [id, model, width, height, ...params] = line.trim().split(/\s+/); expect(Number(width) > 0 && Number(height) > 0 && params.map(Number).every(Number.isFinite), `bad camera: ${line}`); return [id, model]; }));
    const lines = read("images.txt");
    while (lines.length && !lines.at(-1)) lines.pop();
    const images = [];
    for (let i = 0; i < lines.length; i += 2) {
      const part = lines[i].trim().split(/\s+/);
      const q = part.slice(1, 5).map(Number);
      expect(part.length >= 10 && Math.abs(Math.hypot(...q) - 1) < 1e-3 && part.slice(5, 8).map(Number).every(Number.isFinite) && cameras.has(part[8]), `bad image line: ${lines[i].slice(0, 120)}`);
      images.push(part.slice(9).join(" "));
    }
    const points = read("points3D.txt").filter(Boolean).map(line => line.trim().split(/\s+/).map(Number));
    expect(cameras.size && images.length && points.length && points.every(p => p.length >= 8 && p.slice(0, 7).every(Number.isFinite)), `${cameras.size} cameras, ${images.length} images, ${points.length} points`);
    return { triangles: 0, vertices: points.length, size: extent(points.map(p => p.slice(1, 4))), up: 2, info: `${[...cameras.values()][0]} x${cameras.size}, ${images.length} images named e.g. ${images[0]}, ${points.filter(p => Math.max(...p.slice(1, 4).map(Math.abs)) > 100).length} points beyond 100 m (furthest ${Math.round(Math.max(...points.map(p => Math.max(...p.slice(1, 4).map(Math.abs)))) * 100) / 100} m)` };
  },
  async las(bytes) {
    expect(bytes.toString("latin1", 0, 4) === "LASF", "bad LAS signature");
    const offset = bytes.readUInt32LE(96), format = bytes[104], length = bytes.readUInt16LE(105);
    const count = bytes.readUInt32LE(107) || Number(bytes.readBigUInt64LE(247));
    const colourAt = { 2: 20, 3: 28, 5: 28, 7: 30, 8: 30 }[format];
    expect(count > 0 && colourAt !== undefined && offset + count * length <= bytes.length, `LAS format ${format}, ${count} records`);
    const scale = [131, 139, 147].map(at => bytes.readDoubleLE(at)), shift = [155, 163, 171].map(at => bytes.readDoubleLE(at));
    let coloured = false;
    const points = Array.from({ length: count }, (_, i) => {
      const at = offset + i * length;
      coloured ||= bytes.readUInt16LE(at + colourAt) + bytes.readUInt16LE(at + colourAt + 2) + bytes.readUInt16LE(at + colourAt + 4) > 0;
      return [0, 1, 2].map(k => bytes.readInt32LE(at + 4 * k) * scale[k] + shift[k]);
    });
    return { triangles: 0, vertices: count, size: extent(points), up: 2, coloured };
  },
};
async function exported(format, tag, { upright = false } = {}) {
  const file = await download(format, tag);
  const found = await validate[format === "ply-cloud" ? "ply" : format](file.bytes);
  const size = found.size.map(value => Math.round(value * 1000) / 1000);
  const summary = `${file.name} ${file.bytes.length} B, ${found.triangles} tri, ${found.vertices ?? "-"} v, size ${size}${found.info ? `, ${found.info}` : ""}`;
  if (upright) expect(size[found.up] === Math.max(...size), `not upright, ${"XYZ"[found.up]} should be tallest: ${summary}`);
  if (format === "ply-cloud" || format === "las") expect(found.coloured, `all colours black or missing: ${summary}`);
  return { ...file, ...found, summary };
}
const triangles = async tag => (await exported("ply", tag)).triangles;

async function sample(settings) {
  await open(settings);
  await card(CARD_MODEL).click({ timeout: 90000 });
  await until(async () => (await view()).area > 400, 90, "the finished sample did not appear", 1000);
}
async function samplePhotos(keep = false) {
  await open();
  const saved = [], reads = [];
  if (keep) page.on("response", response => { if (/\.jpe?g$/i.test(new URL(response.url()).pathname)) reads.push(response.body().then(body => { const path = join(out, "photos", `photo-${String(saved.length).padStart(2, "0")}.jpg`); saved.push(path); fs.writeFileSync(path, body); }).catch(() => {})); });
  await card(CARD_PHOTOS).click({ timeout: 90000 });
  await panel("media");
  await until(async () => /\b24 (photos|Fotos)/.test(await text()), 90, "24 photos never listed");
  await until(async () => !(await seen(page.locator("[data-semio-import-band]"))) && await seen(page.locator('[data-semio-browser-documents="saved"]')), 180, "sample photos did not finish saving");
  await Promise.all(reads);
  await closePanels();
  return saved;
}

const runState = async () => {
  const body = await text();
  if (/Plugin Recovery|This plugin stopped|No model could be created|Es konnte kein Modell/.test(body)) return "failed";
  if (await seen(bySuffix("remodeling-run.resume")) || await seen(live("toolRunResume"))) return "paused";
  if (await seen(bySuffix("remodeling-run.apply")) || /ready to finalize|bereit zum (Abschließen|Übernehmen|Finalisieren)/i.test(body)) return "held";
  if (await seen(bySuffix("remodeling-run.pause")) || await seen(live("toolRunPause"))) return "running";
  if (await seen(live("toolRunFinalize"))) return "held";
  if (VERDICT.test(body)) return "applied";
  if (/Failed ·|Fehlgeschlagen/.test(body)) return "failed";
  if (/Finalized ·|Abgeschlossen ·/.test(body)) return "applied";
  return "idle";
};
const pressRun = async (action, shell) => {
  const own = bySuffix(`remodeling-run.${action}`);
  if (await seen(own)) return own.first().click();
  await panel("run");
  return live(shell).first().click();
};
async function createFast() {
  if (await seen(bySuffix("remodeling-run.preset.fast"))) {
    await bySuffix("remodeling-run.preset.fast").first().click();
    await until(async () => (await bySuffix("remodeling-run.preset.fast").first().innerText()).includes("✓"), 15, "Fast preset not marked");
    await bySuffix("remodeling-run.create").first().click();
    return "window button";
  }
  await panel("parameters");
  await bySuffix("remodeling-parameters.preset.control").first().click();
  await page.getByRole("option", { name: /Fast preview|Schnelle Vorschau/ }).click();
  await sleep(1000);
  await panel("run");
  await live("toolRunStart").first().click();
  return "no Create model button in the window; used Parameters and the Run panel";
}
const progress = async () => {
  const body = await text();
  const own = /[^|]* · (\d+) % · [^|]*/.exec(body);
  if (own) return { percent: Number(own[1]), line: own[0].trim() };
  return { percent: null, line: /(Running|Paused|Läuft|Pausiert) ·[^|]*(\|[^|]*){0,2}/.exec(body)?.[0] ?? "" };
};
const idleAgain = () => until(async () => ["idle", "applied"].includes(await runState()), 90, "the run did not end after Cancel");

async function loadFlows() {
  await step("load", "load-en", async () => {
    const began = Date.now();
    await open();
    await card(CARD_PHOTOS).waitFor({ timeout: 90000 });
    await card(CARD_MODEL).click({ trial: true });
    const body = await text();
    expect(/Import photos/.test(body) && !/\[object Object\]/.test(body), "start screen lacks Import photos or shows [object Object]");
    return `usable after ${((Date.now() - began) / 1000).toFixed(1)} s`;
  });
  await step("load", "load-de", async () => {
    await open({ locale: "de-DE" });
    await card(CARD_PHOTOS).waitFor({ timeout: 90000 });
    const body = await text();
    for (const word of ["Beispielfotos rekonstruieren", "Fotos importieren", "Datei", "Aufnahme"]) expect(body.includes(word), `German start screen lacks "${word}"`);
    expect(!/Import photos|Look at a finished|\[object Object\]/.test(body), "English or [object Object] on the German start screen");
  });
  await step("load", "load-de-words", async () => {
    await card(CARD_MODEL).click();
    await sleep(8000);
    let body = "";
    for (const name of ["mesh", "parameters"]) { await panel(name); body += await text(); }
    const left = [...new Set(body.match(/\bFrames\b|Structure from Motion|STRUCTURE FROM MOTION|\bMesh\b|\bMESH\b/g) ?? [])];
    expect(!left.length, `English words in German UI: ${left}`);
  });
}

async function sampleFlows() {
  const ready = await step("sample", "sample-open", async () => {
    const began = Date.now();
    await sample();
    return `shown after ${((Date.now() - began) / 1000).toFixed(1)} s`;
  });
  const needs = () => need(ready, "the finished sample did not open");
  await step("sample", "sample-upright", async () => {
    needs(); await sleep(3000);
    const v = await view();
    expect(v.tall > v.wide, `drawn ${v.wide} x ${v.tall} px: lying, not upright`);
    return `drawn ${v.wide} x ${v.tall} px`;
  });
  await step("sample", "sample-fitted", async () => {
    needs();
    const v = await view();
    expect(v.fill >= 0.45, `model fills only ${Math.round(v.fill * 100)} % of the view`);
    return `fills ${Math.round(v.fill * 100)} %`;
  });
  const drag = async () => {
    const clip = await canvasClip();
    const [x, y] = [clip.x + clip.width * 0.5, clip.y + clip.height * 0.5];
    await page.mouse.move(x, y); await page.mouse.down(); await page.mouse.move(x + 220, y + 40, { steps: 12 }); await page.mouse.up();
    await sleep(1500);
  };
  await step("sample", "sample-orbit", async () => {
    needs();
    const before = await view();
    await drag();
    const after = await view();
    expect(after.png !== before.png && after.area > 200, "dragging did not turn the view");
  });
  await step("sample", "sample-fit", async () => {
    needs();
    const clip = await canvasClip();
    await page.mouse.move(clip.x + clip.width / 2, clip.y + clip.height / 2);
    for (let i = 0; i < 6; i++) { await page.mouse.wheel(0, 400); await sleep(150); }
    await sleep(1200);
    const small = await view();
    const fit = page.getByRole("button", { name: /^(Fit|Einpassen)/ }).first();
    const how = (await seen(fit)) ? (await fit.click(), "Fit button") : (await page.keyboard.press("f"), "F key, no Fit button");
    await sleep(2000);
    const fitted = await view();
    expect(fitted.fill > small.fill * 1.3 && fitted.fill >= 0.45, `${how}: ${Math.round(small.fill * 100)} % -> ${Math.round(fitted.fill * 100)} %`);
    return how;
  });
  for (const format of ["obj", "stl", "ply", "3mf", "glb", "usdz"]) {
    await step("export", `export-sample-${format}`, async () => {
      need(ready || only?.length, "the finished sample did not open");
      if (!ready) { await sample(); }
      return (await exported(format, "sample", { upright: true })).summary;
    });
  }
}

async function choiceFlows() {
  await step("export", "export-options", async () => {
    await sample();
    const choose = async (which, name) => { await panel("export"); await bySuffix(`remodeling-export.${which}.control`).first().click(); await page.getByRole("listbox").getByRole("option", { name }).first().click(); await sleep(1500); };
    const before = await exported("stl", "options-default");
    await choose("unit", /^(m|Metre|Meter|Metres|Meters)\b/);
    await choose("up", /^Y/);
    const after = await exported("stl", "options-m-yup");
    const ratio = Math.max(...before.size) / Math.max(...after.size);
    expect(Math.abs(ratio - 1000) < 5 && after.size[1] === Math.max(...after.size), `unit/up ignored: ${before.summary} -> ${after.summary}`);
    return after.summary;
  });
  await step("documents", "file-menu", async () => {
    await sample();
    await byId("ui.menuBar.file").click();
    await sleep(1000);
    const items = (await page.locator('[role=menuitem][id^="command."]').allInnerTexts()).map(t => t.replace(/\s+/g, " "));
    await page.keyboard.press("Escape");
    expect(items.length && !items.some(t => /View with|Edit with|Hub|Tasks/.test(t)), `File menu: ${items}`);
    return items.join(", ");
  });
  await step("documents", "analyze-texts", async () => {
    let found = "";
    for (const locale of ["en-US", "de-DE"]) {
      await sample({ locale });
      await byId("playground.navbar.modes.analyze").click();
      await sleep(5000);
      await page.screenshot({ path: join(out, "shots", `analyze-${locale}.png`) });
      const body = await text();
      expect(!/\[object Object\]|stream-[0-9a-f]{8}|remodeling\.[a-z]|Plugin Recovery/.test(body), `raw ids in Analyze ${locale}`);
      if (locale === "de-DE") expect(!/Current frame|Timestamp|No data|\bFrames\b/.test(body), `English in German Analyze: ${/Current frame|Timestamp|No data|\bFrames\b/.exec(body)}`);
      found = body.split("Vollbild |").at(-1).slice(0, 160);
    }
    return found;
  });
  for (const locale of ["en-US", "de-DE"]) {
    await step("documents", `shortcuts-help-${locale.slice(0, 2)}`, async () => {
      await sample({ locale });
      await byId("ui.menuBar.help").click();
      await byId("command.os.os.showShortcuts").click();
      const title = locale === "de-DE" ? "Tastenkürzel" : "Keyboard shortcuts";
      await until(async () => (await text()).includes(title), 20, "no shortcuts list");
      const body = await text();
      const rows = await page.evaluate(() => [...document.querySelectorAll('[role=treeitem]')].filter(e => e.getBoundingClientRect().width).map(row => {
        const name = row.getAttribute("aria-label") ?? "";
        const label = [...row.querySelectorAll("*")].find(e => [...e.childNodes].some(n => n.nodeType === 3 && n.textContent.trim() === name));
        return { name, cut: !label || label.scrollWidth > label.clientWidth + 2 || label.getBoundingClientRect().width < 30 };
      }));
      const problems = [];
      if (/\(Conflict|\(Konflikt/.test(body)) problems.push("conflicting keys listed");
      const cut = rows.filter(r => r.name && r.cut).map(r => r.name);
      if (cut.length) problems.push(`cut off: ${cut.slice(0, 5).join(", ")}`);
      if (locale === "de-DE") { const english = rows.map(r => r.name).filter(n => /\b(Invert|Grow|Delete|Connected|Clear|Cancel|All|Select|View|Camera|Previous|Next|Start|Pause|Resume|Step|Undo|Redo|Paste|Copy)\b/.test(n)); if (english.length) problems.push(`English: ${english.slice(0, 8).join(", ")}`); }
      expect(!problems.length, problems.join("; "));
      return `${rows.length} rows`;
    });
  }
  await step("documents", "close-guard", async () => {
    await sample();
    const full = () => { const refuse = () => { throw new DOMException("quota", "QuotaExceededError"); }; if (typeof IDBObjectStore !== "undefined") IDBObjectStore.prototype.put = IDBObjectStore.prototype.add = refuse; if (typeof FileSystemFileHandle !== "undefined") FileSystemFileHandle.prototype.createWritable = async () => refuse(); };
    for (const worker of page.workers()) await worker.evaluate(full).catch(() => {});
    await page.evaluate(full);
    await panel("parameters");
    await bySuffix("remodeling-parameters.preset.control").first().click();
    await page.getByRole("option", { name: /Fast preview|Schnelle Vorschau/ }).click();
    await until(async () => /not saved|nicht gespeichert/.test(await text()), 30, "failing storage is not reported");
    await page.getByRole("button", { name: "New document" }).click();
    await until(async () => /will be lost|not saved will|verloren/.test(await text()), 15, "no warning before leaving an unsaved document");
    await page.screenshot({ path: join(out, "shots", "close-guard-dialog.png") });
    const dialog = page.locator("[data-semio-close-guard]");
    const named = (await seen(dialog)) ? (await dialog.innerText()).replace(/\n/g, " ") : /[^|]*will be lost[^|]*/.exec(await text())[0];
    await page.getByRole("button", { name: /^(Cancel|Keep|Abbrechen)/ }).first().click();
    await sleep(2000);
    expect((await view()).area > 400, "Cancel did not keep the model");
    return `warning: "${named.trim()}" (it names no document)`;
  });
}

async function importFlows() {
  const empty = async () => { await open(); await card(CARD_PHOTOS).waitFor({ timeout: 90000 }); await page.getByRole("region").filter({ hasText: /Try a sample|Probieren Sie ein Beispiel/ }).getByRole("button", { name: /^(Close|Schließen)$/ }).click(); };
  const windowButton = what => bySuffix(`remodeling-model.import-${what}`).first();
  const choose = async (button, files) => {
    const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 30000 }), button.click()]);
    const accept = await chooser.element().getAttribute("accept");
    await chooser.setFiles(files);
    return accept;
  };
  const listed = async count => { await panel("media"); await until(async () => new RegExp(`\\b${count} (photos|Fotos)`).test(await text()), 60, `${count} photos never listed`); };
  let glb;
  await step("import", "import-model-glb", async () => {
    await sample();
    const source = await exported("glb", "roundtrip");
    glb = source;
    await empty();
    await choose(windowButton("model"), source.path);
    await modelInView();
    const again = await exported("glb", "reimported");
    const drift = Math.max(...again.size.map((value, i) => Math.abs(value - source.size[i])));
    expect(again.triangles === source.triangles && drift < 0.02, `round trip changed the model: ${source.summary} -> ${again.summary}`);
    return `round trip keeps ${again.triangles} triangles and axes`;
  }, { seconds: 240 });
  await step("import", "import-model-stl", async () => {
    need(glb, "no exported model to import");
    await sample();
    const source = await exported("stl", "roundtrip");
    await empty();
    await choose(windowButton("model"), source.path);
    await modelInView();
    const again = await exported("stl", "reimported");
    const drift = Math.max(...again.size.map((value, i) => Math.abs(value - source.size[i]) / Math.max(source.size[i], 1)));
    expect(again.triangles === source.triangles && drift < 0.02, `round trip changed the model: ${source.summary} -> ${again.summary}`);
  }, { seconds: 240 });
  let photos = [];
  await step("import", "photos-sample-fetch", async () => {
    photos = (await samplePhotos(true)).sort();
    expect(photos.length >= 3, `captured only ${photos.length} sample photos`);
    return `${photos.length} photo files kept for the picker and drop steps`;
  }, { seconds: 200 });
  await step("import", "photos-picker", async () => {
    need(photos.length >= 3, "no photo files");
    await empty();
    const accept = await choose(windowButton("photos"), photos.slice(0, 6));
    await listed(6);
    expect(!/\.(exr|pfm|csv|txt|bin|json)\b/.test(accept ?? ""), `photo picker offers non-images: ${accept}`);
    return `accept=${accept}`;
  });
  const drop = async (files, window) => {
    const payload = files.map(file => ({ name: file.split("/").pop(), type: "image/jpeg", data: fs.readFileSync(file).toString("base64") }));
    const box = await page.locator(`[id="framework.window.${window}"]`).boundingBox();
    await page.evaluate(async ({ payload, x, y }) => {
      const transfer = new DataTransfer();
      for (const file of payload) transfer.items.add(new File([await (await fetch(`data:${file.type};base64,${file.data}`)).blob()], file.name, { type: file.type }));
      const target = document.elementFromPoint(x, y);
      for (const type of ["dragenter", "dragover", "drop"]) target.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, composed: true, clientX: x, clientY: y, dataTransfer: transfer }));
    }, { payload, x: box.x + box.width / 2, y: box.y + box.height * 0.6 });
  };
  for (const [name, window] of [["3d-view", "remodelingMain"], ["frames-window", "remodelingFrames"]]) {
    await step("import", `photos-drop-${name}`, async () => {
      need(photos.length >= 3, "no photo files");
      await empty();
      await drop(photos.slice(0, 3), window);
      await listed(3);
      return "synthetic DOM drop, not an OS drag";
    });
  }
  if (only?.includes("photos-drop-fixture")) await step("import", "photos-drop-fixture", async () => {
    const fixture = join(repo, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/📚️examples/🎬️demo/🖼️assets/🖼️.jpg");
    expect(fs.existsSync(fixture), "JPEG fixture missing");
    await empty();
    await drop([fixture], "remodelingFrames");
    await listed(1);
    const window = page.locator('[id="framework.window.remodelingFrames"]');
    const gallery = window.getByRole("region", { name: /All photos|Alle Fotos/ });
    const cards = gallery.getByRole("list").getByRole("button");
    await until(async () => await cards.count() === 1, 60, "dropped photo card did not appear");
    await cards.first().click();
    const back = window.getByRole("button", { name: /^(All photos|Alle Fotos)$/ });
    await until(() => seen(back), 30, "dropped photo could not be selected");
    await back.click();
    await until(async () => await cards.first().getAttribute("aria-current") === "true", 30, "dropped photo selection was not retained");
    return "JPEG DOM drop created a photo card and retained its selection";
  }, { seconds: 200 });
  await step("import", "wrong-file-notice", async () => {
    await empty();
    const path = join(out, "photos", "notes.txt");
    fs.writeFileSync(path, "not a photo\n");
    await choose(windowButton("photos"), path);
    await until(async () => (await text()).includes("notes.txt"), 30, "no notice names notes.txt");
    const look = await page.evaluate(() => {
      const found = [...document.querySelectorAll("body *")].filter(e => [...e.childNodes].some(n => n.nodeType === 3 && n.textContent.includes("notes.txt")) && e.getBoundingClientRect().width > 4).pop();
      if (!found) return null;
      let node = found;
      while (node && /rgba\(.*, 0\)|transparent/.test(getComputedStyle(node).backgroundColor)) node = node.parentElement;
      const box = found.getBoundingClientRect();
      const hit = document.elementFromPoint(box.x + Math.min(box.width / 2, 40), box.y + box.height / 2);
      return { opaque: node !== document.body, onTop: found.contains(hit) || hit?.contains(found), line: found.textContent.slice(0, 160), y: box.y };
    });
    expect(look && look.opaque && look.onTop, `notice not readable: ${JSON.stringify(look)}`);
    return look.line;
  });
  await step("video", "video-import", async () => {
    need(fs.existsSync(video), `no video at ${video}`);
    await empty();
    const began = Date.now();
    await choose(windowButton("video"), video);
    await panel("media");
    let last = "", since = Date.now();
    const found = await until(async () => {
      const match = /\b(\d+) (photos|Fotos|frames|Frames|Einzelbilder)/.exec(await text());
      if (match?.[0] !== last) [last, since] = [match?.[0], Date.now()];
      return match && Date.now() - since > 10000 ? match : null;
    }, 180, "video frames never listed", 1000);
    expect(Number(found[1]) > 5, `only ${found[0]}`);
    return `${found[0]} after ${((Date.now() - began) / 1000).toFixed(1)} s`;
  }, { seconds: 240 });
}

async function mediaFlows() {
  const rows = () => page.locator('[id^="panel:remodeling.media/remodeling-media.photo."]');
  const fresh = async () => {
    await samplePhotos();
    await panel("media");
    await until(async () => (await rows().count()) > 0, 20, "Media lists no per-photo rows (only the first file name)");
  };
  const stopped = async () => /Plugin Recovery|This plugin stopped/.test(await text());
  const action = async (index, name) => {
    await rows().nth(index).hover();
    await rows().nth(index).getByRole("button", { name }).first().click();
    await sleep(5000);
    expect(!(await stopped()), `the plugin stopped after ${name}: ${errors.findLast(line => /too-large|trapped|refus/.test(line))?.slice(0, 200)}`);
  };
  const state = async index => (await rows().nth(index).innerText()).replace(/\n/g, " ");
  const EXCLUDE = /^(Exclude|Ausschließen|Weglassen)/i, INCLUDE = /^(Include|Aufnehmen|Einschließen|Verwenden)/i, REMOVE = /^(Remove|Entfernen)/i;
  const listed = await step("media", "media-list", async () => { await fresh(); return `${await rows().count()} rows`; }, { seconds: 200 });
  await step("media", "media-names", async () => {
    need(listed, "no photo rows");
    const first = await state(0);
    expect(!/stream-[0-9a-f]{8,}/.test(first), `rows are named by internal id instead of file name: ${first}`);
  });
  await step("media", "media-exclude-include", async () => {
    await fresh();
    await action(0, EXCLUDE);
    await until(async () => /excluded|ausgeschlossen|weggelassen/i.test(await state(0)), 15, `row does not say excluded: ${await state(0)}`);
    await action(0, INCLUDE);
    await until(async () => !/excluded|ausgeschlossen/i.test(await state(0)), 15, "row still excluded");
  }, { seconds: 200 });
  await step("media", "media-exclude-two", async () => {
    await fresh();
    await action(0, EXCLUDE);
    await action(1, EXCLUDE);
    await until(async () => /excluded|ausgeschlossen|weggelassen/i.test(await state(1)), 15, `second row does not say excluded: ${await state(1)}`);
  }, { seconds: 200 });
  await step("media", "media-remove", async () => {
    await fresh();
    await action(0, REMOVE);
    await until(async () => /\b23 (photos|Fotos)/.test(await text()), 20, "photo count did not drop to 23");
  }, { seconds: 200 });
  await step("media", "contact-sheet", async () => {
    await samplePhotos();
    const window = page.locator('[id="framework.window.remodelingFrames"]');
    const gallery = window.getByRole("region", { name: /All photos|Alle Fotos/ });
    const cards = gallery.getByRole("list").getByRole("button");
    const back = window.getByRole("button", { name: /^(All photos|Alle Fotos)$/ });
    await until(async () => await cards.count() === 24, 30, "gallery did not show all 24 sample photos");
    await cards.nth(1).hover();
    await cards.nth(1).focus();
    await cards.nth(1).press("Enter");
    await until(() => seen(back), 20, "keyboard selection did not open the photo");
    await back.click();
    await until(async () => await cards.nth(1).getAttribute("aria-current") === "true", 20, "gallery lost the selected photo");
    expect(!(await stopped()), "the plugin stopped");
    return "24 photo cards, with keyboard selection and a retained selection on return";
  }, { seconds: 200 });
}

async function controlFlows() {
  let photos = false;
  await step("control", "run-start", async () => {
    await samplePhotos();
    photos = true;
    const how = await createFast();
    await until(async () => (await runState()) === "running", 180, "run never reported running");
    return how;
  }, { seconds: 300 });
  await step("control", "run-pause", async () => {
    need(photos, "no photos imported");
    await sleep(8000);
    await pressRun("pause", "toolRunPause");
    await until(async () => (await runState()) === "paused", 30, "not paused");
    await sleep(2000);
    const a = await progress();
    await sleep(8000);
    const b = await progress();
    expect(a.line === b.line, `progress moved while paused: ${a.line} -> ${b.line}`);
    return b.line;
  });
  await step("control", "run-resume", async () => {
    need(photos, "no photos imported");
    const a = await progress();
    await pressRun("resume", "toolRunResume");
    await until(async () => (await runState()) === "running", 30, "not running after Resume");
    await until(async () => (await progress()).line !== a.line, 90, "no progress after Resume", 2000);
  });
  await step("control", "run-cancel", async () => {
    need(photos, "no photos imported");
    await pressRun("cancel", "toolRunAbort");
    await idleAgain();
    await panel("media");
    await until(async () => /\b24 (photos|Fotos)/.test(await text()), 30, "24 photos not listed 30 s after Cancel");
    return "back to idle, 24 photos kept";
  });
}

async function reconstructionFlows(source, preset = "fast") {
  const photo = source === "photo", flow = preset !== "fast" ? `recon-${preset}` : photo ? "recon" : "recon-video";
  const tag = preset !== "fast" ? preset : source;
  let began, done = false;
  const running = await  step(flow, `${tag}-create`, async () => {
    if (photo) await samplePhotos();
    else {
      need(fs.existsSync(video), `no video at ${video}`);
      await open();
      const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 60000 }), bySuffix("remodeling-model.import-video").first().click()]);
      await chooser.setFiles(video);
      await until(() => seen(page.getByRole("button", { name: /^(Create model|Modell erstellen)$/ })), 240, "no Create model during video import", 2000);
      await until(async () => !(await seen(page.locator("[data-semio-import-band]"))) && await seen(page.locator('[data-semio-browser-documents="saved"]')), 600, "video import did not commit and save", 1000);
    }
    if (preset !== "fast") {
      await bySuffix(`remodeling-run.preset.${preset}`).first().click();
      await until(async () => (await bySuffix(`remodeling-run.preset.${preset}`).first().innerText()).includes("✓"), 15, `${preset} preset not marked`);
      await bySuffix("remodeling-run.create").first().click();
    }
    const how = preset === "fast" ? await createFast() : `${preset} preset`;
    began = Date.now();
    await until(async () => (await runState()) === "running", 180, "run never reported running");
    return how;
  }, { seconds: 900 });
  await  step(flow, `${tag}-progress`, async () => {
    need(running, "run did not start");
    const samples = [];
    for (let i = 0; i < 6 && (await runState()) === "running"; i++) {
      await sleep(12000);
      samples.push(await progress());
      await page.screenshot({ path: join(out, "shots", `${source}-live-${i}.png`) });
    }
    const percents = samples.map(s => s.percent).filter(p => p !== null);
    expect(new Set(samples.map(s => s.line)).size > 1, `progress line never changed: ${samples[0]?.line}`);
    expect(percents.length, `no overall percentage or time: ${samples.at(-1)?.line}`);
    expect(percents.every((p, i) => !i || p >= percents[i - 1]), `percent fell: ${percents}`);
    return `${samples.at(-1).line}; live preview: see shots/*-live-*.png`;
  }, { seconds: 200 });
  let automatic = false;
  await  step(flow, `${tag}-finish`, async () => {
    need(running, "run did not start");
    let idle = 0, notice = "";
    const state = await until(async () => {
      notice ||= /[^|]*(is ready|is finished|finished|ist fertig)[^|]*/i.exec(await text())?.[0] ?? "";
      const s = await runState();
      idle = s === "idle" ? idle + 1 : 0;
      return ["held", "applied", "failed"].includes(s) || idle > 8 ? s : null;
    }, runMinutes * 60, "run not finished", 3000);
    const took = Math.round((Date.now() - began) / 1000);
    expect(state !== "failed" && state !== "idle", `run ended ${state} after ${took} s`);
    if (state === "held") {
      await sleep(15000);
      if ((await runState()) === "held") {
        await pressRun("apply", "toolRunFinalize");
        await until(async () => (await runState()) !== "held", 180, "Finalize had no effect", 2000);
        done = true;
        throw Error(`not applied by itself, needed Finalize (${took} s)`);
      }
    }
    done = automatic = true;
    return `${took} s, applied by itself; end text: ${notice.trim().slice(0, 160)}`;
  }, { seconds: runMinutes * 60 + 240 });
  const needs = () => need(done, "no finished reconstruction");
  await step(flow, `${tag}-verdict`, async () => {
    needs();
    return (await until(async () => VERDICT.exec(await text()), 30, "no verdict shown"))[0].slice(0, 260);
  });
  await step(flow, `${tag}-result-shown`, async () => {
    needs();
    await closePanels();
    const v = await modelInView(90);
    await page.screenshot({ path: join(out, "shots", `${source}-result.png`) });
    expect(v.fill >= 0.3, `result fills only ${Math.round(v.fill * 100)} % of the view`);
    return `drawn ${v.wide} x ${v.tall} px`;
  });
  await editChain(flow, tag, done, source === "video" ? 60000 : 0);
  if (preset !== "fast") return automatic;
  for (const format of photo ? ["obj", "stl", "ply", "ply-cloud", "3mf", "glb", "usdz", "las", "colmap"] : ["ply", "ply-cloud", "usdz", "colmap"]) {
    await step(flow, `export-${source}-${format}`, async () => { needs(); return (await exported(format, source)).summary; });
  }
  let count = 0, sound = false;
  const reopenTimes = [];
  const back = async action => {
    const from = Date.now();
    await action();
    let waiting = "";
    await until(async () => {
      const body = await text().catch(() => "");
      if (watchOpening(body, from)) return false;
      const loading = /(Opening your saved|Restoring your work|Loading document|wird geöffnet)[^|]*/i.exec(body)?.[0];
      waiting = loading ?? waiting;
      if (loading || !/Saved in this browser|In diesem Browser gespeichert/.test(body) || /Nothing reconstructed yet|No photos of your own yet/.test(body)) return false;
      return view().then(v => v.area > 400, () => false);
    }, 200, `model not visible again (${waiting})`, 500);
    const seconds = Math.round((Date.now() - from) / 100) / 10;
    reopenTimes.push(seconds);
    note(`reopen ${source} model visible after ${seconds} s`);
    await page.screenshot({ path: join(out, "shots", `${source}-reopened-${reopenTimes.length}.png`) });
    await sleep(3000);
    await closePanels();
    const now = await triangles(`${source}-reopened`);
    expect(now === count, `triangles ${count} -> ${now}`);
    await closePanels();
    return seconds;
  };
  const reload = () => page.reload({ timeout: 150000 });
  const seenFlashes = () => flashed(0) ? `; ${flashed(0)}` : "";
  const NAME = `QA ${source}`;
  const list = async () => { await page.getByRole("button", { name: /^(Saved documents|Gespeicherte Dokumente)/ }).first().click(); await sleep(1500); };
  const rename = async () => {
    await list();
    await page.getByRole("button", { name: /^(Rename|Umbenennen):/ }).first().click();
    await page.getByRole("textbox", { name: /^(Name)$/ }).first().fill(NAME);
    await page.getByRole("button", { name: /^(Save name|Namen speichern)$/ }).click();
    await until(async () => (await text()).includes(NAME), 15, "rename did not show");
    await list();
  };
  const viaSaved = async () => {
    await page.getByRole("button", { name: /^(New document|Neues Dokument)$/ }).first().click();
    await until(() => seen(bySuffix("remodeling-model.import-photos")), 120, "no empty document");
    await list();
    await page.getByRole("button", { name: new RegExp(`^(Open|Öffnen): ${NAME}$`) }).click();
  };
  await step("reload", `${source}-reload-after`, async () => {
    needs();
    await sleep(5000);
    await closePanels();
    count = await triangles(`${source}-before-reload`);
    await closePanels();
    const seconds = await back(reload);
    sound = true;
    return `model visible ${seconds} s after reload, ${count} triangles${seenFlashes()}`;
  }, { seconds: 320 });
  const opened = () => { needs(); need(sound, "the first reload failed"); };
  await step("reload", `${source}-reload-twice`, async () => { opened(); return `second reload ${await back(reload)} s, third ${await back(reload)} s${seenFlashes()}`; }, { seconds: 500 });
  await step("reload", `${source}-saved-documents`, async () => { opened(); await rename(); return `reopened through Saved documents in ${await back(viaSaved)} s, again ${await back(viaSaved)} s${seenFlashes()}`; }, { seconds: 600 });
  await step("reload", `${source}-edit-after-reopen`, async () => {
    opened();
    const target = Math.round(count / 2);
    const after = await meshEdit(0, { targetTriangles: target });
    expect(after.triangles < count * 0.6, `simplify after reopening: ${count} -> ${after.triangles}`);
    count = after.triangles;
    await closePanels();
    await sleep(5000);
    return `simplified to ${count}, back ${await back(reload)} s after reload`;
  }, { seconds: 360 });
  await step("reload", `${source}-reload-during-run`, async () => {
    opened();
    await byId("framework.category.tool").click().catch(() => {});
    if (await seen(byId("tool.reconstruction"))) await byId("tool.reconstruction").click();
    const again = page.getByRole("button", { name: /^(Run again|Erneut rechnen|Create model|Modell erstellen)$/ }).first();
    if (await seen(again)) await again.click();
    else { await panel("run"); await live("toolRunStart").first().click(); }
    await until(async () => (await runState()) === "running", 180, "second run not running");
    await sleep(20000);
    return `finished model back ${await back(reload)} s after reloading mid-run`;
  }, { seconds: 480 });
  return automatic;
}

async function selectTool(id) {
  if (!(await seen(byId(id)))) await byId("framework.category.tool").click();
  await until(() => seen(byId(id)), 15, `tool ${id} not offered`);
  if ((await byId(id).getAttribute("aria-selected")) !== "true") await byId(id).click();
  await sleep(1500);
}

const statedTriangles = async () => Number(/Triangles after: (\d+)/.exec(await text())?.[1] ?? NaN);
async function shownTriangles() {
  await panel("results");
  const found = await until(async () => /(\d+) (triangles|Dreiecke)/i.exec(await text()), 30, "Results panel states no triangle count");
  return Number(found[1]);
}
async function settled() {
  await until(async () => { const body = await text(); return /Saved in this browser|In diesem Browser gespeichert/.test(body) && !/Saving in this browser|Finalizing/.test(body); }, 120, "the edit was never saved", 1000);
  await sleep(4000);
}
async function applyEdit() {
  const stated = await statedTriangles();
  await pressRun("apply", "toolRunFinalize");
  await until(async () => (await runState()) !== "held", 180, "Finalize had no effect", 1000);
  await settled();
  return stated;
}
async function agree(tag, expected) {
  let file = await exported("ply", tag);
  for (let i = 0; i < 5 && expected && file.triangles !== expected; i++) { await sleep(5000); file = await exported("ply", tag); }
  let shown = await shownTriangles();
  for (let i = 0; i < 6 && shown !== file.triangles; i++) { await sleep(5000); shown = await shownTriangles(); }
  if (shown !== file.triangles) note(`stale Results panel in ${tag}: ${shown} instead of ${file.triangles} after 30 s`);
  file.shown = shown;
  await closePanels();
  expect(!expected || file.triangles === expected, `run says ${expected}, PLY export has ${file.triangles}`);
  await page.screenshot({ path: join(out, "shots", `${tag}-view.png`) });
  expect((await view()).area > 400, "no model in the view");
  return file;
}

const flashes = [];
function watchOpening(body, from) {
  const stopped = /[^|]*(Plugin Recovery|This plugin stopped)[^|]*/.exec(body)?.[0];
  expect(!stopped, `the plugin stopped after ${Math.round((Date.now() - from) / 1000)} s: ${stopped}`);
  const said = /could not be opened/.test(body), open = flashes.at(-1);
  if (said && !(open && open.gone === undefined)) flashes.push({ from: Date.now(), after: (Date.now() - from) / 1000 });
  if (!said && open && open.gone === undefined) { open.gone = (Date.now() - open.from) / 1000; note(`"could not be opened" shown ${open.after.toFixed(1)} s after reopening, gone after ${open.gone.toFixed(1)} s`); }
  const pending = flashes.at(-1);
  expect(!(pending && pending.gone === undefined && Date.now() - pending.from > 10000), `saved document could not be opened (message stays longer than 10 s)`);
  return said;
}
const flashed = since => flashes.slice(since).map(f => `"could not be opened" flashed for ${f.gone?.toFixed(1)} s`).join(", ");

async function comeBack(action, limit = 300) {
  const from = Date.now();
  await action();
  let waiting = "";
  await until(async () => {
    const body = await text().catch(() => "");
    if (watchOpening(body, from)) return false;
    const loading = /(Opening your saved|Restoring your work|Loading document|wird geöffnet)[^|]*/i.exec(body)?.[0];
    waiting = loading ?? waiting;
    if (loading || !/Saved in this browser|In diesem Browser gespeichert/.test(body) || /Nothing reconstructed yet|No photos of your own yet/.test(body)) return false;
    return view().then(v => v.area > 400, () => false);
  }, limit, `model not visible again (${waiting})`, 500);
  return Math.round((Date.now() - from) / 100) / 10;
}

async function editChain(flow, tag, ready, large, withReload = true) {
  let count = 0;
  const needs = () => { need(ready, "no finished reconstruction"); need(count, "no triangle count before the edit"); };
  const stale = () => errors.filter(line => line.startsWith(`stale Results panel in ${tag}-`));
  await step(flow, `${tag}-edit-start`, async () => {
    need(ready, "no finished reconstruction");
    await closePanels();
    count = (await agree(`${tag}-start`)).triangles;
    return `${count} triangles`;
  });
  const run = async (index, settings) => {
    await selectTool("tool.meshEdit");
    await panel("mesh");
    await bySuffix("remodeling-mesh.operation.control").first().click();
    await page.getByRole("listbox").getByRole("option").nth(index).click();
    await sleep(1000);
    for (const [field, value] of Object.entries(settings)) {
      const input = bySuffix(`remodeling-mesh.${field}.control`).first();
      await input.fill(String(value)); await input.press("Enter"); await sleep(800);
    }
    await panel("run");
    await live("toolRunStart").first().click();
    await until(async () => { const state = await runState(); expect(state !== "failed", `edit failed: ${/(Failed|not valid)[^|]*/.exec(await text())?.[0]}`); return state === "held"; }, 240, "edit never finished", 1000);
    return applyEdit();
  };
  const edit = (name, body) => step(flow, `${tag}-edit-${name}`, async () => { needs(); return body(); }, { seconds: 600 });
  if (large) await edit(`large-simplify-${large}`, async () => {
    const before = count, stated = await run(0, { targetTriangles: large });
    count = (await agree(`${tag}-large`, stated)).triangles;
    expect(count <= large * 1.02 && count < before, `asked ${large}: ${before} -> ${count}`);
    return `${before} -> ${count} in run, export and Results panel`;
  });
  await edit("simplify", async () => {
    const before = count, stated = await run(0, { targetTriangles: 30000 });
    count = (await agree(`${tag}-simplify`, stated)).triangles;
    expect(count <= 30600 && count < before, `asked 30000: ${before} -> ${count}`);
    return `${before} -> ${count}`;
  });
  await edit("smooth", async () => {
    const first = (await exported("ply", `${tag}-presmooth`)).bytes;
    await closePanels();
    const stated = await run(1, {});
    const after = await agree(`${tag}-smooth`, stated || count);
    expect(!after.bytes.equals(first), "smoothing changed no vertex in the export");
    return `${count} triangles kept, vertices moved`;
  });
  await edit("delete-faces", async () => {
    await closePanels();
    await selectTool("tool.reconstruction");
    if (!(await seen(byId("selectMarquee")))) await byId("framework.window.remodelingMain.utilityBar.unfold").click();
    await byId("selectMarquee").click();
    await sleep(2500);
    const v = await modelInView();
    const [x, y] = v.point;
    await page.mouse.move(x - 40, y - 40); await page.mouse.down(); await page.mouse.move(x + 40, y + 40, { steps: 8 }); await page.mouse.up();
    await sleep(3000);
    await page.screenshot({ path: join(out, "shots", `${tag}-selected.png`) });
    await page.keyboard.press("Delete");
    await sleep(3000);
    await panel("run");
    await until(async () => (await runState()) === "held", 180, "no preview to finalize after Delete", 1000);
    const stated = await applyEdit();
    const before = count;
    count = (await agree(`${tag}-delete`, stated)).triangles;
    expect(count < before && count > before * 0.3, `delete: ${before} -> ${count}`);
    await byId("select").click().catch(() => {});
    return `${before} -> ${count}`;
  });
  await edit("fill-holes", async () => {
    const before = count, stated = await run(2, { maxRimVertices: 10000 });
    count = (await agree(`${tag}-fill`, stated)).triangles;
    expect(count >= before, `fill holes: ${before} -> ${count}`);
    return `${before} -> ${count}`;
  });
  await edit("results-panel-current", async () => { expect(!stale().length, stale().join("; ")); return "triangle count followed every edit"; });
  if (withReload) await edit("reload-compare", async () => {
    await sleep(3000);
    const seconds = await comeBack(() => page.reload({ timeout: 150000 }));
    await sleep(3000);
    await closePanels();
    const file = await agree(`${tag}-after-reload`, count);
    return `${count} triangles in export (panel ${file.shown}) and model in view ${seconds} s after reload`;
  });
}

async function cropFlows() {
  await step("c7", "crop-smaller-box", async () => {
    await sample();
    const original = await exported("ply", "crop-before");
    await panel("align");
    const press = page.locator('[id="panel:remodeling.align/remodeling-align.region.propose"]').getByRole("button").first();
    await until(() => press.isEnabled(), 30, "Propose region stays disabled");
    await press.click();
    const field = name => bySuffix(`remodeling-align.region.${name}`).locator("input").first();
    await until(async () => (await field("wz").count()) > 0, 30, "no box size fields after Propose");
    const box = {};
    for (const name of ["wx", "wy", "wz"]) {
      const value = Number((await field(name).inputValue()).replace(",", "."));
      box[name] = Math.round(value * 0.6 * 1000) / 1000;
      await field(name).fill(String(box[name])); await field(name).press("Enter"); await sleep(1500);
    }
    await page.screenshot({ path: join(out, "shots", "crop-box.png") });
    await selectTool("tool.meshEdit");
    await panel("mesh");
    await bySuffix("remodeling-mesh.operation.control").first().click();
    await page.getByRole("listbox").getByRole("option").nth(6).click();
    await sleep(1000);
    await panel("run");
    await live("toolRunStart").first().click();
    await until(async () => (await runState()) === "held", 180, "crop never finished", 1000);
    await applyEdit();
    const after = await exported("ply", "crop-after");
    await closePanels();
    const sizes = [box.wx, box.wy, box.wz];
    expect(after.triangles > 0 && after.triangles < original.triangles && after.size.every((size, i) => size <= sizes[i] * 1.05 + 0.02), `box ${sizes}: model ${original.size.map(v => v.toFixed(3))} ${original.triangles} -> ${after.size.map(v => v.toFixed(3))} ${after.triangles}`);
    return `box ${sizes}: ${original.triangles} -> ${after.triangles} tri, size ${after.size.map(v => v.toFixed(3))} inside the box`;
  }, { seconds: 400 });
  await step("c7", "saved-documents-no-empties", async () => {
    await sample();
    await sleep(3000);
    for (let i = 0; i < 3; i++) {
      await page.getByRole("button", { name: "New document" }).first().click();
      await until(() => seen(bySuffix("remodeling-model.import-photos")), 60, "no empty document");
      await sleep(3000);
    }
    await page.getByRole("button", { name: /^Saved documents/ }).first().click();
    await sleep(2000);
    const rows = await page.getByRole("button", { name: /^Open:/ }).count();
    expect(rows <= 2, `${rows} entries after three New document presses on one model`);
    return `${rows} entries after three New document presses`;
  });
  await step("c7", "frames-12mp-fitted", async () => {
    await samplePhotos(true);
    const source = fs.readdirSync(join(out, "photos")).filter(name => name.endsWith(".jpg")).sort().slice(0, 4);
    const canvas = await (await browser.newContext()).newPage();
    const files = [];
    for (const name of source) {
      const data = await canvas.evaluate(async base => {
        const image = await createImageBitmap(await (await fetch(`data:image/jpeg;base64,${base}`)).blob());
        const big = new OffscreenCanvas(4000, 3000);
        big.getContext("2d").drawImage(image, 0, 0, 4000, 3000);
        const bytes = new Uint8Array(await (await big.convertToBlob({ type: "image/jpeg", quality: 0.92 })).arrayBuffer());
        let packed = ""; for (let k = 0; k < bytes.length; k += 32768) packed += String.fromCharCode(...bytes.subarray(k, k + 32768));
        return btoa(packed);
      }, fs.readFileSync(join(out, "photos", name)).toString("base64"));
      files.push(join(out, "photos", `big-${name}`));
      fs.writeFileSync(files.at(-1), Buffer.from(data, "base64"));
    }
    await canvas.context().close();
    await open();
    const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 60000 }), bySuffix("remodeling-model.import-photos").first().click()]);
    await chooser.setFiles(files);
    await until(async () => /4 (pictures are ready|photos)/.test(await text()), 120, "4 photos never listed", 2000);
    await sleep(8000);
    const clip = await page.locator('[id="framework.window.remodelingFrames"] canvas').first().boundingBox();
    const shot = (await page.screenshot({ clip })).toString("base64");
    const helper = await (await browser.newContext()).newPage();
    const drawn = await helper.evaluate(async png => {
      const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${png}`)).blob());
      const canvas = new OffscreenCanvas(image.width, image.height), draw = canvas.getContext("2d");
      draw.drawImage(image, 0, 0);
      const { data, width, height } = draw.getImageData(0, 0, image.width, image.height);
      const rows = new Array(height).fill(0), cols = new Array(width).fill(0);
      for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) { const i = 4 * (y * width + x); const spread = Math.max(data[i], data[i + 1], data[i + 2]) - Math.min(data[i], data[i + 1], data[i + 2]); if (spread > 40 || data[i] + data[i + 1] + data[i + 2] < 360) { rows[y]++; cols[x]++; } }
      const solid = (list, full) => list.map((n, i) => n > full * 0.5 ? i : -1).filter(i => i >= 0);
      const ys = solid(rows, width), xs = solid(cols, ys.length || height);
      return { canvas: [width, height], wide: xs.length, tall: ys.length };
    }, shot);
    await helper.context().close();
    const ratio = drawn.tall / drawn.wide;
    expect(Math.abs(ratio - 0.75) < 0.1, `picture drawn ${drawn.wide} x ${drawn.tall} px in a ${drawn.canvas} canvas, not the whole 4:3 picture`);
    return `whole picture drawn ${drawn.wide} x ${drawn.tall} px`;
  }, { seconds: 400 });
}

function memory() {
  const rows = execSync("ps -axo pid=,ppid=,rss=").toString().trim().split("\n").map(line => line.trim().split(/\s+/).map(Number));
  const own = new Set([process.pid]);
  for (let grew = true; grew;) { grew = false; for (const [pid, parent] of rows) if (own.has(parent) && !own.has(pid)) { own.add(pid); grew = true; } }
  own.delete(process.pid);
  return Math.round(rows.filter(([pid]) => own.has(pid)).reduce((sum, row) => sum + row[2], 0) / 1024);
}
async function awaitRun() {
  const from = Date.now();
  await until(async () => (await runState()) === "running", 300, "run never reported running");
  let last = "", peak = 0;
  const state = await until(async () => {
    const body = await text();
    expect(!/Plugin Recovery|This plugin stopped/.test(body), `the plugin stopped during the run: ${last}`);
    last = (await progress()).line || last;
    peak = Math.max(peak, memory());
    const now = await runState();
    return ["held", "applied", "failed"].includes(now) ? now : null;
  }, runMinutes * 60, `run not finished, last: ${last}`, 5000);
  const took = Math.round((Date.now() - from) / 1000);
  expect(state === "applied", `run ended ${state} after ${took} s: ${/(No model could be created)[^|]*(\|[^|]*){0,2}/.exec(await text())?.[0]}; last: ${last}`);
  await sleep(8000);
  return { took, peak, verdict: VERDICT.exec(await text())?.[0]?.trim() };
}
async function measured(tag, run) {
  await closePanels();
  await page.screenshot({ path: join(out, "shots", `${tag}-result.png`) });
  const file = await exported("ply", tag);
  await closePanels();
  return `${run.took} s, ${file.triangles} triangles, browser memory peak ${run.peak} MB; ${run.verdict}`;
}
async function choosePreset(name) {
  await panel("parameters");
  await bySuffix("remodeling-parameters.preset.control").first().click();
  await page.getByRole("listbox").getByRole("option", { name }).click();
  await sleep(3000);
  await closePanels();
}
async function runAgain() {
  const again = page.getByRole("button", { name: /^Run again$/ }).first();
  if (await seen(again)) await again.click();
  else { await selectTool("tool.reconstruction"); await panel("run"); await live("toolRunStart").first().click(); }
}
async function importFiles(files) {
  const button = bySuffix("remodeling-model.import-photos").first();
  const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 60000 }), button.click()]);
  await chooser.setFiles(files);
}

async function sixtyFlows() {
  const folder = join(out, "photos", "big");
  let files = [], count = 0, ready = false;
  const run = async (tag, start) => {
    await start();
    const done = await awaitRun();
    const line = await measured(tag, done);
    count = (await triangles(`${tag}-count`));
    await closePanels();
    return line;
  };
  const reload = async tag => {
    const seconds = await comeBack(() => page.reload({ timeout: 300000 }), 400);
    await sleep(3000);
    await closePanels();
    const after = await triangles(`${tag}-reloaded`);
    expect(after === count, `triangles ${count} -> ${after}`);
    await closePanels();
    return `back ${seconds} s after reload, ${after} triangles`;
  };
  const made = await step("s60", "s60-import", async () => {
    const source = (await samplePhotos(true)).sort();
    files = await enlarge(source, 60, folder);
    await open();
    const from = Date.now();
    await importFiles(files);
    await until(async () => /60 (pictures are ready|photos)/.test(await text()), 600, "60 photos never listed", 2000);
    await until(async () => /Saved in this browser/.test(await text()), 300, "import never saved", 2000);
    return `import ${Math.round((Date.now() - from) / 1000)} s, browser memory ${memory()} MB`;
  }, { seconds: 1500 });
  ready = await step("s60", "s60-run-1", async () => { need(made, "no photos"); return run("s60-first", createFast); }, { seconds: runMinutes * 60 + 500 });
  const again = await step("s60", "s60-run-again", async () => { need(ready, "first run failed"); return run("s60-second", runAgain); }, { seconds: runMinutes * 60 + 500 });
  await step("s60", "s60-reload", async () => { need(ready && count, "no result"); return reload("s60"); }, { seconds: 600 });
  await step("s60", "s60-run-after-reload", async () => { need(ready, "first run failed"); return run("s60-third", runAgain); }, { seconds: runMinutes * 60 + 500 });
  fs.rmSync(folder, { recursive: true, force: true });
}

async function enlarge(source, count, folder) {
  expect(source.length === 24, `captured ${source.length} sample photos`);
  fs.mkdirSync(folder, { recursive: true });
  const canvas = await (await browser.newContext()).newPage();
  const files = [];
  for (let i = 0; i < count; i++) {
    const data = await canvas.evaluate(async ({ base, seed }) => {
      const image = await createImageBitmap(await (await fetch(`data:image/jpeg;base64,${base}`)).blob());
      const big = new OffscreenCanvas(4000, 3000), draw = big.getContext("2d");
      draw.drawImage(image, 0, 0, 4000, 3000);
      const pixels = draw.getImageData(0, 0, 4000, 3000);
      let state = seed * 2654435761 >>> 0 || 1;
      for (let k = 0; k < pixels.data.length; k += 4) { state ^= state << 13; state >>>= 0; state ^= state >>> 17; state ^= state << 5; state >>>= 0; const n = (state % 25) - 12; pixels.data[k] += n; pixels.data[k + 1] += n; pixels.data[k + 2] += n; }
      draw.putImageData(pixels, 0, 0);
      const bytes = new Uint8Array(await (await big.convertToBlob({ type: "image/jpeg", quality: 0.92 })).arrayBuffer());
      let text = ""; for (let k = 0; k < bytes.length; k += 32768) text += String.fromCharCode(...bytes.subarray(k, k + 32768));
      return btoa(text);
    }, { base: fs.readFileSync(source[i % 24]).toString("base64"), seed: i + 1 });
    files.push(join(folder, `big-${String(i).padStart(2, "0")}.jpg`));
    fs.writeFileSync(files.at(-1), Buffer.from(data, "base64"));
  }
  await canvas.context().close();
  return files;
}

async function longFlows() {
  let fast = false;
  fast = await step("long", "long-fast", async () => {
    await samplePhotos();
    await createFast();
    return measured("long-fast", await awaitRun());
  }, { seconds: runMinutes * 60 + 500 });
  for (const [tag, name] of [["balanced", /^Balanced/], ["detailed", /^Detailed/]]) {
    await step("long", `long-${tag}`, async () => {
      need(fast, "no first run");
      await choosePreset(name);
      await runAgain();
      return measured(`long-${tag}`, await awaitRun());
    }, { seconds: runMinutes * 60 + 500 });
  }
  await editChain("long", "long-edits", fast, 0, false);
  await step("long", "long-video", async () => {
    need(fast, "no first run");
    need(fs.existsSync(video), `no video at ${video}`);
    await closePanels();
    await page.getByRole("button", { name: "New document" }).first().click();
    await until(() => seen(bySuffix("remodeling-model.import-video")), 120, "no empty document");
    const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 60000 }), bySuffix("remodeling-model.import-video").first().click()]);
    await chooser.setFiles(video);
    await until(() => seen(page.getByRole("button", { name: /^Create model$/ })), 300, "no Create model after the video import", 2000);
    await sleep(10000);
    await createFast();
    return measured("long-video", await awaitRun());
  }, { seconds: runMinutes * 60 + 800 });
  await step("long", "long-video-reload", async () => {
    need(fast, "no first run");
    const before = await triangles("long-video-before");
    await closePanels();
    const seconds = await comeBack(() => page.reload({ timeout: 300000 }), 400);
    await sleep(3000);
    await closePanels();
    const after = await triangles("long-video-after");
    expect(before === after, `triangles ${before} -> ${after}`);
    return `video result back ${seconds} s after reload, ${after} triangles`;
  }, { seconds: 600 });
}

async function hopelessFlows() {
  const draw = async (kind, count, source) => {
    const canvas = await (await browser.newContext()).newPage();
    const files = [];
    for (let i = 0; i < count; i++) {
      const data = await canvas.evaluate(async ({ seed }) => {
        const image = new OffscreenCanvas(1600, 1200), draw = image.getContext("2d");
        let state = (seed + 1) * 2654435761 >>> 0;
        const random = () => { state ^= state << 13; state >>>= 0; state ^= state >>> 17; state ^= state << 5; state >>>= 0; return state / 4294967296; };
        const colour = () => `hsl(${random() * 360} ${40 + random() * 50}% ${20 + random() * 60}%)`;
        draw.fillStyle = colour(); draw.fillRect(0, 0, 1600, 1200);
        for (let k = 0; k < 500; k++) { draw.fillStyle = colour(); draw.save(); draw.translate(random() * 1600, random() * 1200); draw.rotate(random() * 6.3); if (random() < 0.5) draw.fillRect(-20, -20, 10 + random() * 90, 10 + random() * 90); else { draw.beginPath(); draw.arc(0, 0, 5 + random() * 50, 0, 6.3); draw.fill(); } draw.restore(); }
        const bytes = new Uint8Array(await (await image.convertToBlob({ type: "image/jpeg", quality: 0.9 })).arrayBuffer());
        let packed = ""; for (let k = 0; k < bytes.length; k += 32768) packed += String.fromCharCode(...bytes.subarray(k, k + 32768));
        return btoa(packed);
      }, { seed: i * 7919 });
      files.push(join(out, "photos", `${kind}-${String(i).padStart(2, "0")}.jpg`));
      fs.writeFileSync(files.at(-1), Buffer.from(data, "base64"));
    }
    await canvas.context().close();
    return files;
  };
  const copies = async () => {
    const source = (await samplePhotos(true)).sort()[0];
    return Array.from({ length: 8 }, (_, i) => { const path = join(out, "photos", `same-${i}.jpg`); fs.copyFileSync(source, path); return path; });
  };
  const rotation = async () => {
    const canvas = await (await browser.newContext()).newPage();
    const frames = await canvas.evaluate(async () => {
      const wide = 4096, high = 2048, world = new OffscreenCanvas(wide, high), draw = world.getContext("2d");
      let state = 12345;
      const random = () => { state ^= state << 13; state >>>= 0; state ^= state >>> 17; state ^= state << 5; state >>>= 0; return state / 4294967296; };
      draw.fillStyle = "#777"; draw.fillRect(0, 0, wide, high);
      for (let k = 0; k < 9000; k++) { draw.fillStyle = `hsl(${random() * 360} ${30 + random() * 60}% ${15 + random() * 70}%)`; draw.fillRect(random() * wide, random() * high, 4 + random() * 40, 4 + random() * 40); }
      const source = draw.getImageData(0, 0, wide, high).data, result = [];
      for (let i = 0; i < 12; i++) {
        const yaw = i * 7 * Math.PI / 180, view = new OffscreenCanvas(1600, 1200), paint = view.getContext("2d"), pixels = paint.createImageData(1600, 1200);
        for (let y = 0; y < 1200; y++) for (let x = 0; x < 1600; x++) {
          const dx = x - 800, dy = y - 600, dz = 1300;
          const rx = dx * Math.cos(yaw) + dz * Math.sin(yaw), rz = -dx * Math.sin(yaw) + dz * Math.cos(yaw);
          const u = Math.floor((Math.atan2(rx, rz) / (2 * Math.PI) + 0.5) * wide) % wide, v = Math.floor((Math.asin(dy / Math.hypot(rx, dy, rz)) / Math.PI + 0.5) * high);
          const from = 4 * (v * wide + u), to = 4 * (y * 1600 + x);
          pixels.data[to] = source[from]; pixels.data[to + 1] = source[from + 1]; pixels.data[to + 2] = source[from + 2]; pixels.data[to + 3] = 255;
        }
        paint.putImageData(pixels, 0, 0);
        const bytes = new Uint8Array(await (await view.convertToBlob({ type: "image/jpeg", quality: 0.92 })).arrayBuffer());
        let packed = ""; for (let k = 0; k < bytes.length; k += 32768) packed += String.fromCharCode(...bytes.subarray(k, k + 32768));
        result.push(btoa(packed));
      }
      return result;
    });
    await canvas.context().close();
    return frames.map((data, i) => { const path = join(out, "photos", `rotation-${String(i).padStart(2, "0")}.jpg`); fs.writeFileSync(path, Buffer.from(data, "base64")); return path; });
  };
  for (const [kind, make, count] of [["same-picture", copies, 8], ["unrelated", () => draw("unrelated", 12), 12], ["pure-rotation", rotation, 12]]) {
    await step("hopeless", `hopeless-${kind}`, async () => {
      const files = await make();
      await open();
      const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 60000 }), bySuffix("remodeling-model.import-photos").first().click()]);
      await chooser.setFiles(files);
      const listed = await until(async () => new RegExp(`\\b${count} (pictures are ready|photos)`).test(await text()), 180, "not listed", 2000).then(() => true, () => false);
      await sleep(3000);
      await page.screenshot({ path: join(out, "shots", `${kind}-imported.png`) });
      const create = page.getByRole("button", { name: /^Create model$/ }).first();
      if (!listed || !(await seen(create))) return `not accepted as ${count} photos: ${(await text()).split("Fullscreen |").at(-1).slice(0, 500)}`;
      const from = Date.now();
      await createFast();
      await sleep(5000);
      let quiet = 0;
      await until(async () => { const state = await runState(); quiet = state === "idle" ? quiet + 1 : 0; return ["applied", "failed", "held"].includes(state) || quiet > 10; }, 600, "the run never ended", 3000);
      await sleep(6000);
      await page.screenshot({ path: join(out, "shots", `${kind}-end.png`) });
      const body = await text();
      const said = (body.match(/[^|]*(could be created|could not|not enough|too few|same|overlap|model is ready|result is poor|Failed|sharp)[^|]*/gi) ?? []).slice(0, 6).join(" // ").slice(0, 600);
      const state = await runState();
      const exportable = await canExport("ply").catch(() => false);
      const reason = /No model could be created\.\s*\|?\s*([^|]*)/.exec(body)?.[1]?.trim() ?? "";
      const summary = `${Math.round((Date.now() - from) / 1000)} s, state ${state}, exportable model: ${exportable}; first line after the headline: "${reason}"; ${said}`;
      const fitting = { "same-picture": /same spot|same picture|identical|same view/i, unrelated: /too few details|do not belong|different|overlap/i, "pure-rotation": /same spot/i }[kind];
      expect(fitting.test(reason), `reason does not fit the set: ${summary}`);
      expect(!/It looks good|Some parts may be weak/.test(body), `confident model from a set that cannot work: ${summary}`);
      expect(/could be created|could not|not enough|too few|same picture|overlap|poor/i.test(said), `no understandable message: ${summary}`);
      return summary;
    }, { seconds: 800 });
  }
}

async function meshEdit(index, settings = {}) {
  await selectTool("tool.meshEdit");
  await panel("mesh");
  await bySuffix("remodeling-mesh.operation.control").first().click();
  await page.getByRole("listbox").getByRole("option").nth(index).click();
  await sleep(1000);
  for (const [field, value] of Object.entries(settings)) {
    const input = bySuffix(`remodeling-mesh.${field}.control`).first();
    await input.fill(String(value)); await input.press("Enter"); await sleep(800);
  }
  await panel("run");
  await live("toolRunStart").first().click();
  await until(async () => { const s = await runState(); expect(s !== "failed", `edit failed: ${/(Failed|not valid|Fehlgeschlagen)[^|]*/.exec(await text())?.[0]}`); return s === "held"; }, 90, "edit never finished");
  await pressRun("apply", "toolRunFinalize");
  await until(async () => (await runState()) !== "held", 90, "Finalize had no effect");
  await sleep(2000);
  return exported("ply", "mesh-edit");
}

async function meshFlows() {
  let original = 0;
  const ready = await step("mesh", "mesh-setup", async () => {
    await sample();
    original = await triangles("mesh-original");
    await closePanels();
    return `${original} triangles`;
  });
  const needs = () => need(ready, "no sample model");
  const utility = async id => {
    if (!(await seen(byId(id)))) await byId("framework.window.remodelingMain.utilityBar.unfold").click();
    await byId(id).click();
    await sleep(800);
  };
  const preview = async () => { await sleep(2000); await panel("run"); await until(async () => (await runState()) === "held", 60, "no preview to finalize after the edit"); };
  const finalize = async () => { await pressRun("apply", "toolRunFinalize"); await until(async () => (await runState()) !== "held", 90, "Finalize had no effect"); await sleep(2000); };
  const undo = async () => { await page.keyboard.press("ControlOrMeta+z"); await sleep(2500); };
  const restore = async () => {
    await closePanels();
    if ((await runState()) === "held") { await panel("run"); await live("toolRunAbort").first().click(); await sleep(1500); }
    for (let i = 0; i < 3 && (await triangles("restore")) !== original; i++) { await closePanels(); await undo(); }
    await closePanels();
  };
  const fresh = async () => { await sample(); await sleep(2000); };
  const select = {
    async click() { const v = await modelInView(); await page.mouse.click(...v.point); },
    async rect() { const v = await modelInView(); const [x, y] = v.point; await page.mouse.move(x - 45, y - 45); await page.mouse.down(); await page.mouse.move(x + 45, y + 45, { steps: 8 }); await page.mouse.up(); },
  };
  for (const way of ["click", "rect"]) {
    await step("mesh", `mesh-select-${way}-delete`, async () => {
      needs(); await fresh();
      await utility("selectMarquee");
      await select[way]();
      await sleep(1500);
      await page.keyboard.press("Delete");
      await preview();
      await finalize();
      const left = await triangles(`delete-${way}`);
      expect(left < original && left > original * 0.3, `triangles ${original} -> ${left}`);
      await closePanels(); await undo();
      const again = await triangles(`delete-${way}-undo`);
      expect(again === original, `undo gives ${again}, expected ${original}`);
      return `deleted ${original - left} triangles, undo restored`;
    }, { seconds: 200 });
  }
  await step("mesh", "mesh-delete-preview-undo", async () => {
    needs(); await fresh();
    await utility("selectMarquee");
    const look = async name => { await page.screenshot({ path: join(out, "shots", `undo-${name}.png`) }); return (await view()).area; };
    const before = await look("1-before");
    await select.rect();
    await sleep(2000);
    await look("2-selected");
    await page.keyboard.press("Delete");
    await sleep(3000);
    const previewed = await look("3-preview");
    await preview();
    await closePanels();
    await undo();
    await sleep(5000);
    const undone = await look("4-undo");
    const left = await triangles("preview-undo");
    await closePanels();
    const areas = `solid model pixels before ${before}, preview ${previewed}, after undo ${undone}; triangles ${left}`;
    expect(undone > before * 0.8 && left === original, `model damaged or gone: ${areas}`);
    return `model stays in the 3D view; ${areas}`;
  }, { seconds: 200 });
  const edit = async (index, settings) => { await fresh(); return meshEdit(index, settings); };
  await step("mesh", "mesh-simplify", async () => {
    needs();
    const after = await edit(0, { targetTriangles: 3000 });
    expect(after.triangles <= 3100 && after.triangles > 1000, `triangles ${original} -> ${after.triangles}`);
    await closePanels(); await undo();
    expect((await triangles("simplify-undo")) === original, "undo did not restore");
    return `${original} -> ${after.triangles}`;
  }, { seconds: 240 });
  await step("mesh", "mesh-smooth", async () => {
    needs();
    const after = await edit(1);
    const before = fs.readdirSync(join(out, "downloads")).find(name => name.startsWith("mesh-original-ply"));
    expect(after.triangles === original && !after.bytes.equals(fs.readFileSync(join(out, "downloads", before))), "smoothing changed nothing or the triangle count");
  }, { seconds: 240 });
  await step("mesh", "mesh-fill-holes", async () => {
    needs();
    const after = await edit(2, { maxRimVertices: 10000 });
    expect(after.triangles >= original, `triangles ${original} -> ${after.triangles}`);
    return `${original} -> ${after.triangles}`;
  }, { seconds: 240 });
  await step("mesh", "mesh-crop", async () => {
    needs(); await fresh();
    await panel("align");
    const propose = page.locator('[id="panel:remodeling.align/remodeling-align.region.propose"]');
    const press = propose.getByRole("button").first();
    await until(() => press.isEnabled(), 30, `Propose region stays disabled`);
    await press.click();
    await until(async () => !/There is no region yet|Noch kein Arbeitsbereich/.test(await text()), 20, "Propose region produced no region");
    await byId("framework.category.tool").click();
    await byId("tool.meshEdit").click();
    await panel("mesh");
    await bySuffix("remodeling-mesh.operation.control").first().click();
    await page.getByRole("option").nth(6).click();
    await sleep(1000);
    await panel("run");
    await live("toolRunStart").first().click();
    await until(async () => { const s = await runState(); expect(s !== "failed", "crop failed"); return s === "held"; }, 90, "crop never finished");
    await finalize();
    const after = await triangles("crop");
    expect(after > 0, "crop removed everything");
    return `${original} -> ${after} (box as proposed, not shrunk)`;
  }, { seconds: 240 });
  await step("mesh", "measure-distance", async () => {
    needs(); await fresh();
    await utility("measure");
    await sleep(3000);
    const first = await modelInView();
    await page.mouse.click(...first.point); await sleep(2000);
    const second = await modelInView();
    await page.mouse.click(second.point[0] + Math.max(20, second.wide * 0.12), second.point[1] + second.tall * 0.12); await sleep(2000);
    await until(() => seen(bySuffix("remodeling-model.measure-clear")), 15, "two clicks give no measurement (no Clear measurement button)");
    return "distance drawn in the view, see screenshot for its value";
  }, { seconds: 200 });
}

async function bigFlows() {
  const folder = join(out, "photos", "big");
  let files = [], reopened = 0;
  const made = await step("big", "big-photos-generate", async () => {
    const source = (await samplePhotos(true)).sort();
    expect(source.length === 24, `captured ${source.length} sample photos`);
    fs.mkdirSync(folder, { recursive: true });
    const canvas = await (await browser.newContext()).newPage();
    for (let i = 0; i < bigCount; i++) {
      const data = await canvas.evaluate(async ({ base, seed }) => {
        const image = await createImageBitmap(await (await fetch(`data:image/jpeg;base64,${base}`)).blob());
        const big = new OffscreenCanvas(4000, 3000), draw = big.getContext("2d");
        draw.drawImage(image, 0, 0, 4000, 3000);
        const pixels = draw.getImageData(0, 0, 4000, 3000);
        let state = seed * 2654435761 >>> 0 || 1;
        for (let k = 0; k < pixels.data.length; k += 4) { state ^= state << 13; state >>>= 0; state ^= state >>> 17; state ^= state << 5; state >>>= 0; const n = (state % 25) - 12; pixels.data[k] += n; pixels.data[k + 1] += n; pixels.data[k + 2] += n; }
        draw.putImageData(pixels, 0, 0);
        const bytes = new Uint8Array(await (await big.convertToBlob({ type: "image/jpeg", quality: 0.92 })).arrayBuffer());
        let text = ""; for (let k = 0; k < bytes.length; k += 32768) text += String.fromCharCode(...bytes.subarray(k, k + 32768));
        return btoa(text);
      }, { base: fs.readFileSync(source[i % 24]).toString("base64"), seed: i + 1 });
      const path = join(folder, `big-${String(i).padStart(2, "0")}.jpg`);
      fs.writeFileSync(path, Buffer.from(data, "base64"));
      files.push(path);
    }
    await canvas.context().close();
    return `${bigCount} files of 4000x3000, ${Math.round(files.reduce((sum, f) => sum + fs.statSync(f).size, 0) / 1e6)} MB`;
  }, { seconds: 600 });
  const imported = await step("big", "big-import-save", async () => {
    need(made, "no photos");
    await open();
    const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 60000 }), bySuffix("remodeling-model.import-photos").first().click()]);
    const from = Date.now();
    await chooser.setFiles(files);
    const seenTexts = new Set();
    await until(async () => {
      const body = await text();
      for (const found of body.match(/[^|]*(reduc|shrunk|too large|too big|storage|full|MB|GB|not saved|of 60|\/60)[^|]*/gi) ?? []) seenTexts.add(found.trim().slice(0, 160));
      expect(!/Plugin Recovery|This plugin stopped/.test(body), "the plugin stopped during the import");
      return new RegExp(`${bigCount} (pictures are ready|photos)`).test(body) && !/\b\d+\/\d+\b/.test(body.split("Fullscreen |").at(-1).split("Tool |")[0]);
    }, 600, `${bigCount} photos never listed`, 2000);
    const took = Math.round((Date.now() - from) / 1000);
    await sleep(15000);
    const body = await text();
    const saved = /Saved in this browser[^|]*|[^|]*not saved[^|]*|Saving[^|]*/.exec(body)?.[0];
    const usage = await page.evaluate(async () => Math.round((await navigator.storage.estimate()).usage / 1e6));
    const notes = [...seenTexts].slice(-4).join(" // ");
    expect(/Saved in this browser/.test(body), `import ${took} s, not saved: ${saved}; ${notes}`);
    const rss = Math.round(Number(execSync("ps -axo rss=,command= | grep -E '[h]eadless|[m]s-playwright' | awk '{s+=$1} END {print s+0}'").toString()) / 1024);
    return `import ${took} s, browser processes ${rss} MB, "${saved}", storage used ${usage} MB, messages: ${notes || "none about size"}`;
  }, { seconds: 660 });
  await step("big", "big-reopen", async () => {
    need(imported, "import did not save");
    for (let i = 0; i < 2; i++) {
      const from = Date.now();
      await page.reload({ timeout: 300000 });
      await until(async () => {
        const body = await text().catch(() => "");
        expect(!/could not be opened|Plugin Recovery|This plugin stopped/.test(body), `failed to open after ${Math.round((Date.now() - from) / 1000)} s`);
        return !/Opening your saved|Restoring your work|Loading document/.test(body) && /60 (pictures|photos)|Your model is ready/.test(body);
      }, 300, "60 photos not back", 1000);
      reopened = Math.round((Date.now() - from) / 100) / 10;
    }
    return `second reopen ${reopened} s`;
  }, { seconds: 660 });
  await step("big", "big-reconstruct", async () => {
    need(imported, "import did not save");
    await closePanels();
    await createFast();
    const from = Date.now();
    await until(async () => (await runState()) === "running", 300, "run never reported running");
    let last = "", heap = 0;
    const state = await until(async () => {
      expect(!/Plugin Recovery|This plugin stopped/.test(await text()), `the plugin stopped during the run: ${last}`);
      last = (await progress()).line || last;
      heap = Math.max(heap, await page.evaluate(() => performance.memory?.usedJSHeapSize ?? 0));
      const s = await runState();
      return ["held", "applied", "failed"].includes(s) ? s : null;
    }, runMinutes * 60, `run not finished, last: ${last}`, 5000);
    const took = Math.round((Date.now() - from) / 1000);
    expect(state === "applied", `run ended ${state} after ${took} s: ${/(No model could be created|Failed)[^|]*(\|[^|]*)?/.exec(await text())?.[0]}`);
    await page.screenshot({ path: join(out, "shots", "big-result.png") });
    const verdict = VERDICT.exec(await text())?.[0];
    await until(async () => /Saved in this browser/.test(await text()), 120, "result never saved", 2000);
    await sleep(10000);
    const usage = await page.evaluate(async () => (await navigator.storage.estimate()).usage);
    const [archive] = await Promise.all([page.waitForEvent("download", { timeout: 180000 }), page.getByRole("button", { name: /^Download backup$/ }).first().click()]);
    const path = join(out, "downloads", `before-reload-${archive.suggestedFilename()}`);
    await archive.saveAs(path);
    note(`reopen sizes before reload: navigator.storage.estimate usage ${usage} B, backup archive ${fs.statSync(path).size} B at ${path}`);
    const back = Date.now();
    await page.reload({ timeout: 300000 });
    await until(async () => VERDICT.test(await text().catch(() => "")) || /Saved in this browser/.test(await text().catch(() => "")) && !/Opening your saved|Restoring your work|Loading document|Nothing reconstructed yet/.test(await text()), 400, "result not back after reload", 1000);
    return `${took} s, main thread heap up to ${Math.round(heap / 1e6)} MB; ${verdict}; with model reopened in ${((Date.now() - back) / 1000).toFixed(1)} s; storage ${usage} B, archive ${fs.statSync(path).size} B`;
  }, { seconds: runMinutes * 60 + 420 });
  const count = async tag => { const file = await exported("ply", tag); await closePanels(); return file.triangles; };
  const reloaded = async (tag, expected) => {
    const seconds = await comeBack(() => page.reload({ timeout: 300000 }), 400);
    await sleep(3000);
    await closePanels();
    const found = await count(`${tag}-reloaded`);
    expect(found === expected, `triangles ${expected} -> ${found}`);
    return seconds;
  };
  await step("big", "big-edit-reload", async () => {
    need(imported, "import did not save");
    await closePanels();
    const before = await count("big-edit-before");
    const after = await meshEdit(0, { targetTriangles: 30000 });
    await settled();
    await closePanels();
    expect(after.triangles < before, `simplify: ${before} -> ${after.triangles}`);
    return `${before} -> ${after.triangles}, back ${await reloaded("big-edit", after.triangles)} s after reload`;
  }, { seconds: 900 });
  await step("big", "big-two-runs-reload", async () => {
    need(imported, "import did not save");
    await closePanels();
    await selectTool("tool.reconstruction");
    await closePanels();
    const times = [];
    for (let i = 0; i < 2; i++) { await runAgain(); times.push((await awaitRun()).took); await closePanels(); }
    await settled();
    await closePanels();
    const triangles = await count("big-two-runs");
    const usage = await page.evaluate(async () => (await navigator.storage.estimate()).usage);
    return `runs ${times} s, ${triangles} triangles, storage ${usage} B, back ${await reloaded("big-two", triangles)} s after reload`;
  }, { seconds: runMinutes * 120 + 900 });
  fs.rmSync(folder, { recursive: true, force: true });
}

async function documentFlows() {
  await step("documents", "parameter-labels-de", async () => {
    await sample({ locale: "de-DE" });
    await panel("parameters");
    const rows = page.locator('[id^="panel:remodeling.parameters/remodeling-parameters.ingest."][role=treeitem]');
    await until(async () => (await rows.count()) > 0, 15, "no parameter rows");
    const sizes = await rows.evaluateAll(list => list.map(row => {
      const name = [...row.querySelectorAll("*")].find(e => [...e.childNodes].some(n => n.nodeType === 3 && n.textContent.trim() === row.getAttribute("aria-label")));
      return [row.getAttribute("aria-label"), Math.round(name?.getBoundingClientRect().width ?? 0), Math.round(row.getBoundingClientRect().width)];
    }));
    expect(sizes.every(size => size[1] >= 20), `name and row widths: ${JSON.stringify(sizes)}`);
    return JSON.stringify(sizes);
  });
  await step("documents", "parameter-labels", async () => {
    await sample();
    await panel("parameters");
    const rows = page.locator('[id^="panel:remodeling.parameters/remodeling-parameters.ingest."][role=treeitem]');
    await until(async () => (await rows.count()) > 0, 15, "no parameter rows");
    const squeezed = await rows.evaluateAll(list => list.filter(row => {
      const name = [...row.querySelectorAll("*")].find(e => [...e.childNodes].some(n => n.nodeType === 3 && n.textContent.trim() === row.getAttribute("aria-label")));
      return !name || name.getBoundingClientRect().width < 20;
    }).map(row => row.getAttribute("aria-label")));
    expect(!squeezed.length, `parameter names are squeezed to nothing: ${[...new Set(squeezed)].join(", ")}`);
  });
  let backup;
  const modelled = await step("documents", "backup-export", async () => {
    await sample();
    const button = page.getByRole("button", { name: /Download backup|Sicherung herunterladen/ }).first();
    await until(() => seen(button), 30, "no Download backup button");
    const [file] = await Promise.all([page.waitForEvent("download", { timeout: 60000 }), button.click()]);
    backup = join(out, "downloads", `backup-${file.suggestedFilename()}`);
    await file.saveAs(backup);
    expect(fs.statSync(backup).size > 100000, `backup only ${fs.statSync(backup).size} B`);
    return `${file.suggestedFilename()} ${fs.statSync(backup).size} B`;
  }, { seconds: 200 });
  const cleared = await step("documents", "new-document", async () => {
    need(modelled, "no saved document");
    const from = Date.now();
    await page.getByRole("button", { name: /^(New document|Neues Dokument)$/ }).first().click();
    await until(async () => (await seen(bySuffix("remodeling-model.import-photos"))), 120, "no empty document");
    expect(!(await canExport("ply")), "the old model is still there");
    return `${((Date.now() - from) / 1000).toFixed(1)} s`;
  }, { seconds: 200 });
  await step("documents", "backup-import", async () => {
    need(cleared && backup, "no backup or no empty document");
    await closePanels();
    await byId("ui.menuBar.file").click();
    const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 30000 }), page.locator('[id$=".importArtifactDocument"]').click()]);
    await chooser.setFiles(backup);
    await until(async () => canExport("ply").catch(() => false), 120, "model not back after importing the backup", 1500);
    await closePanels();
    await modelInView();
  }, { seconds: 240 });
  await step("documents", "examples", async () => {
    await open();
    await card(CARD_PHOTOS).waitFor({ timeout: 90000 });
    await byId("playground.navbar.fixture").click();
    const options = await page.getByRole("listbox").getByRole("option").allInnerTexts();
    expect(options.length > 1, `no examples to choose: ${options}`);
    const other = options.find(name => /Synthetic|Orbit|Demo Session/.test(name)) ?? options.at(-1);
    await page.getByRole("listbox").getByRole("option", { name: other }).click();
    await sleep(8000);
    const body = await text();
    expect(!/could not be opened|Plugin Recovery|This plugin stopped/.test(body), `example ${other} failed`);
    return `options ${options.join(", ")}; opened ${other}`;
  });
}

async function layoutFlows() {
  const PANELS = ["framework.panel.artifact", "remodeling.run", "remodeling.media", "remodeling.results", "remodeling.export", "remodeling.mesh", "remodeling.align", "remodeling.parameters", "remodeling.calibration", "remodeling.tracks", "framework.panel.toolRun"];
  const overlaps = () => page.evaluate(() => {
    const items = [...document.querySelectorAll('button[id^="remodeling."],button[id^="playground.navbar"],button[id^="ui.menuBar"],button[id^="ui.mobilePanel"],button[id^="framework.panel"],button[id^="framework.category"],button[id^="mode-dock-tab"]')]
      .map(e => ({ id: e.id, e, r: e.getBoundingClientRect(), menu: e.closest('[data-slot="panel-tab-frame"]')?.querySelector('select[data-slot$="-tab-menu"]')?.getBoundingClientRect() }))
      .filter(i => i.r.width && i.r.right > 0 && i.r.left < innerWidth && i.r.top < innerHeight && !(i.menu?.width && i.r.right > i.menu.left && Math.abs(i.r.top - i.menu.top) < i.r.height));
    const covered = items.filter(i => { const x = Math.max(0, i.r.left) + Math.min(i.r.width, innerWidth - i.r.left) / 2; const hit = document.elementFromPoint(x, i.r.top + i.r.height / 2); return hit && !i.e.contains(hit) && !hit.contains(i.e) && hit.closest("button") && hit.closest("button") !== i.e; });
    return covered.map(i => i.id);
  });
  const reachable = async id => {
    const tab = page.locator(`[id="${id}"]`).first();
    if (!(await tab.count())) return false;
    await tab.scrollIntoViewIfNeeded({ timeout: 2000 }).catch(() => {});
    return tab.click({ trial: true, timeout: 2500 }).then(() => true, () => false);
  };
  const offered = () => page.evaluate(() => [...document.querySelectorAll('select[data-slot$="-tab-menu"]')].filter(e => e.getBoundingClientRect().width).flatMap(e => [...e.options].map(o => o.value)));
  for (const [id, settings] of [["1440x900", {}], ["1024x768", { width: 1024, height: 768 }], ["390x844", { width: 390, height: 844 }], ["768x1024", { width: 768, height: 1024 }], ["768x1024-dark", { width: 768, height: 1024, scheme: "dark" }], ["390x844-dark", { width: 390, height: 844, scheme: "dark" }], ["1024x768-dark", { width: 1024, height: 768, scheme: "dark" }], ["1440x900-dark", { scheme: "dark" }], ["1024x768-de-dark", { width: 1024, height: 768, scheme: "dark", locale: "de-DE" }]]) {
    await step("layout", `layout-${id}`, async () => {
      const phone = settings.width < 500;
      await sample(settings);
      await sleep(2000);
      if (settings.scheme === "dark") expect((await view()).bg.reduce((sum, channel) => sum + channel, 0) < 200, "dark theme not applied");
      const problems = [];
      const check = async when => { const found = await overlaps(); if (found.length) problems.push(`${when}: covered ${found.slice(0, 4)}`); };
      const reveal = async () => { if (phone && !(await seen(byId("framework.mobile.app")))) await byId("ui.mobilePanel.toggle").click(); };
      if (!phone) {
        await check("closed");
        const bar = await page.evaluate(() => ({ tabs: [...document.querySelectorAll('[data-slot="panel-tab-button"]')].filter(e => { const r = e.getBoundingClientRect(); return r.width && r.right <= innerWidth && r.top < 60 && e.contains(document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2)); }).map(e => e.getAttribute("aria-label")), menu: [...document.querySelectorAll('select[data-slot$="-tab-menu"]')].some(e => { const r = e.getBoundingClientRect(); return r.width > 20 && r.right <= innerWidth + 1 && r.top < 60; }) }));
        await page.screenshot({ path: join(out, "shots", `layout-${id}-closed.png`) });
        if (!bar.menu && bar.tabs.length < PANELS.length) problems.push(`closed top bar shows only ${bar.tabs.join(", ")} and no visible More list`);
      }
      await reveal();
      if (phone) await sleep(3000);
      const lost = [], hidden = [], menu = await offered();
      for (const tab of PANELS) if (!(await reachable(tab))) (menu.includes(tab) ? hidden : lost).push(tab.split(".").pop());
      if (lost.length) problems.push(`tabs unreachable: ${lost}`);
      for (const tab of ["remodeling.export", "remodeling.parameters"]) {
        await reveal();
        await byId(tab).scrollIntoViewIfNeeded({ timeout: 2000 }).catch(() => {});
        if (!(await panel(tab.split(".")[1]).then(() => true, () => { problems.push(`${tab} cannot be opened`); return false; }))) continue;
        await sleep(1200);
        const content = page.locator(`[id^="panel:${tab}/"][role=treeitem]`).first();
        const box = (await content.count()) ? await content.boundingBox() : null;
        const size = page.viewportSize();
        if (!box || box.x < -1 || box.x + box.width > size.width + 1) problems.push(`${tab} content off screen or missing`);
        if (!phone) await check(`${tab} open`);
        await page.screenshot({ path: join(out, "shots", `layout-${id}-${tab.split(".").pop()}.png`) });
      }
      const scroll = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
      if (scroll > 1) problems.push(`page scrolls sideways by ${scroll} px`);
      expect(!problems.length, problems.join("; "));
      return hidden.length ? `only via the More menu: ${hidden}` : "";
    }, { seconds: 200 });
  }
}

const photoRecon = () => reconstructionFlows("photo");
const videoRecon = () => reconstructionFlows("video");
const balancedRecon = () => reconstructionFlows("photo", "balanced");
for (const flows of [loadFlows, sampleFlows, choiceFlows, importFlows, mediaFlows, controlFlows, meshFlows, documentFlows, layoutFlows, photoRecon, balancedRecon, videoRecon, cropFlows, hopelessFlows, bigFlows, sixtyFlows, longFlows]) {
  helper = undefined;
  await flows().catch(error => note(`group ${flows.name} stopped: ${error.message}`));
  await browser?.close().catch(() => {});
  browser = context = page = helper = undefined;
}
await step("console", "console-errors", async () => {
  const known = /window-kind-required/, injected = /QuotaExceeded|folder write failed|folder backbone|Cannot exchange notes\.txt/;
  const own = errors.filter(line => !injected.test(line) && !/^reopen |could not be opened"|^stale /.test(line));
  const kinds = [...new Set(own.map(line => line.replace(/^console /, "").replace(/\d+/g, "N").slice(0, 160)))];
  const wrong = own.filter(line => known.test(line)).length;
  expect(!wrong, `${wrong} window-kind-required errors; all kinds: ${kinds.join(" // ")}`);
  return `${own.length} errors, ${kinds.length} kinds: ${kinds.slice(0, 6).join(" // ") || "none"}`;
});
report();
const count = status => results.filter(result => result.status === status).length;
console.log(`pass ${count("pass")}, fail ${count("fail")}, blocked ${count("blocked")}; ${join(out, "results.md")}`);
process.exitCode = count("fail") + count("blocked") ? 1 : 0;
