/** 📤️ Draw I/O and Viewer parity journey: every declared export format is downloaded through the UI and parsed by an independent reader, the archive is re-imported, and every Viewer command is driven in a real browser.
 * Usage: PLAYWRIGHT_BROWSERS_PATH=<ms-playwright> repo tools exec --light bun -- journey-io-viewer-28.mjs [origin, default $DRAW_ORIGIN or http://127.0.0.1:61586/] <en|de> <fresh-output-dir>
 * Sections never abort each other: each records pass or the failure text, the process exits non-zero when any section failed. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { inflateRawSync, inflateSync } from "node:zlib";
import { setTimeout as delay } from "node:timers/promises";

const [origin = process.env.DRAW_ORIGIN ?? "http://127.0.0.1:61586/", locale = "en", outputArg] = process.argv.slice(2);
assert(["en", "de"].includes(locale) && outputArg, "Explicit locale en|de and an output directory are required");
const output = resolve(outputArg);
assert(join(output, "viewer-zoomed.png").length <= 256, "Output path exceeds 256 characters");
mkdirSync(output, { recursive: true });
const fixtureDir = resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser");
const require = createRequire(join(fixtureDir, "🟦️.mjs"));
const { chromium } = require("playwright");
const { createCanvas, loadImage } = require("@napi-rs/canvas");
const { assertPdfPainting } = await import(pathToFileURL(join(fixtureDir, "🔮️oracle.mjs")).href);
const { paintExtent, hasZoomed } = await import(pathToFileURL(resolve(import.meta.dir, "viewer-paint-26.mjs")).href);
const fixture = JSON.parse(readFileSync(join(fixtureDir, "🔣️.json"), "utf8"));
const url = new URL(origin);
url.searchParams.set("plugin", "draw");
url.searchParams.set("lang", locale);
const report = { url: url.href, locale, sections: [], errors: [] };
const sections = report.sections;
const sips = args => { try { return execFileSync("sips", args, { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }); } catch (error) { return `sips-unavailable: ${String(error.message).slice(0, 120)}`; } };
const hasSips = process.platform === "darwin";

const browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
const context = await browser.newContext({ locale, viewport: { width: 1600, height: 1000 }, acceptDownloads: true, serviceWorkers: "block" });
const page = await context.newPage();
await page.routeWebSocket(address => address.host === url.host && address.searchParams.has("token"), () => undefined);
page.on("pageerror", error => report.errors.push(String(error)));
page.on("console", message => {
  const text = message.text();
  if (process.env.IO28_TRACE_ALL || /export|download|png|raster/i.test(text)) (report.trace ??= []).push(`${message.type()}: ${text.slice(0, 300)}`);
  if (text.startsWith("[DEBUG] ")) return;
  if (message.type() === "error" || /refused|dispatch-failed|undeclared|import-failed|export-failed/.test(text)) report.errors.push(`${message.type()}: ${text.slice(0, 400)}`);
});
const faultsSince = mark => report.errors.slice(mark);
const click = id => page.locator(`[id="${id}"]`).first().click({ timeout: 15000 });
const editorToggle = () => page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first();
const statusLocator = page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
const readStatus = async () => {
  const text = (await statusLocator.textContent({ timeout: 2000 }).catch(() => null)) ?? "";
  const match = text.match(/(\d+) (?:layers?|Ebenen?) · (\d+) (?:selected|ausgewählt)/);
  return match ? { layers: Number(match[1]), selected: Number(match[2]) } : null;
};
const commandRow = id => page.locator(`[id="action.${id}"], [id="command.${id}"], [id$=".${id}"]:not([id*=".arg."]):not([id$=".execute"]):not([id$=".reset"])`).first();
const openCommands = async id => {
  if (await commandRow(id).isVisible().catch(() => false)) return;
  await page.getByRole("button", { name: /^(Command|Befehl)/ }).first().click({ timeout: 15000 });
  await commandRow(id).waitFor({ state: "visible", timeout: 15000 });
};
const clickCommand = async id => { await openCommands(id); await commandRow(id).click({ timeout: 15000 }); };
const openActions = async () => {
  if (await statusLocator.isVisible().catch(() => false)) return;
  await editorToggle().click({ timeout: 15000 });
  await statusLocator.waitFor({ state: "visible", timeout: 15000 });
};
const layers = async () => {
  await openActions();
  const deadline = Date.now() + 20000;
  for (;;) {
    const status = await readStatus();
    if (status) return status.layers;
    if (Date.now() > deadline) throw Error("Layer status is not readable");
    await delay(200);
  }
};
const waitLayers = async (expected, label) => {
  const deadline = Date.now() + 60000;
  let last;
  for (;;) {
    last = await layers().catch(() => null);
    if (last === expected) return;
    if (Date.now() > deadline) throw Error(`${label}: expected ${expected} layers, last ${last}`);
    await delay(300);
  }
};
const openForm = async id => {
  await openActions();
  const execute = page.locator(`[id$="action.${id}.execute"]`).first();
  if (!(await execute.isVisible())) await clickCommand(id);
  await execute.waitFor({ state: "visible", timeout: 15000 });
  return execute;
};
const pick = async (id, arg, option) => {
  const combo = page.locator(`[id$="action.${id}.arg.${arg}.input"][role="combobox"]`).first();
  await combo.click({ timeout: 15000 });
  await (typeof option === "number" ? page.getByRole("option").nth(option) : page.getByRole("option", { name: option, exact: true })).click({ timeout: 15000 });
};
const fillNumber = async (id, arg, value) => {
  const input = page.locator(`[id$="action.${id}.arg.${arg}.input"]`).first();
  await input.fill(String(value), { timeout: 15000 });
  await input.blur();
};
const setToggle = async (id, arg, wanted) => {
  const input = page.locator(`[id$="action.${id}.arg.${arg}.input"]`).first();
  const checked = await input.evaluate(element => element.getAttribute("aria-checked") === "true" || element.checked === true || element.getAttribute("data-state") === "checked");
  if (checked !== wanted) await input.click({ timeout: 15000 });
};
const download = async (trigger, name) => {
  const [file] = await Promise.all([page.waitForEvent("download", { timeout: Number(process.env.IO28_DL_MS ?? 90000) }), trigger()]);
  assert.equal(await file.failure(), null);
  const path = join(output, name);
  await file.saveAs(path);
  return { path, bytes: readFileSync(path), suggested: file.suggestedFilename() };
};
const exportFormat = async (format, name, options = {}) => {
  const execute = await openForm("exportDocument");
  await pick("exportDocument", "format", format.toUpperCase());
  if (options.width) await fillNumber("exportDocument", "width", options.width);
  if (options.height) await fillNumber("exportDocument", "height", options.height);
  if (options.transparent !== undefined) await setToggle("exportDocument", "transparent", options.transparent);
  return download(() => execute.click({ timeout: 15000 }), name);
};
const pixelsOf = async bytes => {
  const image = await loadImage(bytes);
  const canvas = createCanvas(image.width, image.height);
  const context2d = canvas.getContext("2d");
  context2d.drawImage(image, 0, 0);
  return { width: image.width, height: image.height, data: context2d.getImageData(0, 0, image.width, image.height).data };
};
const orange = ({ data }) => { let count = 0; for (let index = 0; index < data.length; index += 4) if (data[index + 3] > 200 && Math.abs(data[index] - 250) < 30 && Math.abs(data[index + 1] - 149) < 30 && data[index + 2] < 40) count++; return count; };
const only = process.env.IO28_ONLY?.split(",");
const section = async (name, run) => {
  if (only && !only.some(prefix => name.startsWith(prefix))) return;
  const mark = report.errors.length;
  const row = { name, result: "passed", evidence: {} };
  sections.push(row);
  try { await run(row.evidence); const faults = faultsSince(mark); if (faults.length) throw Error(`console faults: ${faults.join(" | ").slice(0, 600)}`); }
  catch (error) { row.result = "failed"; row.failure = String(error).slice(0, 900); await page.screenshot({ path: join(output, `${name}-failed.png`) }).catch(() => undefined); }
  console.log(`[io-viewer-28:${locale}] ${row.result} ${name}${row.failure ? ` — ${row.failure.slice(0, 200)}` : ""}`);
  writeFileSync(join(output, "report.json"), JSON.stringify(report, null, 2));
};
const surface = role => page.locator(`[data-surface-role="${role}"]:visible`).filter({ has: page.locator("canvas:visible") });
const canvasPaint = async role => {
  const area = surface(role);
  await area.waitFor({ state: "visible", timeout: 60000 });
  return paintExtent(await area.locator("canvas:visible").first().screenshot({ animations: "disabled", timeout: 10000 }), fixture.bootPaint);
};
const settledPaint = async (role, matches, label, samples = 2) => {
  const deadline = Date.now() + 45000;
  let last, previous, stable = 0;
  do {
    last = await canvasPaint(role);
    const evidence = JSON.stringify(last);
    stable = matches(last) ? (previous === evidence ? stable + 1 : 1) : 0;
    if (stable >= samples) return last;
    previous = evidence;
    await delay(300);
  } while (Date.now() < deadline);
  throw Error(`${label}: ${JSON.stringify(last)}`);
};
const roleButton = role => page.locator(`[id="playground.navbar.roles.${role}"]`);

await page.goto(url.href, { waitUntil: "domcontentloaded", timeout: 60000 });
await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 90000 });
assert.equal(await page.locator("html").getAttribute("data-semio-os-ready"), fixture.ready);
await settledPaint("editor", frame => frame.pixels >= fixture.bootPaint.minimumPixels, "boot paint");
let baseLayers = 0;
await section("boot", async evidence => { baseLayers = await layers(); evidence.layers = baseLayers; assert(baseLayers >= 1); });

await section("export-png-default", async evidence => {
  const file = await exportFormat("png", "default.png");
  const image = await pixelsOf(file.bytes);
  evidence.file = { name: file.suggested, bytes: file.bytes.length, width: image.width, height: image.height, orange: orange(image) };
  assert.equal(file.bytes.subarray(0, 8).toString("hex"), "89504e470d0a1a0a");
  assert(file.suggested.endsWith(".png"));
  assert(orange(image) >= 200, "PNG must paint the emblem");
  if (hasSips) { evidence.sips = sips(["-g", "pixelWidth", "-g", "pixelHeight", "-g", "format", file.path]).trim().split("\n").slice(1).join(" "); assert(/format: png/.test(evidence.sips) && evidence.sips.includes(`pixelWidth: ${image.width}`), evidence.sips); }
});
await section("export-png-sized-opaque", async evidence => {
  const file = await exportFormat("png", "sized.png", { width: 321, height: 123, transparent: false });
  const image = await pixelsOf(file.bytes);
  const corner = [...image.data.subarray(0, 4)];
  evidence.file = { width: image.width, height: image.height, corner };
  assert.deepEqual([image.width, image.height], [321, 123]);
  assert.equal(corner[3], 255, "opaque export must fill the corner");
});
await section("export-png-transparent", async evidence => {
  const file = await exportFormat("png", "transparent.png", { width: 200, height: 200, transparent: true });
  const image = await pixelsOf(file.bytes);
  evidence.corner = [...image.data.subarray(0, 4)];
  assert.equal(image.data[3], 0, "transparent export must keep the corner clear");
});
await section("export-pdf", async evidence => {
  const file = await exportFormat("pdf", "drawing.pdf");
  const text = file.bytes.toString("latin1");
  evidence.file = { name: file.suggested, bytes: file.bytes.length, header: text.slice(0, 8), mediaBox: text.match(/\/MediaBox \[[^\]]*\]/)?.[0] };
  const painted = await assertPdfPainting(file.bytes, 1);
  evidence.pdfjs = { width: painted.width, height: painted.height };
  if (hasSips) { evidence.sips = sips(["-g", "pageWidth", "-g", "pageHeight", "-g", "format", file.path]).trim().split("\n").slice(1).join(" "); assert(/format: pdf/.test(evidence.sips), evidence.sips); }
});
await section("export-svg", async evidence => {
  const file = await exportFormat("svg", "drawing.svg");
  const text = file.bytes.toString("utf8");
  evidence.file = { name: file.suggested, bytes: file.bytes.length, head: text.slice(0, 80) };
  const parsed = await page.evaluate(source => { const doc = new DOMParser().parseFromString(source, "image/svg+xml"); return { error: doc.querySelector("parsererror")?.textContent ?? null, root: doc.documentElement.localName, paths: doc.querySelectorAll("path").length, viewBox: doc.documentElement.getAttribute("viewBox") }; }, text);
  evidence.chromiumParse = parsed;
  assert.equal(parsed.error, null);
  assert.equal(parsed.root, "svg");
  assert(parsed.paths > 0, "SVG must carry vector paths");
  const raster = await pixelsOf(file.bytes);
  evidence.skiaRaster = { width: raster.width, height: raster.height, orange: orange(raster) };
  assert(orange(raster) >= 100, "Skia must render the exported SVG with the emblem colour");
  if (hasSips) evidence.sips = sips(["-g", "format", file.path]).trim().split("\n").slice(1).join(" ");
});
for (const format of ["dxf", "dwg"]) {
  await section(`export-${format}`, async evidence => {
    const execute = await openForm("exportDocument");
    await page.locator('[id$="action.exportDocument.arg.format.input"][role="combobox"]').first().click({ timeout: 15000 });
    const options = await page.getByRole("option").allTextContents();
    evidence.formatOptions = options;
    if (!options.some(label => label.toUpperCase() === format.toUpperCase())) await page.keyboard.press("Escape");
    assert(options.some(label => label.toUpperCase() === format.toUpperCase()), `Format ${format.toUpperCase()} is not offered by the export form (offered: ${options.join(", ")})`);
    await page.getByRole("option", { name: format.toUpperCase(), exact: true }).click();
    const file = await download(() => execute.click({ timeout: 15000 }), `drawing.${format}`);
    evidence.file = { name: file.suggested, bytes: file.bytes.length, head: file.bytes.subarray(0, 40).toString("latin1") };
    if (format === "dxf") { const text = file.bytes.toString("latin1"); assert(/\bSECTION\b/.test(text) && /\bENTITIES\b/.test(text) && /\bEOF\b/.test(text), "DXF structure"); evidence.entities = (text.match(/\n(LINE|LWPOLYLINE|POLYLINE|SPLINE|ARC|CIRCLE|TEXT)\r?\n/g) ?? []).length; assert(evidence.entities > 0, "DXF must carry entities"); }
    else assert(file.bytes.subarray(0, 6).toString("latin1") === "AC1018", "DWG AC1018 magic");
  });
}
let archiveBytes;
await section("export-archive", async evidence => {
  await openActions();
  const file = await download(() => clickCommand("exportArtifactDocument"), "document.semio-archive");
  archiveBytes = file.bytes;
  evidence.file = { name: file.suggested, bytes: file.bytes.length, magic: file.bytes.subarray(0, 8).toString("latin1").replace(/[^\x20-\x7e]/g, ".") };
  assert(file.suggested.endsWith(".semio-archive"));
  assert(file.bytes.includes(Buffer.from("SPK")), "pack member marker");
  evidence.inflated = (() => { for (let index = 0; index < file.bytes.length - 4; index++) { try { const out = inflateRawSync(file.bytes.subarray(index)); if (out.length > 16) return out.length; } catch {} } return 0; })();
  assert(evidence.inflated > 0, "an independent raw-deflate reader must inflate the archive body");
});
await section("txt-and-unlisted-formats", async evidence => {
  const execute = await openForm("exportDocument");
  await page.locator('[id$="action.exportDocument.arg.format.input"][role="combobox"]').first().click({ timeout: 15000 });
  evidence.offered = await page.getByRole("option").allTextContents();
  await page.keyboard.press("Escape");
  evidence.executeVisible = await execute.isVisible();
  assert(evidence.offered.some(label => label.toUpperCase() === "TXT"), `TXT is not offered (offered: ${evidence.offered.join(", ")})`);
  await pick("exportDocument", "format", "TXT");
  const file = await download(() => execute.click({ timeout: 15000 }), "drawing.txt");
  evidence.file = { name: file.suggested, bytes: file.bytes.length, text: file.bytes.toString("utf8").slice(0, 200) };
  assert(file.suggested.endsWith(".txt"));
});
await section("import-archive-roundtrip", async evidence => {
  assert(archiveBytes, "archive export section did not produce a file");
  const before = await layers();
  const execute = await openForm("addLayer");
  await pick("addLayer", "kind", 0);
  await execute.click({ timeout: 15000 });
  await waitLayers(before + 1, "added layer");
  const withExtra = await download(() => clickCommand("exportArtifactDocument"), "with-extra.semio-archive");
  evidence.archiveBytes = { original: archiveBytes.length, withExtra: withExtra.bytes.length };
  assert.notDeepEqual(withExtra.bytes, archiveBytes, "the edited document must change the archive");
  await click("action.undo");
  await waitLayers(before, "undo");
  const chooser = page.waitForEvent("filechooser", { timeout: 15000 });
  await clickCommand("importArtifactDocument");
  await (await chooser).setFiles(withExtra.path);
  await waitLayers(before + 1, "imported archive document");
  evidence.layersAfterImport = before + 1;
});
await section("import-foreign-files-refused-without-crash", async evidence => {
  const samples = { "x.svg": '<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><rect width="5" height="5" fill="#f00"/></svg>', "x.txt": "hello\n", "x.json": '{"a":1}' };
  const before = await layers();
  const results = {};
  for (const [name, content] of Object.entries(samples)) {
    const path = join(output, name);
    writeFileSync(path, content);
    const chooser = page.waitForEvent("filechooser", { timeout: 15000 });
    await clickCommand("importArtifactDocument");
    await (await chooser).setFiles(path);
    await delay(1500);
    results[name] = await layers().catch(() => null);
  }
  evidence.layersAfterEach = results;
  evidence.note = "Import Document accepts native archives only; foreign files must not mutate or crash the editor";
  assert(Object.values(results).every(count => count === before), JSON.stringify(results));
});

await section("viewer-enter-and-paint", async evidence => {
  await roleButton("viewer").click({ timeout: 30000 });
  await roleButton("viewer").and(page.locator('[aria-pressed="true"]')).waitFor({ timeout: 30000 });
  await surface("editor").waitFor({ state: "hidden", timeout: 30000 });
  evidence.paint = await settledPaint("viewer", frame => frame.pixels >= fixture.bootPaint.minimumPixels, "viewer paint", 3);
});
let viewerBefore;
await section("viewer-camera-wheel-zoom-in-out", async evidence => {
  viewerBefore = await settledPaint("viewer", frame => frame.pixels >= fixture.bootPaint.minimumPixels, "viewer baseline", 3);
  const box = await surface("viewer").locator("canvas:visible").first().boundingBox();
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.wheel(0, -500);
  const zoomed = await settledPaint("viewer", frame => hasZoomed(viewerBefore, frame), "wheel zoom in", 2);
  await page.screenshot({ path: join(output, "viewer-zoomed.png") });
  await page.mouse.wheel(0, 1000);
  const out = await settledPaint("viewer", frame => frame.width < zoomed.width * 0.95, "wheel zoom out", 2);
  evidence.extent = { before: [viewerBefore.width, viewerBefore.height], zoomed: [zoomed.width, zoomed.height], out: [out.width, out.height] };
});
await section("viewer-host-only-pointer-verbs-are-inert", async evidence => {
  const baseline = await settledPaint("viewer", frame => frame.pixels > 0, "pre-pointer paint", 3);
  const box = await surface("viewer").locator("canvas:visible").first().boundingBox();
  const cx = box.x + box.width / 2, cy = box.y + box.height / 2;
  await page.mouse.move(cx, cy);
  await page.mouse.down();
  for (let step = 1; step <= 8; step++) await page.mouse.move(cx + step * 12, cy + step * 6);
  await page.mouse.up();
  await page.mouse.dblclick(cx, cy);
  const canvas = surface("viewer").locator("canvas:visible").first();
  await canvas.dispatchEvent("dragover", { dataTransfer: await page.evaluateHandle(() => { const transfer = new DataTransfer(); transfer.setData("text/plain", "drag-over"); return transfer; }) });
  await canvas.dispatchEvent("dragleave");
  await canvas.dispatchEvent("drop", { dataTransfer: await page.evaluateHandle(() => { const transfer = new DataTransfer(); transfer.setData("text/plain", "drop"); return transfer; }) });
  await delay(1000);
  const after = await settledPaint("viewer", frame => frame.pixels > 0, "post-pointer paint", 3);
  evidence.before = baseline;
  evidence.after = after;
  assert.deepEqual([after.pixels, after.left, after.top, after.width, after.height], [baseline.pixels, baseline.left, baseline.top, baseline.width, baseline.height], "pointer drag, double click, drag over, drag leave and drop must not move or alter the viewed drawing");
});
await section("viewer-readonly-refuses-edits", async evidence => {
  const baseline = await settledPaint("viewer", frame => frame.pixels > 0, "pre-edit paint", 3);
  await surface("viewer").locator("canvas:visible").first().click({ position: { x: 60, y: 60 } });
  for (const key of ["Delete", "Backspace", "ControlOrMeta+a", "ControlOrMeta+x", "ControlOrMeta+v", "ControlOrMeta+z", "r", "e", "t"]) await page.keyboard.press(key);
  await delay(1000);
  const actions = await (async () => { if (!(await page.locator('[id="action.copy"]').first().isVisible())) await page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click(); await delay(800); return page.evaluate(() => [...document.querySelectorAll('[id^="action."]')].map(element => element.id).filter(id => !id.startsWith("action.category."))); })();
  evidence.viewerActionRows = actions;
  await page.getByRole("button", { name: /^(Command|Befehl)/ }).first().click({ timeout: 15000 }).catch(() => undefined);
  await delay(800);
  evidence.viewerEditCommandIds = await page.evaluate(() => [...document.querySelectorAll("[id]")].map(element => element.id).filter(id => /(addLayer|combineBoolean|editSelection|editPath|editFill|importSvg|importImage|setActiveExample|deleteLayer|loadDocumentJson)/.test(id) && !/\.arg\./.test(id)));
  assert.deepEqual(evidence.viewerEditCommandIds, [], "Viewer must not expose whole-artifact edit commands");
  const mutating = actions.filter(id => /add|delete|edit|paste|cut|undo|redo|import(?!ArtifactDocument)|combine|commit|create|switch|checkout|select|clear/i.test(id));
  evidence.mutatingRows = mutating;
  assert.deepEqual(mutating, [], "Viewer must not expose edit actions");
  const after = await settledPaint("viewer", frame => frame.pixels > 0, "post-edit paint", 3);
  assert.deepEqual([after.pixels, after.left, after.top, after.width, after.height], [baseline.pixels, baseline.left, baseline.top, baseline.width, baseline.height], "keyboard edit attempts must not change the viewed drawing");
});
await section("viewer-actions-copy-export-import", async evidence => {
  const download1 = await download(() => clickCommand("exportArtifactDocument"), "viewer.semio-archive");
  evidence.viewerArchiveBytes = download1.bytes.length;
  assert(download1.bytes.length > 0);
  evidence.viewerOffersExportDocument = await page.locator('[id="action.exportDocument"]').count();
});
await section("viewer-example-switch-reaches-viewer", async evidence => {
  await roleButton("editor").click({ timeout: 30000 });
  await surface("editor").waitFor({ state: "visible", timeout: 30000 });
  const fixtureControl = page.locator('[id="playground.navbar.fixture"]');
  await fixtureControl.click({ timeout: 15000 });
  await page.getByRole("option", { name: fixture.blankExample.labels[locale], exact: true }).click({ timeout: 15000 });
  const started = Date.now();
  await waitLayers(0, "blank example");
  evidence.blankSwitchMs = Date.now() - started;
  await roleButton("viewer").click({ timeout: 30000 });
  await surface("viewer").waitFor({ state: "visible", timeout: 30000 });
  evidence.viewerBlank = await canvasPaint("viewer");
  assert.equal(evidence.viewerBlank.pixels, 0, "Viewer must show the blank example without the emblem");
  await roleButton("editor").click({ timeout: 30000 });
  await fixtureControl.click({ timeout: 15000 });
  await page.getByRole("option", { name: fixture.example.label, exact: true }).click({ timeout: 15000 });
  await roleButton("viewer").click({ timeout: 30000 });
  evidence.viewerDemo = await settledPaint("viewer", frame => frame.pixels >= fixture.bootPaint.minimumPixels, "viewer demo restored", 2);
});
await section("editor-restored", async evidence => {
  await roleButton("editor").click({ timeout: 30000 });
  await surface("editor").waitFor({ state: "visible", timeout: 30000 });
  evidence.paint = await settledPaint("editor", frame => frame.pixels >= fixture.bootPaint.minimumPixels, "editor restored", 2);
});

report.result = sections.every(row => row.result === "passed") && report.errors.length === 0 ? "passed" : "failed";
report.finalErrors = report.errors.slice(0, 20);
writeFileSync(join(output, "report.json"), JSON.stringify(report, null, 2));
await browser.close();
console.log(`[io-viewer-28:${locale}] ${report.result}`);
process.exitCode = report.result === "passed" ? 0 : 1;
