/** 📤️ Draw I/O and Viewer parity journey: every declared export format is downloaded through the UI in its own fresh page, checked by an independent reader where one exists (sips, pdfjs, Skia) or by content, the archive is re-imported, and every Viewer command is driven in a real browser.
 * Usage: PLAYWRIGHT_BROWSERS_PATH=<ms-playwright> repo tools exec --light bun -- journey-io-viewer-28.mjs [origin, default $DRAW_ORIGIN or http://127.0.0.1:50928/] <en|de> <fresh-output-dir>
 * PNG runs first with a section time limit ($IO28_SECTION_MS, default 420000) and no page is reused after an export section. Sections never abort each other: each records pass or the failure text, the process exits non-zero when any section failed. $IO28_ONLY=<section prefixes> narrows the run. */
import assert from "node:assert/strict";
import { instrumentIoModule } from "./io-instrumentation.mjs";
import { instrumentRasterIngress, rasterReaderProbe } from "./raster-ingress-instrumentation.mjs";
import { isExpectedArchiveRefusal, isIoConsoleFault } from "./io-console-fault.mjs";
import { assertMixedPdfImage } from "./mixed-pdf-image-oracle.mjs";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { inflateRawSync } from "node:zlib";
import { setTimeout as delay } from "node:timers/promises";

const ticketDir = dirname(fileURLToPath(import.meta.url));
const [origin = process.env.DRAW_ORIGIN ?? "http://127.0.0.1:50928/", locale = "en", outputArg] = process.argv.slice(2);
assert(["en", "de"].includes(locale) && outputArg, "Explicit locale en|de and an output directory are required");
const output = resolve(outputArg);
assert(join(output, "viewer-imported-raster-failed.png").length <= 256, "Output path exceeds 256 characters");
mkdirSync(output, { recursive: true });
const fixtureDir = resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser");
const require = createRequire(join(fixtureDir, "🟦️.mjs"));
const { repoCacheDirectory } = require(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts"));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoCacheDirectory(process.cwd(), "tools", "ms-playwright");
const { chromium } = require("playwright");
const { createCanvas, loadImage } = require("@napi-rs/canvas");
const { assertPdfPainting } = await import(pathToFileURL(join(fixtureDir, "🔮️oracle.mjs")).href);
const { openCommandForm, commandRowId, commandArgId, commandExecuteId, COMMAND_CATEGORY } = await import(pathToFileURL(resolve(ticketDir, "command-panel-28.mjs")).href);
const { paintExtent, hasZoomed } = await import(pathToFileURL(resolve(ticketDir, "viewer-paint-26.mjs")).href);
const fixture = JSON.parse(readFileSync(join(fixtureDir, "🔣️.json"), "utf8"));
const url = new URL(origin);
url.searchParams.set("plugin", "draw");
url.searchParams.set("lang", locale);
const report = { url: url.href, locale, sections: [], errors: [] };
const sections = report.sections;
report.receipt = await fetch(new URL("🔌️plugin-modules/🖍️draw/🧾️receipt.json".split("/").map(encodeURIComponent).join("/"), url.origin)).then(response => response.json()).then(receipt => ({ wasmSha256: receipt.wasmSha256, semanticDescriptorSha256: receipt.semanticDescriptorSha256 })).catch(error => ({ error: String(error) }));
console.log(`[io-viewer-28:${locale}] served component ${report.receipt.wasmSha256 ?? report.receipt.error}`);
const sips = args => { try { return execFileSync("sips", args, { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }); } catch (error) { return `sips-unavailable: ${String(error.message).slice(0, 120)}`; } };
const hasSips = process.platform === "darwin";

let browser;
let browserClosedAt = null;
const launchBrowser = async () => {
  browserClosedAt = null;
  browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
  browser.on("disconnected", () => { browserClosedAt = new Date().toISOString(); (report.trace ??= []).push(`BROWSER DISCONNECTED at ${browserClosedAt}`); console.log(`[io-viewer-28:${locale}] BROWSER DISCONNECTED at ${browserClosedAt}`); });
};
await launchBrowser();
let context;
const newContext = () => browser.newContext({ locale, viewport: { width: 1600, height: 1000 }, acceptDownloads: true, serviceWorkers: "block" });
let page;
let navigations = 0;
let activeSection = null;
let expectedArchiveRefusal = null;
const guestDiagnostics = process.env.SEMIO_PROBE_GUEST_DIAGNOSTICS === "1";
const rasterIngressDiagnostics = process.env.IO28_RASTER_INGRESS_DIAGNOSTICS === "1";
const generalHostDiagnostics = (process.env.IO28_HOST_DIAGNOSTICS ?? (guestDiagnostics ? "1" : "0")) === "1";
const hostDiagnostics = rasterIngressDiagnostics || generalHostDiagnostics;
report.workerDiagnostics = {};
report.rasterDiagnostics = {};
const rasterDiagnostic = /(?:^|\s)draw-raster calls=\d+ work=\d+ semantic=\d+ silent=\d+ phase=/;
const recordFault = fault => { if (report.errors.length < 1000) report.errors.push(fault); };
const wire = (target, sectionName) => {
  target.on("worker", worker => worker.on("console", message => {
    const text = message.text();
    if (rasterDiagnostic.test(text)) {
      const trace = report.rasterDiagnostics[sectionName ?? "boot"] ??= { total: 0, first: [], last: [] };
      const row = { at: new Date().toISOString(), text: text.slice(0, 4000) };
      trace.total++;
      if (trace.first.length < 20) trace.first.push(row);
      trace.last.push(row); if (trace.last.length > 40) trace.last.shift();
      if (message.type() === "warning" || message.type() === "error") recordFault(`worker ${message.type()}: ${text.slice(0, 400)}`);
      return;
    }
    if (message.type() === "warning" || message.type() === "error" || /dispatch-failed|import-failed|export-failed|panic|typed-operation silent.*(?:exportDocument|importSvg)|archive\/replacement wait/i.test(text)) {
      const trace = report.workerDiagnostics[sectionName ?? "boot"] ??= { total: 0, first: [], last: [], samples: [], lastSample: 0 };
      const now = Date.now(), row = { at: new Date(now).toISOString(), text: text.slice(0, 4000) };
      trace.total++;
      if (trace.first.length < 5) trace.first.push(row);
      trace.last.push(row); if (trace.last.length > 10) trace.last.shift();
      if (now - trace.lastSample >= 2000 && trace.samples.length < 50) { trace.samples.push(row); trace.lastSample = now; }
      if (message.type() === "warning" || message.type() === "error" || /dispatch-failed|import-failed|export-failed|panic/i.test(text)) recordFault(`worker ${message.type()}: ${text.slice(0, 400)}`);
    }
  }));
  target.on("crash", () => (report.trace ??= []).push(`PAGE CRASH at ${new Date().toISOString()}`));
  target.on("close", () => (report.trace ??= []).push(`page closed at ${new Date().toISOString()}`));
  target.on("framenavigated", frame => { if (frame === target.mainFrame()) { navigations++; (report.trace ??= []).push(`${new Date().toISOString().slice(11, 23)} NAVIGATED ${frame.url().slice(0, 100)}`); } });
  target.on("pageerror", error => recordFault(error.stack ?? String(error)));
  target.on("console", message => {
    const text = message.text();
    if (rasterDiagnostic.test(text)) { if (message.type() === "warning" || message.type() === "error") recordFault(`${message.type()}: ${text.slice(0, 400)}`); return; }
    if ((process.env.IO28_TRACE_ALL || /IO-ACTION|exportDocument|importSvg|importImage|dispatch-failed|archive\/replacement wait/i.test(text)) && (report.trace ??= []).length < 1000) report.trace.push(`${new Date().toISOString().slice(11, 23)} ${message.type()}: ${text.slice(0, 300)}`);
    if (target === page && isExpectedArchiveRefusal(message.type(), text, expectedArchiveRefusal)) return;
    if (isIoConsoleFault(message.type(), text)) recordFault(`${message.type()}: ${text.slice(0, 400)}`);
  });
};
const faultsSince = mark => report.errors.slice(mark);
const click = id => page.locator(`[id="${id}"]`).first().click({ timeout: 15000 });
const editorToggle = () => page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first();
const statusRow = () => page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
const readStatus = async () => {
  const text = (await statusRow().textContent({ timeout: 2000 }).catch(() => null)) ?? "";
  const match = text.match(/(\d+) (?:layers?|Ebenen?) · (\d+) (?:selected|ausgewählt)/);
  return match ? { layers: Number(match[1]), selected: Number(match[2]) } : null;
};
const byId = id => page.locator(`[id="${id}"]`).first();
const ensureCommandPanel = async id => {
  const tab = page.locator(`[id="command.category.${COMMAND_CATEGORY[id]}"]`).first();
  const reachable = await tab.click({ trial: true, timeout: 1500 }).then(() => true, () => false);
  if (!reachable) {
    await page.getByRole("button", { name: /^(Command|Befehl)/ }).first().click({ timeout: 15000 });
    await tab.waitFor({ state: "visible", timeout: 15000 });
  }
};
const rowOf = id => page.locator(`[id^="command.app."][id$="#editor.${id}"], [id^="command.app."][id$="#viewer.${id}"]`).first();
const showRow = async id => {
  await ensureCommandPanel(id);
  if (!(await rowOf(id).count())) await byId(`command.category.${COMMAND_CATEGORY[id]}`).click({ timeout: 15000 });
  await rowOf(id).waitFor({ state: "attached", timeout: 15000 });
};
const clickCommand = async id => {
  await showRow(id);
  await rowOf(id).evaluate(element => { element.scrollIntoView({ block: "center" }); element.click(); });
};
const openActions = async () => {
  if (await statusRow().isVisible().catch(() => false)) return;
  await editorToggle().click({ timeout: 15000 });
  await statusRow().waitFor({ state: "visible", timeout: 15000 });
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
const waitLayers = async (expected, label, { refusal, selected } = {}) => {
  const deadline = Date.now() + 60000;
  let last, lastSelected;
  for (;;) {
    const fault = refusal?.();
    if (fault) throw Error(`${label}: ${fault}`);
    last = await layers().catch(() => null);
    if (last === expected) {
      if (selected === undefined) return;
      lastSelected = (await readStatus().catch(() => null))?.selected;
      if (lastSelected === selected) return;
    }
    if (Date.now() > deadline) {
      const expectedSelection = selected === undefined ? "" : `, expected ${selected} selected, last ${lastSelected}`;
      throw Error(`${label}: expected ${expected} layers, last ${last}${expectedSelection}`);
    }
    await delay(300);
  }
};
let form;
const openForm = async id => {
  await openActions();
  form = await openCommandForm(page, id);
  return form.execute;
};
const pick = async (id, arg, option) => {
  await form.arg(arg).click({ timeout: 15000 });
  await (typeof option === "number" ? page.getByRole("option").nth(option) : page.getByRole("option", { name: option, exact: true })).click({ timeout: 15000 });
};
const fillNumber = async (id, arg, value) => {
  const input = form.arg(arg);
  await input.fill(String(value), { timeout: 15000 });
  await input.blur();
};
const setToggle = async (id, arg, wanted) => {
  const input = form.arg(arg);
  const pressed = () => input.evaluate(element => {
    const aria = element.getAttribute("aria-pressed") ?? element.getAttribute("aria-checked");
    return aria === null ? element.checked : aria === "true";
  });
  if (await pressed() !== wanted) await input.click({ timeout: 15000 });
  assert.equal(await pressed(), wanted);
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
const surface = role => page.locator(`[data-surface-role="${role}"]:visible`).filter({ has: page.locator("canvas:visible") });
const captureCanvas = async (role, path) => {
  const canvas = surface(role).locator("canvas:visible").first();
  const bounds = await canvas.boundingBox({ timeout: 10000 });
  if (!bounds) return null;
  const viewport = page.viewportSize();
  assert(viewport);
  const x = Math.max(0, bounds.x), y = Math.max(0, bounds.y);
  const width = Math.min(viewport.width, bounds.x + bounds.width) - x;
  const height = Math.min(viewport.height, bounds.y + bounds.height) - y;
  if (width <= 0 || height <= 0) return null;
  return page.screenshot({ path, clip: { x, y, width, height }, timeout: 15000 });
};
const canvasPaint = async (role, paint = fixture.bootPaint) => {
  await surface(role).waitFor({ state: "visible", timeout: 60000 });
  const image = await captureCanvas(role);
  return image ? paintExtent(image, paint) : null;
};
const settledPaint = async (role, matches, label, samples = 2, paint = fixture.bootPaint) => {
  const deadline = Date.now() + 45000;
  let last, previous, stable = 0;
  do {
    last = await canvasPaint(role, paint);
    const evidence = JSON.stringify(last);
    stable = last && matches(last) ? (previous === evidence ? stable + 1 : 1) : 0;
    if (stable >= samples) return last;
    previous = evidence;
    await delay(300);
  } while (Date.now() < deadline);
  throw Error(`${label}: ${JSON.stringify(last)}`);
};
const roleButton = role => page.locator(`[id="playground.navbar.roles.${role}"]`);
const openPage = async () => {
  if (context) await context.close().catch(() => undefined);
  if (!browser.isConnected()) await launchBrowser();
  context = await newContext();
  if (guestDiagnostics) await context.addInitScript(() => { try { localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"); } catch {} });
  page = await context.newPage();
  if (hostDiagnostics) {
    const sectionName = activeSection;
    await context.exposeBinding("__ioProbeEmit", (_source, kind, row) => {
      const events = (report.pageProbeStream ??= {})[sectionName] ??= [];
      if (events.length < 200) events.push({ kind, ...row });
    });
    await context.addInitScript(() => {
      const store = globalThis.__ioProbeEvents = {};
      globalThis.__ioProbe = (kind, value) => {
        const bucket = store[kind] ??= { count: 0, first: [], last: [], samples: [], lastSample: 0 };
        let data;
        try {
          const json = JSON.stringify(value, (_key, item) => {
            if (typeof item === "bigint") return item.toString();
            if (typeof item === "string" && item.length > 2048) return { truncatedString: item.slice(0, 2048), length: item.length };
            if (ArrayBuffer.isView(item)) return { type: item.constructor.name, length: item.byteLength };
            if (Array.isArray(item) && item.length > 32) return { first: item.slice(0, 32), length: item.length };
            return item;
          });
          data = json.length <= 8192 ? JSON.parse(json) : { truncatedJson: json.slice(0, 8192), length: json.length };
        } catch (error) { data = { serializationError: String(error) }; }
        const now = Date.now(), row = { at: new Date(now).toISOString(), data };
        bucket.count++;
        if (bucket.first.length < 5) bucket.first.push(row);
        bucket.last.push(row); if (bucket.last.length > 10) bucket.last.shift();
        if (now - bucket.lastSample >= 2000 && bucket.samples.length < 50) {
          bucket.samples.push(row); bucket.lastSample = now;
          void globalThis.__ioProbeEmit?.(kind, row).catch(() => undefined);
        }
      };
    });
    if (rasterIngressDiagnostics) await context.addInitScript(rasterReaderProbe);
    if (process.env.IO28_RECEIPTS === "1") await context.addInitScript(() => {
      const WorkerBase = globalThis.Worker;
      globalThis.Worker = class extends WorkerBase {
        constructor(...args) {
          super(...args);
          const stats = { count: 0, totals: { copiedItems: 0, copiedBytes: 0, retainedCapacityBytes: 0, releasedBytes: 0, workUnitsSpent: 0 }, grant: null };
          let lastEmit = 0;
          this.addEventListener("message", event => {
            const message = event.data;
            if (message?.kind !== "original-turn-receipt" || !String(message.actorId).startsWith("draw#")) return;
            const receipt = message.receipt, spent = receipt?.spent ?? {};
            stats.count++;
            for (const key of ["copiedItems", "copiedBytes", "retainedCapacityBytes", "releasedBytes"]) stats.totals[key] += Number(spent[key] ?? 0);
            stats.totals.workUnitsSpent += Number(receipt?.workUnitsSpent ?? 0);
            stats.grant = receipt?.input?.grant ?? null;
            if (Date.now() - lastEmit >= 2000) { lastEmit = Date.now(); globalThis.__ioProbe?.("turn-receipt-aggregate", stats); }
          });
        }
      };
    });
    await page.route("**/*", async route => {
      const path = decodeURIComponent(new URL(route.request().url()).pathname);
      const rasterModule = rasterIngressDiagnostics && ["document-load-effects/🟦️.ts", "media-import/🟦️.ts", "request-service-operation/🟦️.ts", "operation-subscriptions/🟦️.ts"].some(suffix => path.endsWith(suffix));
      if (!rasterModule && (!generalHostDiagnostics || !path.endsWith("🟦️.ts") || !/request-service-operation|operation-subscriptions|export-effects|program-dispatch/.test(path))) return route.continue();
      const response = await route.fetch();
      const raw = await response.text();
      let instrumented;
      try {
        instrumented = rasterModule ? instrumentRasterIngress(path, raw) : instrumentIoModule(path, raw);
      } catch (error) {
        report.errors.push(`instrumentation: ${String(error).slice(0, 400)}`);
        await route.fulfill({ response, body: raw });
        return;
      }
      const { source, markers } = instrumented;
      if (markers.length === 0) return route.fulfill({ response, body: raw });
      const body = `globalThis.__ioProbe?.("instrumentation", ${JSON.stringify({ path, markers })});\n${source}`;
      await route.fulfill({ response, body });
    });
  }
  await page.routeWebSocket(address => address.host === url.host && address.searchParams.has("token"), () => undefined);
  wire(page, activeSection);
  await page.goto(url.href, { waitUntil: "domcontentloaded", timeout: 120000 });
  await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 300000 });
  assert.equal(await page.locator("html").getAttribute("data-semio-os-ready"), fixture.ready);
  await settledPaint("editor", frame => frame.pixels >= fixture.bootPaint.minimumPixels, "boot paint");
};
const attachDiagnosticFolder = async name => {
  const folder = join(output, `doc-${name}`);
  assert(join(folder, ".semio", "events.semio").length <= 256, "Attached diagnostic path exceeds 256 characters");
  mkdirSync(folder);
  const syncPanel = page.locator("[data-slot=\"panel\"][id=\"framework.panelTab.s-sync-status\"]").first();
  if (!await syncPanel.isVisible()) await click("s-sync-status");
  const utility = page.locator("[id=\"framework.sync.folder\"]").first();
  if (!await utility.isVisible()) await click("ui.utilities.group.sync");
  await utility.click({ timeout: 15000 });
  const input = page.locator("[id=\"framework.sync.folder.path\"]"); await input.waitFor({ state: "visible", timeout: 15000 });
  await input.fill(folder);
  await page.getByRole("button", { name: /^(attach|verbinden)$/i }).click({ timeout: 15000 });
  await input.waitFor({ state: "hidden", timeout: 15000 });
  if (!await syncPanel.isVisible()) await click("s-sync-status");
  if (!await utility.isVisible()) await click("ui.utilities.group.sync");
  await utility.click({ timeout: 15000 });
  await page.getByRole("button", { name: /^(detach|trennen)$/i }).waitFor({ state: "visible", timeout: 15000 });
  await page.keyboard.press("Escape");
  if (await syncPanel.waitFor({ state: "hidden", timeout: 2000 }).then(() => false, () => true)) await click("s-sync-status");
  await syncPanel.waitFor({ state: "hidden", timeout: 15000 });
  const eventPath = join(folder, ".semio", "events.semio"), deadline = Date.now() + 30000;
  while (Date.now() < deadline && !(statSync(eventPath, { throwIfNoEntry: false })?.size > 0)) await delay(100);
  assert(statSync(eventPath, { throwIfNoEntry: false })?.size > 0, "Attached folder must have an initial event log");
  return { folder, eventBytes: statSync(eventPath).size, detachVisible: true };
};
const only = process.env.IO28_ONLY?.split(",");
const sectionLimitMs = Number(process.env.IO28_SECTION_MS ?? 420000);
const withLimit = async (promise, name) => { let timer; try { return await Promise.race([promise, new Promise((_, reject) => { timer = setTimeout(() => reject(Error(`section ${name} exceeded ${sectionLimitMs} ms`)), sectionLimitMs); })]); } finally { clearTimeout(timer); } };
const section = async (name, run, { fresh = false } = {}) => {
  if (only && !only.some(prefix => name.startsWith(prefix))) return;
  activeSection = name;
  const mark = report.errors.length;
  const row = { name, result: "passed", evidence: {} };
  sections.push(row);
  const started = Date.now();
  try {
    if (!fresh && !browser.isConnected()) throw Error(`harness failure: browser closed at ${browserClosedAt}`);
    if (fresh) { try { await openPage(); } catch (error) { if (!/Timeout/.test(String(error))) throw error; row.bootRetried = true; await openPage(); } if (process.env.IO28_ATTACHED === "1") row.evidence.attachedFolder = await attachDiagnosticFolder(name); }
    row.navigationsAfterOpen = navigations;
    await withLimit(run(row.evidence), name);
    const faults = faultsSince(mark);
    if (faults.length) throw Error(`console faults: ${faults.join(" | ").slice(0, 600)}`);
  } catch (error) { row.result = "failed"; row.failure = (browser.isConnected() ? "" : `harness failure: browser closed at ${browserClosedAt}; `) + String(error).slice(0, 800); if (!browser.isConnected()) row.harness = true; await page?.screenshot({ path: join(output, `${name}-failed.png`) }).catch(() => undefined); }
  if (hostDiagnostics && page && !page.isClosed()) row.evidence.probe = await page.evaluate(() => globalThis.__ioProbeEvents ?? null).catch(error => ({ error: String(error) }));
  row.ms = Date.now() - started;
  row.navigationsDuring = navigations - (row.navigationsAfterOpen ?? navigations);
  if (row.navigationsDuring > 0) { row.void = "page navigated (hot reload) during the section"; row.result = "failed"; row.failure ??= row.void; }
  console.log(`[io-viewer-28:${locale}] ${row.result} ${name}${row.failure ? ` — ${row.failure.slice(0, 200)}` : ""}`);
  writeFileSync(join(output, "report.json"), JSON.stringify(report, null, 2));
};

await section("export-png-tiny", async evidence => {
  const file = await exportFormat("png", "tiny.png", { width: 24, height: 24, transparent: true });
  const image = await pixelsOf(file.bytes);
  let visible = 0;
  for (let i = 3; i < image.data.length; i += 4) if (image.data[i] > 0) visible++;
  evidence.file = { bytes: file.bytes.length, width: image.width, height: image.height, visible };
  assert.equal(file.bytes.subarray(0, 8).toString("hex"), "89504e470d0a1a0a");
  assert.deepEqual([image.width, image.height], [24, 24]);
  assert(visible > 0, "tiny PNG must contain visible pixels");
}, { fresh: true });
await section("export-png-default", async evidence => {
  const file = await exportFormat("png", "default.png");
  const image = await pixelsOf(file.bytes);
  evidence.file = { name: file.suggested, bytes: file.bytes.length, width: image.width, height: image.height, orange: orange(image) };
  assert.equal(file.bytes.subarray(0, 8).toString("hex"), "89504e470d0a1a0a");
  assert(file.suggested.endsWith(".png"));
  assert.deepEqual([image.width, image.height], [200, 200], "Default PNG dimensions");
  assert(orange(image) >= 200, "PNG must paint the emblem");
  if (hasSips) { evidence.sips = sips(["-g", "pixelWidth", "-g", "pixelHeight", "-g", "format", file.path]).trim().split("\n").slice(1).join(" "); assert(/format: png/.test(evidence.sips) && evidence.sips.includes(`pixelWidth: ${image.width}`), evidence.sips); }
}, { fresh: true });
await section("export-png-sized-opaque", async evidence => {
  const file = await exportFormat("png", "sized.png", { width: 321, height: 123, transparent: false });
  const image = await pixelsOf(file.bytes);
  const center = 4 * (61 * image.width + 160);
  const background = [...image.data.subarray(center, center + 4)];
  evidence.file = { width: image.width, height: image.height, background };
  assert.deepEqual([image.width, image.height], [321, 123]);
  assert.deepEqual(background, [255, 255, 255, 255], "opaque export must fill the unpainted center");
  if (hasSips) { evidence.sips = sips(["-g", "pixelWidth", "-g", "pixelHeight", file.path]).trim().split("\n").slice(1).join(" "); assert(evidence.sips.includes("pixelWidth: 321") && evidence.sips.includes("pixelHeight: 123"), evidence.sips); }
}, { fresh: true });
await section("export-png-transparent", async evidence => {
  const file = await exportFormat("png", "transparent.png", { width: 200, height: 200, transparent: true });
  const image = await pixelsOf(file.bytes);
  assert.deepEqual([image.width, image.height], [200, 200]);
  const center = 4 * (100 * image.width + 100);
  evidence.center = [...image.data.subarray(center, center + 4)];
  evidence.orange = orange(image);
  assert.equal(evidence.center[3], 0, "transparent export must keep the unpainted center clear");
  assert(evidence.orange >= 200, "transparent export must preserve the painted emblem");
}, { fresh: true });
await section("export-pdf", async evidence => {
  const file = await exportFormat("pdf", "drawing.pdf");
  const text = file.bytes.toString("latin1");
  evidence.file = { name: file.suggested, bytes: file.bytes.length, header: text.slice(0, 8), mediaBox: text.match(/\/MediaBox \[[^\]]*\]/)?.[0] };
  const painted = await assertPdfPainting(file.bytes, 1);
  evidence.pdfjs = { width: painted.width, height: painted.height };
  if (hasSips) { evidence.sips = sips(["-g", "pageWidth", "-g", "pageHeight", "-g", "format", file.path]).trim().split("\n").slice(1).join(" "); assert(/format: pdf/.test(evidence.sips), evidence.sips); }
}, { fresh: true });
await section("export-svg", async evidence => {
  const file = await exportFormat("svg", "drawing.svg");
  const text = file.bytes.toString("utf8");
  evidence.file = { name: file.suggested, bytes: file.bytes.length, head: text.slice(0, 80) };
  const parsed = await page.evaluate(source => { const doc = new DOMParser().parseFromString(source, "image/svg+xml"); return { error: doc.querySelector("parsererror")?.textContent ?? null, root: doc.documentElement.localName, paths: doc.querySelectorAll("path").length, viewBox: doc.documentElement.getAttribute("viewBox"), fractionalRgb: /rgb\([^)]*\./.test(source) }; }, text);
  evidence.content = parsed;
  assert.equal(parsed.error, null);
  assert.equal(parsed.root, "svg");
  assert(parsed.paths > 0, "SVG must carry vector paths");
  assert.equal(parsed.fractionalRgb, false, "SVG 1.1 rgb() channels must be integers");
  const raster = await pixelsOf(file.bytes);
  evidence.skiaRaster = { width: raster.width, height: raster.height, orange: orange(raster) };
  assert(orange(raster) >= 100, "Skia must render the exported SVG with the emblem colour");
}, { fresh: true });
for (const format of ["dxf", "dwg"]) {
  await section(`export-${format}`, async evidence => {
    const execute = await openForm("exportDocument");
    await form.arg("format").click({ timeout: 15000 });
    evidence.formatOptions = await page.getByRole("option").allTextContents();
    assert(evidence.formatOptions.some(label => label.toUpperCase() === format.toUpperCase()), `Format ${format.toUpperCase()} is not offered (offered: ${evidence.formatOptions.join(", ")})`);
    await page.getByRole("option", { name: format.toUpperCase(), exact: true }).click();
    const file = await download(() => execute.click({ timeout: 15000 }), `drawing.${format}`);
    evidence.file = { name: file.suggested, bytes: file.bytes.length, head: file.bytes.subarray(0, 40).toString("latin1") };
    if (format === "dxf") {
      const text = file.bytes.toString("latin1");
      assert(/^\s*0\r?\nSECTION/.test(text) && /\bENTITIES\b/.test(text) && /\bEOF\b/.test(text), "DXF structure");
      evidence.entities = (text.match(/\n(LINE|LWPOLYLINE|POLYLINE|SPLINE|ARC|CIRCLE|TEXT)\r?\n/g) ?? []).length;
      assert(evidence.entities > 0, "DXF must carry entities");
    } else assert(file.bytes.subarray(0, 4).toString("latin1") === "AC10", "DWG version magic");
  }, { fresh: true });
}
await section("export-txt", async evidence => {
  const file = await exportFormat("txt", "drawing.txt");
  evidence.file = { name: file.suggested, bytes: file.bytes.length, text: file.bytes.toString("utf8").slice(0, 200) };
  assert(file.suggested.endsWith(".txt"));
  assert(file.bytes.length >= 1);
}, { fresh: true });
await section("export-json", async evidence => {
  const file = await exportFormat("json", "drawing.json");
  const parsed = JSON.parse(file.bytes.toString("utf8"));
  evidence.file = { name: file.suggested, bytes: file.bytes.length, schema: parsed.schema, layers: parsed.layers?.length };
  assert(file.suggested.endsWith(".json"));
  assert(typeof parsed.schema === "string" && Array.isArray(parsed.layers) && parsed.layers.length >= 1, "document JSON with layers");
}, { fresh: true });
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
}, { fresh: true });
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
  await page.locator("canvas:visible").first().click({ position: { x: 5, y: 5 } }).catch(() => undefined);
  await page.keyboard.press("ControlOrMeta+z");
  await waitLayers(before, "undo");
  const chooser = page.waitForEvent("filechooser", { timeout: 15000 });
  await clickCommand("importArtifactDocument");
  await (await chooser).setFiles(withExtra.path);
  await waitLayers(before + 1, "imported archive document");
  evidence.layersAfterImport = before + 1;
}, { fresh: true });
await section("import-foreign-files-refused-without-crash", async evidence => {
  const samples = { "x.txt": "hello\n", "x.json": '{"a":1}' };
  const before = await layers();
  const results = {};
  for (const [name, content] of Object.entries(samples)) {
    const path = join(output, name);
    writeFileSync(path, content);
    const chooser = page.waitForEvent("filechooser", { timeout: 15000 });
    await clickCommand("importArtifactDocument");
    expectedArchiveRefusal = name;
    try {
      const refusal = page.waitForEvent("console", {
        predicate: message => isExpectedArchiveRefusal(message.type(), message.text(), name),
        timeout: 15000,
      });
      const [, notice] = await Promise.all([(await chooser).setFiles(path), refusal]);
      (evidence.refusals ??= {})[name] = notice.text().split("\n", 1)[0];
      results[name] = await layers();
    } finally {
      expectedArchiveRefusal = null;
    }
  }
  evidence.layersAfterEach = results;
  assert(Object.values(results).every(count => count === before), JSON.stringify(results));
}, { fresh: true });
await section("import-svg", async evidence => {
  const svg = '<svg xmlns="http://www.w3.org/2000/svg" width="160" height="120" viewBox="0 0 160 120"><rect x="8" y="12" width="40" height="32" fill="#ff0000"/><circle cx="80" cy="60" r="24" fill="#0000ff"/></svg>';
  const path = join(output, "two.svg");
  writeFileSync(path, svg);
  const countColors = async () => {
    const bitmap = await surface("editor").locator("canvas:visible").first().screenshot({ animations: "disabled", timeout: 10000 });
    const image = await pixelsOf(bitmap); let blue = 0, red = 0;
    for (let i = 0; i < image.data.length; i += 4) { if (image.data[i + 3] > 200 && image.data[i] < 40 && image.data[i + 1] < 40 && image.data[i + 2] > 200) blue++; if (image.data[i + 3] > 200 && image.data[i] > 215 && image.data[i + 1] < 40 && image.data[i + 2] < 40) red++; }
    return { blue, red };
  };
  evidence.baseline = await countColors();
  const chooser = page.waitForEvent("filechooser", { timeout: 20000 });
  await clickCommand("importSvg");
  await (await chooser).setFiles(path);
  const settle = Date.now() + 60000;
  let blue = 0, red = 0;
  while (Date.now() < settle) {
    const area = surface("editor");
    const bitmap = await area.locator("canvas:visible").first().screenshot({ animations: "disabled", timeout: 10000 }).catch(() => null);
    if (bitmap) { const image = await pixelsOf(bitmap); blue = 0; red = 0; for (let i = 0; i < image.data.length; i += 4) { if (image.data[i + 3] > 200 && image.data[i] < 40 && image.data[i + 1] < 40 && image.data[i + 2] > 200) blue++; if (image.data[i + 3] > 200 && image.data[i] > 215 && image.data[i + 1] < 40 && image.data[i + 2] < 40) red++; } }
    if (blue - evidence.baseline.blue > 100 && red - evidence.baseline.red > 100) break;
    await delay(500);
  }
  evidence.paint = { blue, red, layerStatus: await layers().catch(() => null) };
  assert(blue - evidence.baseline.blue > 100 && red - evidence.baseline.red > 100, `the imported SVG circle (blue) and rectangle (red) must paint on the canvas: ${JSON.stringify(evidence.paint)}`);
}, { fresh: true });

await section("viewer-imported-raster", async evidence => {
  const format = process.env.IO28_LARGE_RASTER_FORMAT;
  let raster, buffer, name = "raster-proof.png", mimeType = "image/png";
  if (format) {
    const { largeRaster } = await import("./large-raster-browser.mjs");
    const large = await largeRaster(format);
    ({ raster, buffer, mimeType, name } = large);
    evidence.legacyDataUriBytes = large.uriBytes;
  } else {
    raster = JSON.parse(readFileSync(join(ticketDir, "viewer-imported-raster.json"), "utf8"));
    const { default: Ajv } = await import("ajv");
    const schema = JSON.parse(readFileSync(join(ticketDir, "viewer-imported-raster.schema.json"), "utf8"));
    assert(new Ajv({ strict: true }).compile(schema)(raster), "Invalid neutral raster fixture");
    const { default: sharp } = await import("sharp");
    const source = createCanvas(raster.width, raster.height);
    const input = source.getContext("2d");
    input.fillStyle = `rgb(${raster.color.join(",")})`;
    input.fillRect(0, 0, raster.width, raster.height);
    buffer = source.toBuffer("image/png");
    const { data, info } = await sharp(buffer).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    assert.deepEqual([info.width, info.height, info.channels], [raster.width, raster.height, 4]);
    const expected = Buffer.from([...raster.color, 255]);
    for (let offset = 0; offset < data.length; offset += 4) assert(data.subarray(offset, offset + 4).equals(expected));
  }

  const initial = process.env.IO28_RASTER_START ?? (rasterIngressDiagnostics ? "demo" : "blank");
  assert(["blank", "demo"].includes(initial), "Expected blank or demo for the raster import");
  evidence.initial = initial;
  if (initial === "blank") {
    await byId("playground.navbar.fixture").click({ timeout: 15000 });
    await page.getByRole("option", { name: locale === "de" ? "Leere Zeichnung" : "Blank Drawing", exact: true }).click({ timeout: 15000 });
    await waitLayers(0, "blank drawing");
  } else {
    await settledPaint("editor", frame => frame.pixels >= fixture.bootPaint.minimumPixels, "initial Demo before image import", 3);
  }
  const baseline = await canvasPaint("editor", raster);
  assert(baseline, "Editor canvas was missing at baseline capture");
  assert.equal(baseline.pixels, 0, "Raster probe colour already appears before file import");
  const before = await layers();
  evidence.layers = { before };
  await page.evaluate(() => {
    const picks = [];
    globalThis.drawRasterPicks = picks;
    document.addEventListener("change", event => {
      if (!(event.target instanceof HTMLInputElement) || event.target.type !== "file" || picks.length >= 8) return;
      picks.push(Array.from(event.target.files ?? [], file => ({ bytes: file.size, mediaType: file.type })).slice(0, 4));
    }, true);
  });
  const execute = await openForm("addLayer");
  await pick("addLayer", "kind", locale === "de" ? "Bild" : "Image");
  const chosen = page.waitForEvent("filechooser", { timeout: 30000 });
  await execute.click({ timeout: 15000 });
  const started = performance.now();
  const errorsBefore = report.errors.length;
  await (await chosen).setFiles({ name, mimeType, buffer });
  evidence.elapsedMs = { picker: Math.round(performance.now() - started) };
  evidence.mimeType = mimeType;
  evidence.fileBytes = buffer.byteLength;
  try {
    await waitLayers(before + 1, "imported raster", {
      refusal: () => report.errors.slice(errorsBefore).find(error => error.includes("shell.documentTransfer.import-failed")),
      selected: 1,
    });
    evidence.layers.after = before + 1;
    evidence.elapsedMs.published = Math.round(performance.now() - started);
  } finally {
    evidence.picker = await page.evaluate(() => globalThis.drawRasterPicks).catch(() => undefined);
    evidence.observedLayerStatus = await readStatus().catch(() => null);
  }
  const paints = frame => frame.pixels >= raster.minimumPixels;
  evidence.editor = await settledPaint("editor", paints, "imported raster in editor", 2, raster);
  evidence.elapsedMs.editor = Math.round(performance.now() - started);
  if (process.env.IO28_MIXED_SVG === "1") {
    assert.equal(initial, "demo");
    assert(before > 0, "Mixed SVG needs both the Demo vector drawing and the imported image");
    const file = await exportFormat("svg", "mixed-raster.svg");
    const content = await page.evaluate(source => {
      const doc = new DOMParser().parseFromString(source, "image/svg+xml");
      const image = doc.getElementsByTagNameNS("http://www.w3.org/2000/svg", "image")[0];
      return {
        error: doc.querySelector("parsererror")?.textContent ?? null,
        paths: doc.getElementsByTagNameNS("http://www.w3.org/2000/svg", "path").length,
        images: doc.getElementsByTagNameNS("http://www.w3.org/2000/svg", "image").length,
        xlink: image?.getAttributeNS("http://www.w3.org/1999/xlink", "href"),
        href: image?.getAttribute("href"),
      };
    }, file.bytes.toString("utf8"));
    assert.equal(content.error, null);
    assert(content.paths > 0 && content.images === 1, "SVG must carry vector geometry and one raster image");
    if (process.env.DRAW_REQUIRE_SVG11_XLINK === "1") assert(content.xlink, "SVG 1.1 image must link through XLink");
    const uri = content.xlink ?? content.href;
    assert(uri?.startsWith("data:image/png;base64,"), "SVG image must link to its embedded PNG");
    const { default: sharp } = await import("sharp");
    const embedded = Buffer.from(uri.slice("data:image/png;base64,".length), "base64");
    const { data, info } = await sharp(embedded).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    assert.deepEqual([info.width, info.height, info.channels], [raster.width, raster.height, 4]);
    const expected = Buffer.from([...raster.color, 255]);
    for (let offset = 0; offset < data.length; offset += 4) assert(data.subarray(offset, offset + 4).equals(expected));
    const composite = await sharp(file.bytes).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    assert.equal(composite.info.channels, 4);
    assert(orange(composite) > 0, "The SVG's vector emblem must still render");
    let rasterPixels = 0;
    for (let offset = 0; offset < composite.data.length; offset += 4) {
      if (composite.data.subarray(offset, offset + 4).equals(expected)) rasterPixels++;
    }
    assert(rasterPixels > 0, "The SVG's embedded raster must paint alongside the vector emblem");
    evidence.mixedSvg = { bytes: file.bytes.length, paths: content.paths, pngBytes: embedded.length, rasterPixels, xlink: Boolean(content.xlink) };
    const pdf = await exportFormat("pdf", "mixed-raster.pdf");
    evidence.mixedPdf = { bytes: pdf.bytes.length, ...assertMixedPdfImage(pdf.bytes, raster) };
  }
  if (process.env.IO28_RASTER_EDITOR_ONLY === "1") return;
  await roleButton("viewer").click({ timeout: 30000 });
  await roleButton("viewer").and(page.locator('[aria-pressed="true"]')).waitFor({ timeout: 30000 });
  evidence.viewer = await settledPaint("viewer", paints, "imported raster in viewer", 2, raster);
  evidence.elapsedMs.viewer = Math.round(performance.now() - started);
  if (process.env.IO28_RASTER_SCREENSHOT_ORACLE === "1") {
    const { default: sharp } = await import("sharp");
    const screenshot = await captureCanvas("viewer", join(output, "viewer-imported-raster.png"));
    assert(screenshot, "Viewer canvas was missing at independent screenshot verification");
    const { data, info } = await sharp(screenshot).removeAlpha().raw().toBuffer({ resolveWithObject: true });
    assert.equal(info.channels, 3);
    const target = raster.color;
    let pixels = 0;
    for (let offset = 0; offset < data.length; offset += info.channels) {
      if (target.every((component, index) => Math.abs(data[offset + index] - component) <= raster.tolerance)) pixels++;
    }
    assert(pixels >= raster.minimumPixels, `Independent Viewer PNG colour check found ${pixels} pixels`);
    evidence.viewerScreenshot = { width: info.width, height: info.height, pixels };
  }
}, { fresh: true });

await section("viewer-enter-and-paint", async evidence => {
  await roleButton("viewer").click({ timeout: 30000 });
  await roleButton("viewer").and(page.locator('[aria-pressed="true"]')).waitFor({ timeout: 30000 });
  await surface("editor").waitFor({ state: "hidden", timeout: 30000 });
  evidence.paint = await settledPaint("viewer", frame => frame.pixels >= fixture.bootPaint.minimumPixels, "viewer paint", 3);
}, { fresh: true });
let viewerBefore;
await section("viewer-camera-wheel-zoom-in-out", async evidence => {
  viewerBefore = await settledPaint("viewer", frame => frame.pixels >= fixture.bootPaint.minimumPixels, "viewer baseline", 3);
  evidence.before = viewerBefore;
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
  const canvas = surface("viewer").locator("canvas:visible").first();
  const box = await canvas.boundingBox();
  await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
  for (const key of ["Delete", "Backspace", "ControlOrMeta+a", "ControlOrMeta+x", "ControlOrMeta+v", "ControlOrMeta+z", "r", "e", "t"]) await page.keyboard.press(key);
  await delay(1000);
  await page.getByRole("button", { name: /^(Command|Befehl)/ }).first().click({ timeout: 15000 }).catch(() => undefined);
  await delay(800);
  evidence.viewerEditCommandIds = await page.evaluate(() => [...document.querySelectorAll("[id]")].map(element => element.id).filter(id => /(addLayer|combineBoolean|editSelection|editPath|editFill|importSvg|importImage|setActiveExample|deleteLayer|loadDocumentJson)/.test(id) && !/\.arg\./.test(id)));
  assert.deepEqual(evidence.viewerEditCommandIds, [], "Viewer must not expose whole-artifact edit commands");
  const after = await settledPaint("viewer", frame => frame.pixels > 0, "post-edit paint", 3);
  assert.deepEqual([after.pixels, after.left, after.top, after.width, after.height], [baseline.pixels, baseline.left, baseline.top, baseline.width, baseline.height], "keyboard edit attempts must not change the viewed drawing");
});
await section("viewer-actions-export-document", async evidence => {
  const file = await download(() => clickCommand("exportArtifactDocument"), "viewer.semio-archive");
  evidence.viewerArchiveBytes = file.bytes.length;
  assert(file.bytes.length > 0);
  evidence.viewerOffersExportDocument = await page.locator('[id="action.exportDocument"], [id="command.exportDocument"]').count();
});
await section("viewer-example-switch-reaches-viewer", async evidence => {
  await roleButton("editor").click({ timeout: 30000 });
  await roleButton("editor").and(page.locator('[aria-pressed="true"]')).waitFor({ timeout: 30000 });
  await surface("editor").waitFor({ state: "visible", timeout: 30000 });
  const demoLayers = await layers();
  assert(demoLayers > 0, "The starting Demo must contain a drawing");
  const fixtureControl = page.locator('[id="playground.navbar.fixture"]');
  await fixtureControl.click({ timeout: 15000 });
  await page.getByRole("option", { name: fixture.blankExample.labels[locale], exact: true }).click({ timeout: 15000 });
  const started = Date.now();
  await waitLayers(0, "blank example");
  evidence.blankSwitchMs = Date.now() - started;
  await roleButton("viewer").click({ timeout: 30000 });
  await surface("viewer").waitFor({ state: "visible", timeout: 30000 });
  evidence.viewerBlank = await settledPaint("viewer", frame => frame.pixels === 0, "viewer blank without the emblem");
  await roleButton("editor").click({ timeout: 30000 });
  await roleButton("editor").and(page.locator('[aria-pressed="true"]')).waitFor({ timeout: 30000 });
  await surface("editor").waitFor({ state: "visible", timeout: 30000 });
  await fixtureControl.click({ timeout: 15000 });
  await page.getByRole("option", { name: fixture.example.label, exact: true }).click({ timeout: 15000 });
  await waitLayers(demoLayers, "restored Demo example");
  evidence.editorDemo = await settledPaint("editor", frame => frame.pixels >= fixture.bootPaint.minimumPixels, "editor Demo before Viewer switch", 2);
  await roleButton("viewer").click({ timeout: 30000 });
  await roleButton("viewer").and(page.locator('[aria-pressed="true"]')).waitFor({ timeout: 30000 });
  evidence.viewerDemo = await settledPaint("viewer", frame => frame.pixels >= fixture.bootPaint.minimumPixels, "viewer demo restored", 2);
});
await section("editor-restored", async evidence => {
  await roleButton("editor").click({ timeout: 30000 });
  await surface("editor").waitFor({ state: "visible", timeout: 30000 });
  evidence.paint = await settledPaint("editor", frame => frame.pixels >= fixture.bootPaint.minimumPixels, "editor restored", 2);
});

if (report.trace) writeFileSync(join(output, "trace-filtered.txt"), report.trace.filter(line => /importSvg|setCamera|undecodable|refused|NAVIGATED|CRASH|DISCONNECT|stage=|rej=/.test(line)).slice(-400).join("\n"));
report.result = sections.length > 0 && sections.every(row => row.result === "passed") && report.errors.length === 0 ? "passed" : "failed";
report.finalErrors = report.errors.slice(0, 20);
writeFileSync(join(output, "report.json"), JSON.stringify(report, null, 2));
await browser.close().catch(() => undefined);
console.log(`[io-viewer-28:${locale}] ${report.result}`);
process.exitCode = report.result === "passed" ? 0 : 1;
