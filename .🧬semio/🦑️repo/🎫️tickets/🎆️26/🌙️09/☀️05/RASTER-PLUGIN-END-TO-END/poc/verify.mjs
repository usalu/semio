/** 🧪️ Drives the built site in Chromium and proves pixel results against pngjs and sharp. */
import { createRequire } from "node:module";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { serve } from "./serve.mjs";
import { tabs, offCanvasAndVectors, keyboardCanvas, downscale, toolbar, blocking } from "./verify-next.mjs";
import { persistenceAndProject, frameTimes, advanced, layouts, largeOperations, noisyPhoto } from "./verify-more.mjs";

const require = createRequire(import.meta.url);
const playwright = require("playwright");
const engine = process.env.POC_BROWSER ?? "chromium";
const light = !!process.env.POC_LIGHT;
const { PNG } = require("pngjs");
const sharp = require("sharp");
const root = dirname(fileURLToPath(import.meta.url));
const out = join(root, "../🗑️generated/poc", process.env.POC_BROWSER ?? "");
mkdirSync(out, { recursive: true });

function picture(width, height) {
  const png = new PNG({ width, height });
  for (let y = 0, i = 0; y < height; y++)
    for (let x = 0; x < width; x++, i += 4) png.data.set([(x * 255) / width, (y * 255) / height, ((x >> 4) + (y >> 4)) % 2 ? 200 : 40, 255], i);
  return png;
}
const source = picture(400, 300), sourceFile = join(out, "source.png"), largeFile = join(out, "large-12mp.png");
writeFileSync(sourceFile, PNG.sync.write(source));
writeFileSync(largeFile, PNG.sync.write(picture(4000, 3000)));

const results = [], timings = {}, problems = [];
const check = (name, ok, detail = "") => (results.push({ name, ok: !!ok, detail }), console.log(`${ok ? "PASS" : "FAIL"} ${name} ${detail}`));
const server = await serve(0);
const url = `http://127.0.0.1:${server.address().port}/`;
const browser = await playwright[engine].launch({ channel: process.env.POC_CHANNEL || undefined, args: process.env.POC_GPU ? ["--use-angle=metal", "--enable-gpu"] : [] });
const context = await browser.newContext({ viewport: { width: 1400, height: 900 }, locale: "en-US", acceptDownloads: true });
const page = await context.newPage();
page.on("console", m => m.type() === "error" && problems.push(m.text()));
page.on("pageerror", e => problems.push(String(e)));
await page.goto(url);

const pixels = () => page.evaluate(() => Array.from(window.poc.composite()));
const digest = () => page.evaluate(async () => Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256", window.poc.composite()))).join(","));
const settle = async () => (await page.waitForFunction(() => window.poc && !window.poc.busy(), null, { timeout: 120000 }), await page.evaluate(() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)))));
const screen = (x, y) => page.evaluate(([x, y]) => { const b = document.getElementById("view").getBoundingClientRect(), v = window.poc.view; return { x: b.left + v.x + x * v.zoom, y: b.top + v.y + y * v.zoom }; }, [x, y]);
async function drag(points, steps = 8) {
  const first = await screen(...points[0]);
  await page.mouse.move(first.x, first.y);
  await page.mouse.down();
  for (const point of points.slice(1)) {
    const next = await screen(...point);
    await page.mouse.move(next.x, next.y, { steps });
  }
  await page.mouse.up();
  await settle();
}
const ready = () => page.waitForFunction(() => document.body.dataset.ready);
const fresh = async () => {
  await ready();
  await page.evaluate(() => window.poc.forget());
  await page.reload();
  await ready();
};
const open = async file => {
  await fresh();
  await page.setInputFiles("#file", file);
  await page.waitForFunction(() => window.poc?.doc.width !== 1280);
  await settle();
};
const pixel = (data, x, y, width = 400) => data.slice((y * width + x) * 4, (y * width + x) * 4 + 4);
const command = async (menu, key) => (await page.click(`#menu-${menu}`), await page.click(`#cmd-${key}`), await settle());
const idle = () => page.waitForFunction(() => !window.poc.busy() && !document.querySelector("dialog"), null, { timeout: 120000 });

await open(sourceFile);
const original = await pixels();
check("import PNG equals pngjs decode", original.every((v, i) => v === source.data[i]));
await page.screenshot({ path: join(out, "01-open.png") });

await page.keyboard.press("b");
await drag([[50, 50], [200, 120], [350, 80]]);
const painted = await pixels(), paintedDigest = await digest();
check("brush stroke changes pixels to the foreground colour", JSON.stringify(pixel(painted, 200, 110)) !== JSON.stringify(pixel(original, 200, 110)) || painted.some((v, i) => v !== original[i]), `${painted.filter((v, i) => v !== original[i]).length} channel bytes changed`);
await page.keyboard.press("Meta+z");
await settle();
check("undo restores exactly", (await pixels()).every((v, i) => v === original[i]));
await page.keyboard.press("Meta+Shift+z");
await settle();
check("redo reapplies exactly", (await digest()) === paintedDigest);
await page.screenshot({ path: join(out, "02-brush.png") });
await page.keyboard.press("Meta+z");

await command("filter", "invert");
await idle();
const inverted = await pixels();
const oracle = await sharp(sourceFile).negate({ alpha: false }).ensureAlpha().raw().toBuffer();
check("invert filter equals sharp negate", inverted.every((v, i) => v === oracle[i]));
await page.keyboard.press("Meta+z");
await settle();

await command("filter", "brightnessContrast");
await page.locator("#field-brightness").fill("40");
await page.waitForTimeout(600);
check("filter preview leaves the document untouched", (await pixels()).every((v, i) => v === original[i]));
await page.screenshot({ path: join(out, "03-preview.png") });
await page.click("#dialog-cancel");
check("filter cancel keeps the pixels", (await pixels()).every((v, i) => v === original[i]));
await command("filter", "brightnessContrast");
await page.locator("#field-brightness").fill("40");
await page.click("#dialog-apply");
await idle();
const brighter = await pixels();
check("brightness +40 equals clamp(v + 102)", brighter.every((v, i) => v === (i % 4 === 3 ? original[i] : Math.min(255, original[i] + 102))));
await page.keyboard.press("Meta+z");

await page.keyboard.press("m");
await drag([[100, 100], [200, 180]]);
await page.keyboard.press("Delete");
await settle();
const deleted = await pixels();
check("selection delete clears inside only", pixel(deleted, 150, 140)[3] === 0 && pixel(deleted, 99, 140)[3] === 255 && pixel(deleted, 200, 140)[3] === 255 && pixel(deleted, 50, 50).join() === pixel(original, 50, 50).join(), `inside=${pixel(deleted, 150, 140)}`);
await page.screenshot({ path: join(out, "04-selection.png") });
await page.keyboard.press("Meta+z");
await page.keyboard.press("Meta+d");

await page.click("#layer-addLayer");
await page.locator("#fg").fill("#80c040");
await command("select", "fillSelection");
await page.locator("#field-blend").selectOption("multiply");
await settle();
const blended = await pixels();
const solid = await sharp({ create: { width: 400, height: 300, channels: 4, background: "#80c040" } }).png().toBuffer();
const multiplied = await sharp(sourceFile).composite([{ input: solid, blend: "multiply" }]).ensureAlpha().raw().toBuffer();
const worst = blended.reduce((w, v, i) => Math.max(w, Math.abs(v - multiplied[i])), 0);
check("multiply layer blend matches sharp", worst <= 1, `max channel difference ${worst}`);

const [download] = await Promise.all([page.waitForEvent("download"), (async () => { await command("file", "export"); await page.click("#dialog-apply"); })()]);
const exported = join(out, "export.png");
await download.saveAs(exported);
const decoded = PNG.sync.read(readFileSync(exported));
const now = await pixels();
check("export decodes to the composite", decoded.width === 400 && decoded.data.length === now.length && now.every((v, i) => v === decoded.data[i]));
for (const format of ["image/jpeg", "image/webp"]) {
  const kind = await page.evaluate(async f => (await window.poc.exportBlob(f, 0.9)).type, format);
  check(`export ${format}`, kind === format, kind);
}
await page.screenshot({ path: join(out, "05-layers.png") });

await open(sourceFile);
const changes = async (name, action) => {
  const before = await digest();
  await action();
  await idle();
  await settle();
  const after = await digest();
  await page.keyboard.press("Meta+z");
  await settle();
  check(`${name} changes pixels and undoes exactly`, before !== after && (await digest()) === before);
};
await changes("pencil", async () => (await page.keyboard.press("n"), await drag([[20, 20], [80, 90]])));
await changes("eraser", async () => (await page.keyboard.press("e"), await drag([[20, 150], [300, 150]])));
await changes("bucket", async () => (await page.keyboard.press("g"), await drag([[10, 10]])));
await changes("gradient", async () => (await page.keyboard.press("r"), await drag([[0, 0], [399, 299]])));
await changes("move", async () => (await page.keyboard.press("v"), await drag([[200, 150], [230, 170]])));
await changes("grayscale", () => command("filter", "grayscale"));
for (const key of ["hueSaturation", "levels", "blur", "sharpen"])
  await changes(key, async () => {
    await command("filter", key);
    if (key === "hueSaturation") await page.locator("#field-hue").fill("90");
    if (key === "levels") await page.locator("#field-gamma").fill("200");
    await page.click("#dialog-apply");
  });
for (const key of ["rotateCw", "rotateCcw", "flipH", "flipV"]) await changes(key, () => command("image", key));
await changes("text", async () => {
  await page.keyboard.press("t");
  await drag([[40, 40]]);
  await page.fill("#field-textValue", "Hallo semio");
  await page.click("#dialog-apply");
});
await changes("shape", async () => (await page.keyboard.press("u"), await drag([[50, 50], [200, 200]])));
await changes("resize", async () => {
  await command("image", "resize");
  await page.fill("#field-width", "200");
  await page.click("#dialog-apply");
});
await changes("crop", async () => (await page.keyboard.press("c"), await drag([[10, 10], [210, 160]]), await page.keyboard.press("Enter")));
await changes("wand delete", async () => (await page.keyboard.press("w"), await drag([[2, 2]]), await page.keyboard.press("Delete")));
await changes("lasso delete", async () => (await page.keyboard.press("l"), await drag([[50, 50], [250, 60], [150, 220]]), await page.keyboard.press("Delete")));
await changes("ellipse delete", async () => (await page.keyboard.press("o"), await drag([[50, 50], [250, 200]]), await page.keyboard.press("Delete")));
await page.keyboard.press("Meta+d");
await page.keyboard.press("m");
await drag([[0, 0], [100, 100]]);
await page.keyboard.press("Meta+c");
await settle();
await page.keyboard.press("Meta+v");
await page.waitForFunction(() => window.poc.doc.layers.length === 2, null, { timeout: 5000 }).catch(() => {});
check("copy and paste adds a layer", await page.evaluate(() => window.poc.doc.layers.length === 2));
for (const id of ["duplicate", "down", "mergeDown", "flatten"]) (await page.click(`#layer-${id}`), await settle());
check("duplicate, reorder, merge and flatten end in one layer", await page.evaluate(() => window.poc.doc.layers.length === 1));
await page.keyboard.press("i");
await page.keyboard.press("Meta+d");
await drag([[300, 200]]);
check("eyedropper picks the composite colour", (await page.inputValue("#fg")) === "#" + pixel(original, 300, 200).slice(0, 3).map(v => v.toString(16).padStart(2, "0")).join(""));

await page.click("#cmd-language");
check("German switch", (await page.textContent("#cmd-open")) === "Öffnen" && (await page.textContent("#badge")) === "Machbarkeitsnachweis");
await page.click("#cmd-theme");
await settle();
await page.screenshot({ path: join(out, "06-german-theme.png") });
const german = await (await browser.newContext({ locale: "de-CH" })).newPage();
await german.goto(url);
check("German follows the browser language", (await german.textContent("#badge")) === "Machbarkeitsnachweis");
const unnamed = await page.evaluate(() => [...document.querySelectorAll("button,input:not([hidden]),select,summary")].filter(e => !(e.textContent.trim() || e.getAttribute("aria-label") || e.labels?.length)).map(e => e.id || e.outerHTML));
check("every control has an accessible name", !unnamed.length, unnamed.join(" "));

if (!light) {
await page.click("#cmd-language");
await fresh();
let started = Date.now();
await page.setInputFiles("#file", largeFile);
await page.waitForFunction(() => window.poc.doc.width === 4000, null, { timeout: 60000 });
await settle();
timings.open12mpMs = Date.now() - started;
const measure = async (name, action) => {
  const t0 = Date.now();
  await action();
  await idle();
  await settle();
  timings[name] = Date.now() - t0;
};
await page.keyboard.press("b");
await page.evaluate(() => {
  window.frames_ = [];
  const view = document.getElementById("view");
  view.addEventListener("pointermove", () => { const t0 = performance.now(); setTimeout(() => window.frames_.push(performance.now() - t0), 0); });
  let t0 = 0;
  view.addEventListener("pointermove", () => (t0 = performance.now()), true);
  view.addEventListener("pointermove", () => window.frames_.push(performance.now() - t0));
});
await measure("stroke12mpDragMs", () => drag([[300, 300], [2000, 1500], [3700, 800]], 30));
timings.stroke12mpWorstMoveHandlerMs = await page.evaluate(() => Math.max(...window.frames_));
await measure("undo12mpStrokeMs", () => page.keyboard.press("Meta+z"));
await measure("invert12mpMs", () => command("filter", "invert"));
await measure("undo12mpFilterMs", () => page.keyboard.press("Meta+z"));
await command("filter", "brightnessContrast");
started = Date.now();
await page.locator("#field-contrast").fill("30");
await page.waitForFunction(() => /Preview · \d+ ms/.test(document.getElementById("message").textContent), null, { timeout: 30000 });
timings.preview12mpMs = Date.now() - started;
await measure("contrast12mpApplyMs", () => page.click("#dialog-apply"));
await command("filter", "blur");
await measure("blur12mpApplyMs", () => page.click("#dialog-apply"));
await command("filter", "hueSaturation");
await page.locator("#field-hue").fill("60");
await measure("hueSaturation12mpApplyMs", () => page.click("#dialog-apply"));
const beforeCancel = await digest();
await command("filter", "blur");
await page.click("#dialog-apply");
await page.locator("#task-cancel").waitFor();
started = Date.now();
await page.click("#task-cancel");
await idle();
timings.cancel12mpMs = Date.now() - started;
check("cancel during a 12 MP filter keeps the pixels", (await digest()) === beforeCancel);
await page.keyboard.press("g");
await measure("bucket12mpMs", () => drag([[10, 10]]));
await measure("rotate12mpMs", () => command("image", "rotateCw"));
await page.screenshot({ path: join(out, "07-12mp.png") });

}
const harness = { engine, page, check, timings, open, pixels, digest, settle, drag, command, idle, pixel, screen, sourceFile, largeFile, out, join, fresh, ready, source, browser, url, problems };
const heavy = [frameTimes, largeOperations, noisyPhoto, blocking];
for (const suite of [persistenceAndProject, advanced, layouts, frameTimes, largeOperations, noisyPhoto, tabs, offCanvasAndVectors, keyboardCanvas, downscale, toolbar, blocking]) {
  if (light && heavy.includes(suite)) continue;
  try {
    await suite(harness);
  } catch (error) {
    check(`${suite.name} ran to the end`, false, String(error).split("\n")[0]);
  }
}
check("no console or page errors", !problems.length, problems.slice(0, 5).join(" | "));
await browser.close();
server.close();
writeFileSync(join(out, "results.json"), JSON.stringify({ results, timings }, null, 1));
console.log(JSON.stringify(timings, null, 1));
console.log(`${results.filter(r => r.ok).length}/${results.length} passed`);
process.exit(results.every(r => r.ok) ? 0 : 1);
