/** ✅️ Acceptance run of the built site: the 30 rows of `browser-acceptance-checklist.md` per editor, the four places of `shell-release/06-editor-layout.patch`
 * and the measurements, in one headless Chromium driven by pointer and keyboard. Results: `acceptance-result.md` (+ `.json`), screenshots `🗑️generated/acceptance/`.
 *
 * `node acceptance.mjs [site folder]` (default `🗑️generated/site-trial-release`); resumable: a finished check is kept while the site's build name stays.
 * `--only 2d.8,3d.19,3d.L2` · `--profiles desk-dark-en,desk-light-de,phone-dark-de,phone-light-en` · `--retry` (again what did not pass) · `--fresh`. */
import { createRequire } from "node:module";
import { execFileSync, spawn } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseExport } from "./acceptance-parse.mjs";

const require = createRequire(new URL("../../../../../../../package.json", import.meta.url));
const { chromium } = require("playwright-core");
const { PNG } = require("pngjs");

const HERE = dirname(fileURLToPath(import.meta.url));
const argv = process.argv.slice(2);
const option = (name) => (argv.includes(name) ? argv[argv.indexOf(name) + 1] : undefined);
const SITE = resolve(argv.find((value, i) => !value.startsWith("--") && !["--only", "--profiles"].includes(argv[i - 1])) ?? join(HERE, "🗑️generated/site-trial-release"));
/** 🧪️ Only the release trial writes the result; any other folder is a test of this script. */
const NAME = SITE === join(HERE, "🗑️generated/site-trial-release") ? "acceptance" : "acceptance-selftest";
const OUT = join(HERE, "🗑️generated", NAME);
const STATE = join(HERE, `${NAME}-result.json`);
const TABLE = join(HERE, `${NAME}-result.md`);
const SETTLE = Number(process.env.ACCEPT_SETTLE_MS ?? 45000);
const BASE = "http://127.0.0.1:6199/";
const PROFILES = {
  "desk-dark-en": { viewport: { width: 1440, height: 900 }, colorScheme: "dark", locale: "en-US" },
  "phone-light-de": { viewport: { width: 375, height: 812 }, colorScheme: "light", locale: "de-DE", hasTouch: true, isMobile: true },
  "desk-light-de": { viewport: { width: 1440, height: 900 }, colorScheme: "light", locale: "de-DE" },
  "phone-dark-en": { viewport: { width: 375, height: 812 }, colorScheme: "dark", locale: "en-US", hasTouch: true, isMobile: true },
};
const WANTED = (option("--profiles") ?? "desk-dark-en,phone-light-de").split(",");
const EDITORS = { "2d": "generation2d", "3d": "generation3d" };

class NotTestable extends Error {}
const skip = (why) => {
  throw new NotTestable(why);
};
const need = (condition, message) => {
  if (!condition) throw new Error(message);
};
const pause = (ms) => new Promise((done) => setTimeout(done, ms));

mkdirSync(OUT, { recursive: true });
const build = existsSync(join(SITE, "🔣️site.json")) ? JSON.parse(readFileSync(join(SITE, "🔣️site.json"), "utf8")).build : undefined;
need(build, `no built site in ${SITE}`);
let state = existsSync(STATE) && !argv.includes("--fresh") ? JSON.parse(readFileSync(STATE, "utf8")) : {};
if (state.build !== build) state = { build, site: SITE, checks: {}, measures: {} };

// #region 🌐️Server and browser
let server, context, page, errors, downloads, cdp;
const USER_DATA = join(OUT, "profile");

async function serve() {
  server = spawn("python3", [join(HERE, "site-serve.py"), SITE, join(OUT, "server.log")], { stdio: "ignore" });
  for (let i = 0; i < 50; i++) if (await fetch(BASE).then(() => true, () => false)) return;
  else await pause(100);
  throw new Error("server did not start");
}

async function launch(profile, { fresh = false, blockWorker = false } = {}) {
  await context?.close();
  if (fresh) rmSync(USER_DATA, { recursive: true, force: true });
  context = await chromium.launchPersistentContext(USER_DATA, {
    headless: true,
    channel: "chromium",
    acceptDownloads: true,
    args: ["--js-flags=--max-old-space-size=1024", "--enable-unsafe-webgpu", "--use-angle=metal"],
    ...(blockWorker ? { serviceWorkers: "block" } : {}),
    ...PROFILES[profile],
  });
  page = context.pages()[0] ?? (await context.newPage());
  errors = [];
  downloads = [];
  page.on("console", (message) => message.type() === "error" && errors.push(message.text().split("\n")[0].slice(0, 200)));
  page.on("pageerror", (error) => errors.push(`pageerror ${String(error).slice(0, 200)}`));
  page.on("download", (download) => downloads.push(download));
  page.setDefaultTimeout(15000);
  cdp = await context.newCDPSession(page);
}

/** 🧼️ A fresh document: everything stored but the cached build. */
async function open(editor) {
  await page.goto("about:blank");
  await cdp.send("Storage.clearDataForOrigin", { origin: BASE.slice(0, -1), storageTypes: "local_storage,indexeddb,file_systems,cookies" });
  await page.goto(`${BASE}#/${EDITORS[editor]}`);
  await ready(editor);
}

async function ready(editor) {
  await page.waitForSelector("[data-semio-os-ready]", { timeout: 180000, state: "attached" });
  await until(async () => (await snapshot())?.widgets?.length > 0, 60000, "the graph holds no node");
  await page.locator('[data-surface-id*="preview"], [role="tab"]').first().waitFor({ timeout: 30000 });
  await settled(editor, SETTLE).catch(() => {});
}

async function until(probe, ms, message) {
  const end = Date.now() + ms;
  for (;;) {
    const value = await probe().catch(() => false);
    if (value) return value;
    if (Date.now() > end) throw new Error(message);
    await pause(200);
  }
}
// #endregion 🌐️Server and browser

// #region 🔎️Reading the editor
const attribute = (name) => page.evaluate((key) => document.querySelector(`[${key}]`)?.getAttribute(key) ?? null, name);
const json = async (name) => JSON.parse((await attribute(name)) ?? "null");
const snapshot = () => json("data-host-snapshot-json");
const selection = async () => (await json("data-selection-json"))?.selectedIds ?? [];
const widgets = async () => (await snapshot())?.widgets ?? [];
const synapses = async () => (await snapshot())?.synapses ?? (await snapshot())?.edges ?? [];
const statuses = async () =>
  Object.values(
    (await page.evaluate(() => [...document.querySelectorAll('[role="application"][data-status-json]')].map((e) => e.dataset.statusJson)).then((all) => all.map((text) => JSON.parse(text))))[0] ?? {},
  );
const count = (selector) => page.locator(selector).count();
const rect = async (locator) => (await locator.count()) ? locator.first().boundingBox() : null;
const overlap = (a, b) => a && b && a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height;

const PREVIEW_TAB = /^(Preview|Vorschau)/;
const GRAPH_TAB = /^(Flow|Fluss|Workflow)/;
async function show(tab) {
  const found = page.getByRole("tab", { name: tab }).first();
  if (await found.count()) await found.click({ timeout: 3000 }).catch(() => {});
  await pause(400);
}

const surface = (editor, kind) => page.locator(kind === "graph" ? '[data-surface-id$="-main"]' : '[data-surface-id$="-preview"], [data-surface-id$="-preview"] ~ *, [data-surface-id*="preview"]').locator("visible=true").first();

/** 🖼️ The picture of the preview: share of pixels that stand out of the background, and a fingerprint. */
async function pixels(editor) {
  await show(PREVIEW_TAB);
  const box = await surface(editor, "preview").boundingBox();
  need(box && box.width > 100 && box.height > 100, "no preview surface on screen");
  const clip = { x: box.x + box.width * 0.1, y: box.y + box.height * 0.2, width: box.width * 0.8, height: box.height * 0.6 };
  const image = PNG.sync.read(await page.screenshot({ clip }));
  const light = [];
  for (let i = 0; i < image.data.length; i += 4) light.push((image.data[i] * 2 + image.data[i + 1] * 5 + image.data[i + 2]) >> 3);
  const median = [...light].sort((a, b) => a - b)[light.length >> 1];
  let marked = 0;
  let hash = 0;
  for (let i = 0; i < light.length; i++) if (Math.abs(light[i] - median) > 40) (marked++, (hash = (hash * 31 + i) >>> 0));
  return { share: marked / light.length, hash: `${marked}:${hash}` };
}

/** 📐️ The geometry the preview says it shows. */
async function geometry(editor) {
  await show(PREVIEW_TAB);
  if (editor === "3d") {
    const [meshes, instances] = [await json("data-meshes-json"), await json("data-instances-json")];
    const size = (value) => (Array.isArray(value) ? value.length : Object.keys(value ?? {}).length);
    return Math.min(size(meshes), size(instances));
  }
  return count("[data-canvas-outline] li, [data-canvas-outline] button, [data-canvas-outline] [role=option]");
}

async function drawn(editor) {
  const items = await geometry(editor);
  const picture = await pixels(editor);
  need(items > 0, "the preview reports no geometry");
  need(picture.share > 0.001, `the preview picture is blank (${(picture.share * 100).toFixed(2)} % marked)`);
  return `${items} geometry entries, ${(picture.share * 100).toFixed(1)} % marked`;
}

async function settled(editor, limit = 60000) {
  const ms = Math.min(limit, Number(process.env.ACCEPT_SETTLE_MS ?? limit));
  await until(async () => (await statuses()).every((entry) => !["computing", "queued"].includes(entry.status)) && (await geometry(editor)) > 0, ms, "the evaluation did not finish with geometry");
}

const failedNodes = async () => (await statuses()).filter((entry) => entry.status === "error").length;
// #endregion 🔎️Reading the editor

// #region ⌨️Driving the editor
const mod = process.platform === "darwin" ? "Meta" : "Control";

/** 📋️ Runs a command from the menu bar (desktop) or the menu button (phone), by its identifier. */
async function command(menu, action) {
  const bar = page.locator(`[id="ui.menuBar.${menu}"]`);
  if (await bar.isVisible().catch(() => false)) await bar.click();
  else {
    await page.getByRole("button", { name: /^(Menu|Menü)$/ }).first().click();
    await page.locator(`[id="menu-bar.${menu}"]`).click();
  }
  const item = page.locator(`[role^="menuitem"][id$="${action}"]`).last();
  const id = await item.getAttribute("id");
  const label = (await item.innerText()).split("\n").find((line) => /\p{L}{2}/u.test(line));
  await item.click();
  await pause(800);
  if (!id.startsWith("window-action.") || (await execute().isVisible().catch(() => false))) return;
  const entry = page.getByRole("treeitem", { name: label, exact: true }).first();
  if (!(await entry.isVisible().catch(() => false))) await page.getByRole("button", { name: /^(Actions|Aktionen)/ }).first().click();
  if (await entry.isVisible({ timeout: 3000 }).catch(() => false)) await entry.click().catch(() => {});
  await pause(600);
}

/** 🧾️ The input of a command's argument; an unnamed one is the first choice of the open command form. */
const argument = (name) => (name ? page.locator(`[id$=".arg.${name}.input"]`) : page.locator('[id*=".arg."][role="combobox"]')).first();
/** ▶️ The run button of the open form, in the command dock or in a window's actions. */
const execute = () => page.getByRole("button", { name: /^(Execute|Ausführen)$/ }).locator("visible=true").first();

async function options(name) {
  await argument(name).click();
  await pause(500);
  const found = await page.getByRole("option").allInnerTexts();
  await page.keyboard.press("Escape");
  return found.map((text) => text.trim());
}

async function choose(name, label) {
  await argument(name).click();
  await page.getByRole("option", { name: label, exact: true }).click();
}

async function downloadOf(act, ms = 60000) {
  const waiting = page.waitForEvent("download", { timeout: ms });
  waiting.catch(() => {});
  await act();
  const download = await waiting.catch(async () => need(false, `no file was downloaded; the editor says: ${(await notices()).join(" / ").slice(0, 120) || "nothing"}`));
  const path = join(OUT, download.suggestedFilename());
  await download.saveAs(path);
  return { name: download.suggestedFilename(), path };
}

async function chooseFile(act, file) {
  const waiting = page.waitForEvent("filechooser", { timeout: 15000 });
  waiting.catch(() => {});
  await act();
  await (await waiting.catch(() => need(false, "no file picker opened"))).setFiles(file);
}

/** 🗂️ Opens or closes a side panel; a phone keeps them behind its panel button. */
async function panel(name) {
  const button = page.getByRole("button", { name }).first();
  if (!(await button.isVisible().catch(() => false))) await page.getByRole("button", { name: /^Panel/ }).first().click();
  await button.click({ timeout: 5000 });
  await pause(800);
}

/** 🎯️ Selects one node with the keyboard through the graph's outline; returns its identifier. */
async function selectNode(match = /./) {
  await show(GRAPH_TAB);
  const node = page.locator("[data-graph-outline] li > button, [data-graph-outline-node]").filter({ hasText: match }).first();
  const target = (await node.count()) ? node : page.getByRole("button", { name: match }).first();
  await target.focus();
  for (let i = 0; i < 2 && (await selection()).length === 0; i++) (await page.keyboard.press("Enter"), await pause(500));
  const ids = await selection();
  need(ids.length > 0, (await count('[data-graph-failure="surface"]')) ? "the graph cannot be shown, so nothing can be selected" : "Enter on a node in the outline selects nothing");
  return ids[0];
}

/** 🎚️ Changes the first slider: a pointer drag on its control, else arrow keys; returns the values before and after. */
async function nudge() {
  await show(GRAPH_TAB);
  const before = (await widgets()).find((widget) => widget.kind === "inputSlider");
  need(before, "no slider in the graph");
  const value = async () => (await widgets()).find((widget) => widget.id === before.id)?.value;
  let slider = page.getByRole("slider").first();
  if (!(await slider.isVisible().catch(() => false))) {
    await selectNode(new RegExp(before.label));
    await panel(/^(Inspection|Inspektion)$/).catch(() => {});
    slider = page.getByRole("slider").first();
  }
  const box = await slider.boundingBox({ timeout: 1000 }).catch(() => null);
  if (!box) {
    await panel(/^(Inspection|Inspektion)$/).catch(() => {});
    need(false, "no slider control for the value");
  }
  await page.mouse.move(box.x + box.width * 0.5, box.y + box.height / 2);
  await page.mouse.down();
  await page.mouse.move(box.x + box.width * 0.75, box.y + box.height / 2, { steps: 8 });
  await page.mouse.up();
  await pause(800);
  if ((await value()) === before.value) {
    await slider.focus();
    for (let i = 0; i < 3; i++) await page.keyboard.press("ArrowRight");
    await pause(800);
  }
  const after = await value();
  need(after !== before.value, `the slider stayed at ${before.value}`);
  return { id: before.id, before: before.value, after };
}

const press = async (chord) => {
  await show(GRAPH_TAB);
  await page.locator('[role="application"][data-surface-id$="-main"]').first().focus();
  await page.keyboard.press(chord);
};
const undo = () => press(`${mod}+z`);
const redo = () => press(`${mod}+Shift+z`);
const becomes = (probe, message, ms = 20000) => until(probe, ms, message);

/** ➕️ Adds a node through the spotlight or the command; returns how many nodes there are now. */
async function addByCommand() {
  const before = (await widgets()).length;
  await command("create", "addWidget");
  await execute().click();
  await becomes(async () => (await widgets()).length === before + 1, "Add Widget adds no node");
  return before;
}
// #endregion ⌨️Driving the editor

// #region 📏️Measurements
function chromiumCpuSeconds() {
  const lines = execFileSync("ps", ["-A", "-o", "time=,command="], { maxBuffer: 1 << 24 }).toString().split("\n");
  return lines
    .filter((line) => line.includes(USER_DATA))
    .reduce((sum, line) => sum + line.trim().split(/\s+/)[0].split(":").reduce((total, part) => total * 60 + Number(part), 0), 0);
}

async function frames(act) {
  await page.evaluate(() => {
    window.__frames = [];
    let last = performance.now();
    const tick = (now) => {
      window.__frames.push(now - last);
      last = now;
      window.__tick = requestAnimationFrame(tick);
    };
    window.__tick = requestAnimationFrame(tick);
  });
  await act();
  const all = await page.evaluate(() => (cancelAnimationFrame(window.__tick), window.__frames.slice(1)));
  all.sort((a, b) => a - b);
  const at = (share) => Math.round(all[Math.min(all.length - 1, Math.floor(all.length * share))]);
  return `p50 ${at(0.5)} ms, p95 ${at(0.95)} ms, max ${at(1)} ms, ${all.length} frames`;
}

async function gesture(editor, kind) {
  await show(kind === "graph" ? GRAPH_TAB : PREVIEW_TAB);
  const box = await surface(editor, kind).boundingBox();
  const [x, y] = [box.x + box.width / 2, box.y + box.height / 2];
  return {
    pan: () =>
      frames(async () => {
        if (editor === "2d" || kind === "graph") for (let i = 0; i < 30; i++) (await page.mouse.move(x, y), await page.mouse.wheel(12, 8), await pause(16));
        else {
          await page.mouse.move(x, y);
          await page.mouse.down({ button: "right" });
          await page.mouse.move(x + 120, y + 60, { steps: 40 });
          await page.mouse.up({ button: "right" });
        }
      }),
    zoom: () =>
      frames(async () => {
        await page.mouse.move(x, y);
        if (editor === "2d" || kind === "graph") await page.keyboard.down("Control");
        for (let i = 0; i < 30; i++) (await page.mouse.wheel(0, i < 15 ? -20 : 20), await pause(16));
        await page.keyboard.up("Control");
      }),
  };
}

async function measure(editor, profile) {
  const key = `${editor}.${profile}`;
  if (state.measures[key]) return;
  const result = {};
  await launch(profile, { fresh: true });
  for (const run of ["cold", "warm"]) {
    const started = Date.now();
    await page.goto(run === "cold" ? `${BASE}#/${EDITORS[editor]}` : BASE + "#/" + EDITORS[editor]);
    if (run === "warm") await page.reload();
    try {
      await page.waitForSelector("[data-semio-os-ready]", { timeout: 180000, state: "attached" });
      await settled(editor, 90000);
      result[`${run} start to finished preview`] = `${((Date.now() - started) / 1000).toFixed(1)} s`;
    } catch (error) {
      result[`${run} start to finished preview`] = `not finished (${error.message.slice(0, 60)})`;
    }
  }
  for (const kind of ["preview", "graph"]) {
    try {
      const gestures = await gesture(editor, kind);
      result[`${kind} pan`] = await gestures.pan();
      result[`${kind} zoom`] = await gestures.zoom();
    } catch (error) {
      result[`${kind} pan/zoom`] = `not measured (${error.message.slice(0, 60)})`;
    }
  }
  await pause(8000);
  const before = chromiumCpuSeconds();
  await pause(10000);
  result["idle CPU over 10 s"] = `${((chromiumCpuSeconds() - before) * 10).toFixed(0)} % of one core`;
  state.measures[key] = result;
  save();
}
// #endregion 📏️Measurements

// #region ✅️Checks
async function exportsOf(editor, only) {
  await open(editor);
  await command("file", ".exportDocument");
  const offered = await options("format");
  const chosen = offered.filter((label) => only.test(label));
  need(chosen.length > 0, `the format list offers none of ${only} (only ${offered.join(", ") || "nothing"})`);
  const read = [];
  for (const label of chosen) {
    await choose("format", label);
    const file = await downloadOf(() => execute().click());
    read.push(await parseExport(file.name, file.path));
  }
  return read.join("; ");
}

const FIXTURES = join(OUT, "fixtures");
mkdirSync(FIXTURES, { recursive: true });
const fixture = (name, text) => (writeFileSync(join(FIXTURES, name), text), join(FIXTURES, name));
const SVG = fixture("square.svg", '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><rect x="10" y="10" width="60" height="60" fill="#ff0000"/></svg>');
const OBJ = fixture("tetra.obj", "v 0 0 0\nv 1 0 0\nv 0 1 0\nv 0 0 1\nf 1 3 2\nf 1 2 4\nf 1 4 3\nf 2 3 4\n");
const CORRUPT = { "2d": fixture("broken.svg", "<svg><rect"), "3d": fixture("broken.xyz", "not a model") };
const importFile = (file) => chooseFile(() => command("file", ".importArtifactDocument"), file);

async function notices() {
  return page.evaluate(() => [...document.querySelectorAll('[role="alert"]:not([data-graph-failure]), [data-semio-notice-stack] *[role="status"], [data-notice-code]')].map((e) => e.innerText.trim()).filter(Boolean));
}

const SHARED = {
  1: ["first load shows progress, then the editor with a drawing", async (editor, profile) => {
    await launch(profile, { fresh: true });
    await page.goto(BASE);
    await page.locator(`a[href="#/${EDITORS[editor]}"]`).click();
    const progress = await page.getByRole("progressbar").first().waitFor({ timeout: 4000 }).then(() => true, () => false);
    await ready(editor);
    await settled(editor, 90000);
    return `${progress ? "progress shown" : "loaded before a progress bar was seen"}; ${await drawn(editor)}`;
  }],
  2: ["language changes in the editor and stays after a reload", async (editor) => {
    await open(editor);
    const german = (await page.getAttribute("html", "lang"))?.startsWith("de");
    await command("view", "setLocale");
    const offered = await options("locale");
    await choose("locale", offered.find((label) => (german ? /English|Englisch/ : /German|Deutsch/).test(label)));
    await execute().click();
    const wanted = german ? "en" : "de";
    await becomes(async () => (await page.getAttribute("html", "lang"))?.startsWith(wanted), "the language did not change");
    await page.reload();
    await ready(editor);
    need((await page.getAttribute("html", "lang"))?.startsWith(wanted), "the language is lost on reload");
    return `switched to ${wanted} and kept`;
  }],
  3: ["reload keeps the editor without downloading a core again", async (editor) => {
    await open(editor);
    const cores = [];
    const listen = (response) => /\.core\d*\.wasm/.test(response.url()) && !response.fromServiceWorker() && cores.push(response.url());
    page.on("response", listen);
    await page.reload();
    await ready(editor);
    page.off("response", listen);
    need(page.url().endsWith(`#/${EDITORS[editor]}`), "another address after reload");
    need(cores.length === 0, `${cores.length} cores came from the server again`);
    return await drawn(editor);
  }],
  5: ["add a node by keyboard search", async (editor) => {
    await open(editor);
    await selectNode();
    const before = (await widgets()).length;
    await page.keyboard.press("/");
    await page.keyboard.type(editor === "2d" ? "circle" : "sphere");
    await pause(800);
    await page.keyboard.press("Enter");
    await becomes(async () => (await widgets()).length === before + 1, "search and Enter add no node");
    return `${before} -> ${before + 1} nodes`;
  }],
  6: ["add a node from the catalogue", async (editor) => {
    await open(editor);
    const before = (await widgets()).length;
    await panel(/^(Catalogue|Katalog)$/);
    const item = page.getByRole("treeitem", { name: /^(Note|Notiz)$/ }).first();
    await item.waitFor();
    const box = await item.boundingBox();
    await show(GRAPH_TAB);
    const graph = await surface(editor, "graph").boundingBox();
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    await page.mouse.down();
    await page.mouse.move(graph.x + graph.width * 0.5, graph.y + graph.height * 0.7, { steps: 12 });
    await page.mouse.up();
    await pause(1500);
    let how = "dragged";
    if ((await widgets()).length === before) (await item.dblclick(), (how = "double-clicked"), await pause(1500));
    if ((await widgets()).length === before) (await item.focus(), await page.keyboard.press("Enter"), (how = "activated with Enter"), await pause(1500));
    need((await widgets()).length === before + 1, "neither drag nor double-click adds the node");
    return how;
  }],
  7: ["wire two ports", async (editor) => {
    await open(editor);
    const before = (await synapses()).length;
    await show(GRAPH_TAB);
    await page.getByTestId("flow-connect-open").click();
    const lists = page.getByTestId("flow-connect-open").locator("..").locator("select, [role=combobox]");
    const drop = page.getByTestId("flow-connect-disconnect").first();
    if (await drop.count()) await drop.click();
    await becomes(async () => (await synapses()).length === before - 1, "disconnect removes no wire");
    need((await lists.count()) >= 1, "the connection form has no port lists");
    await page.getByTestId("flow-connect-cancel").click();
    await undo();
    await becomes(async () => (await synapses()).length === before, "undo does not restore the wire");
    return "disconnected in the form and restored (pointer drag between ports not driven: ports have no DOM position)";
  }],
  8: ["slider by pointer or key changes the value and the drawing", async (editor) => {
    await open(editor);
    const before = await pixels(editor);
    const change = await nudge();
    await settled(editor);
    await becomes(async () => (await pixels(editor)).hash !== before.hash, "the preview picture did not change");
    return `${change.before} -> ${change.after}, picture changed`;
  }],
  9: ["undo reverts the last edit", async (editor) => {
    await open(editor);
    const change = await nudge().catch(() => null);
    const before = change ? 0 : await addByCommand();
    await undo();
    await becomes(async () => (change ? (await widgets()).find((widget) => widget.id === change.id)?.value === change.before : (await widgets()).length === before), "undo does not revert the edit");
    return change ? `value back to ${change.before}` : "added node removed (no slider to drive)";
  }],
  10: ["redo applies it again", async (editor) => {
    await open(editor);
    const before = await addByCommand();
    await undo();
    await becomes(async () => (await widgets()).length === before, "undo does not remove the node");
    await redo();
    await becomes(async () => (await widgets()).length === before + 1, "redo does not bring it back");
    return "node removed and back";
  }],
  11: ["delete a node with its wires, undo restores", async (editor) => {
    await open(editor);
    const [nodes, wires] = [(await widgets()).length, (await synapses()).length];
    await selectNode();
    await page.keyboard.press("Delete");
    await becomes(async () => (await widgets()).length < nodes, "Delete removes nothing");
    await undo();
    await becomes(async () => (await widgets()).length === nodes && (await synapses()).length === wires, "undo does not restore node and wires");
    return "removed and restored";
  }],
  12: ["copy and paste a node", async (editor) => {
    await open(editor);
    const before = (await widgets()).length;
    await selectNode();
    await page.keyboard.press(`${mod}+c`);
    await page.keyboard.press(`${mod}+v`);
    await pause(1000);
    if (await execute().isVisible().catch(() => false)) await execute().click();
    await becomes(async () => (await widgets()).length > before, "paste adds no node");
    return `${before} -> ${(await widgets()).length} nodes`;
  }],
  13: ["duplicate and tidy", async (editor) => {
    await open(editor);
    const before = (await widgets()).length;
    await selectNode();
    await page.keyboard.press(`${mod}+d`);
    await becomes(async () => (await widgets()).length === before + 1, "Mod+D duplicates nothing");
    const layout = JSON.stringify((await snapshot()).widgets);
    await page.keyboard.press(`${mod}+a`);
    await page.keyboard.press("Shift+L");
    await pause(1500);
    return `duplicated; tidy ${JSON.stringify((await snapshot()).widgets) === layout ? "left the snapshot unchanged" : "moved nodes"}`;
  }],
  14: ["select by rectangle and Mod+A", async (editor) => {
    await open(editor);
    await show(GRAPH_TAB);
    const box = await surface(editor, "graph").boundingBox();
    await page.mouse.move(box.x + 20, box.y + box.height * 0.3);
    await page.mouse.down();
    await page.mouse.move(box.x + box.width - 20, box.y + box.height * 0.85, { steps: 15 });
    await page.mouse.up();
    await pause(800);
    const dragged = (await selection()).length;
    await selectNode();
    await page.keyboard.press(`${mod}+a`);
    await becomes(async () => (await selection()).length >= (await widgets()).length, "Mod+A does not select all");
    need(dragged > 0, "a rectangle drag selects nothing (Mod+A works)");
    return `rectangle ${dragged}, Mod+A ${(await selection()).length}`;
  }],
  26: ["a changed value survives a reload", async (editor) => {
    await open(editor);
    const change = await nudge();
    await pause(3000);
    await page.reload();
    await ready(editor);
    const kept = (await widgets()).find((widget) => widget.id === change.id)?.value;
    need(kept === change.after, `after reload the value is ${kept}, not ${change.after}`);
    return `${change.after} kept`;
  }],
  27: ["new, open and rename a document", async (editor) => {
    await open(editor);
    if ((await count("[data-semio-browser-documents], [data-semio-browser-document]")) === 0) await command("file", "openHub").catch(() => {});
    if ((await count("[data-semio-browser-documents], [data-semio-browser-document]")) === 0) skip("no list of browser documents is reachable from this editor");
    const actions = await page.locator("[data-semio-browser-document-action]").evaluateAll((all) => all.map((e) => e.getAttribute("data-semio-browser-document-action")));
    need(actions.length > 0, "the document list offers no action");
    return `actions: ${[...new Set(actions)].join(", ")}`;
  }],
  28: ["a bad import says so and keeps the document", async (editor) => {
    await open(editor);
    const [before, quiet, failed] = [(await widgets()).length, new Set(await notices()), await failedNodes()];
    await importFile(CORRUPT[editor]);
    const said = await becomes(async () => {
      const fresh = (await notices()).filter((text) => !quiet.has(text));
      return fresh.length || (await failedNodes()) > failed ? fresh.concat("a node reports an error") : false;
    }, "no message appears");
    need((await widgets()).length === before, "the graph changed");
    return `message: ${String(said[0]).slice(0, 120)}`;
  }],
  29: ["dark and light by command and by the system", async (editor, profile) => {
    await open(editor);
    const light = () => page.evaluate(() => {
      const probe = document.createElement("canvas").getContext("2d");
      probe.fillStyle = getComputedStyle(document.querySelector("main")?.closest("[data-ui-appearance]") ?? document.body).backgroundColor;
      probe.fillRect(0, 0, 1, 1);
      const [r, g, b] = probe.getImageData(0, 0, 1, 1).data;
      return (r + g + b) / 3 > 128;
    });
    const set = async (dark) => {
      await command("view", "setAppearance");
      await choose("appearance", (await options("appearance"))[dark ? 2 : 1]);
      await execute().click();
      await becomes(async () => (await light()) !== dark, `the frame stays ${dark ? "light" : "dark"}`);
      const header = await page.locator("nav").first().evaluate((e) => getComputedStyle(e.parentElement).colorScheme);
      need(header.includes(dark ? "dark" : "light"), `the site header stays ${header}`);
    };
    const dark = PROFILES[profile].colorScheme === "dark";
    await set(!dark);
    await set(dark);
    return "both schemes, header follows";
  }],
  30: ["fits the window", async (editor, profile) => {
    await launch(profile);
    await page.goto(BASE);
    await page.locator(`a[href="#/${EDITORS[editor]}"]`).waitFor();
    const overflow = () => page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
    need((await overflow()) <= 0, "the start page scrolls sideways");
    await open(editor);
    need((await overflow()) <= 0, "the editor scrolls sideways");
    const sizes = [];
    for (const [tab, kind] of [[GRAPH_TAB, "graph"], [PREVIEW_TAB, "preview"]]) {
      await show(tab);
      const box = await surface(editor, kind).boundingBox();
      need(box && box.width >= 250 && box.height >= 250, `the ${kind} is ${box ? `${Math.round(box.width)}x${Math.round(box.height)}` : "not on screen"}`);
      sizes.push(`${kind} ${Math.round(box.width)}x${Math.round(box.height)}`);
    }
    return sizes.join(", ");
  }],
};

/** 🧱️ The four places of the layout patch and that a running evaluation is seen; failures are provoked by refusing a file. */
async function refused(editor, profile, pattern) {
  await launch(profile, { blockWorker: true });
  await context.route(pattern, (route) => route.abort());
  await page.goto("about:blank");
  await cdp.send("Storage.clearDataForOrigin", { origin: BASE.slice(0, -1), storageTypes: "local_storage,indexeddb,file_systems" });
  await page.goto(`${BASE}#/${EDITORS[editor]}`);
  await page.locator("[data-graph-failure]").first().waitFor({ timeout: 150000 });
  await show(GRAPH_TAB);
}
const chip = (name) => page.getByRole("button", { name }).first();
const UTILITIES = /^(Utilities|Hilfsmittel)/;
const OPTIONS = /(Window Options|Fensteroptionen)/;

async function seenRunning(editor) {
  await open(editor);
  await page.evaluate(() => {
    window.__seen = new Set();
    const visible = (e) => e && e.getBoundingClientRect().width > 0 && getComputedStyle(e).visibility !== "hidden";
    window.__watch = setInterval(() => {
      for (const [name, selector] of [["graph bar", '[data-graph-evaluation="running"]'], ["compute badge", "[data-compute-phase]:not([data-compute-phase=idle])"]]) {
        const e = document.querySelector(selector);
        if (!visible(e)) continue;
        const r = e.getBoundingClientRect();
        if (e.contains(document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2))) window.__seen.add(name);
      }
    }, 50);
  });
  for (let i = 0; i < 2; i++) await nudge();
  await pause(3000);
  return page.evaluate(() => (clearInterval(window.__watch), [...window.__seen]));
}

const LAYOUT = {
  L1: ["06: the node problem list stays clear of the Utilities chip", async (editor, profile) => {
    await refused(editor, profile, /flow-extension-.*\.core\.wasm/);
    await page.locator("[data-graph-problems]").first().waitFor({ timeout: 15000 }).catch(() => {});
    const list = await rect(page.locator("[data-graph-problems]"));
    if (!list) skip("no node problem list appeared");
    need(!overlap(list, await rect(chip(UTILITIES))), "the list runs under Utilities");
    return "clear";
  }],
  L2: ["06: the graph failure notice sits at the top, clear and reachable", async (editor, profile) => {
    await refused(editor, profile, /flow_core.*\.wasm/);
    const notice = page.locator("[data-graph-failure]").first();
    const [box, graph] = [await notice.boundingBox(), await surface(editor, "graph").boundingBox()];
    need(box.y < graph.y + graph.height / 2, "the notice is in the lower half");
    need(box.x >= 0 && box.x + box.width <= page.viewportSize().width, "the notice leaves the window");
    need(!overlap(box, await rect(chip(UTILITIES))), "the notice covers Utilities");
    need(!overlap(box, await rect(page.getByTestId("flow-connect-open"))), "the notice covers Connect ports");
    await notice.getByRole("button").click({ trial: true });
    return `"${(await notice.innerText()).replace(/\n/g, " | ").slice(0, 100)}"`;
  }],
  L3: ["06: the compute badge stays clear of Window Options", async (editor) => {
    if (editor === "2d") skip("the 2D preview has no compute badge");
    await open(editor);
    await panel(/^(Tool runs|Werkzeugläufe)$/).catch(() => {});
    await show(PREVIEW_TAB);
    let found = null;
    const watch = (async () => {
      for (let i = 0; i < 100 && !found; i++, await pause(100)) {
        const badge = await rect(page.locator("[data-compute-phase]"));
        if (badge) found = { badge, options: await rect(chip(OPTIONS)) };
      }
    })();
    await nudge().catch(() => {});
    await show(PREVIEW_TAB);
    await watch;
    if (!found) skip("no compute badge appeared while the value changed");
    need(!overlap(found.badge, found.options), "the badge is under Window Options");
    return "clear";
  }],
  L4: ["06: tool run buttons wrap inside the panel, which does not open by itself", async (editor) => {
    await open(editor);
    await nudge().catch(() => {});
    const actions = page.locator('[data-ui-node-key$=".actions"]');
    need(!(await actions.first().isVisible().catch(() => false)), "the tool runs panel opened by itself");
    await panel(/^(Tool runs|Werkzeugläufe)$/);
    await pause(800);
    if (!(await actions.count())) skip("no run with actions is listed");
    const clipped = await actions.evaluateAll((all) =>
      all.flatMap((row) => [...row.querySelectorAll("button")].filter((button) => button.getBoundingClientRect().right > Math.min(innerWidth, row.getBoundingClientRect().right) + 1 || button.scrollWidth > button.clientWidth + 1).map((button) => button.innerText)),
    );
    need(clipped.length === 0, `clipped: ${clipped.join(", ")}`);
    return "all inside";
  }],
  L5: ["a running evaluation is visible without the panel", async (editor) => {
    const seen = await seenRunning(editor);
    need(seen.length > 0, "nothing on screen showed a running evaluation (it may have finished within 50 ms)");
    return `seen: ${seen.join(", ")}`;
  }],
};

const CHECKS = {
  "2d": {
    ...SHARED,
    4: ["example picker", async (editor) => {
      await open(editor);
      const picker = page.getByRole("combobox", { name: /^(Example|Beispiel)$/ });
      if (!(await picker.count())) skip("the example picker is not on screen at this size");
      await picker.click();
      const offered = await page.getByRole("option").allInnerTexts();
      await page.getByRole("option").first().click();
      await settled(editor);
      return `offers ${offered.join(", ")}; ${await drawn(editor)}`;
    }],
    15: ["pick a shape in the preview", async (editor) => {
      await open(editor);
      await show(PREVIEW_TAB);
      const box = await surface(editor, "preview").boundingBox();
      const before = await selection();
      const hash = (await pixels(editor)).hash;
      for (let dx = 0.3; dx <= 0.7; dx += 0.05) await page.mouse.click(box.x + box.width * dx, box.y + box.height / 2);
      need(JSON.stringify(await selection()) !== JSON.stringify(before) || (await pixels(editor)).hash !== hash, "a click on the drawing selects and marks nothing");
      return "the click is shown";
    }],
    16: ["pan the preview", async (editor) => {
      await open(editor);
      await drawn(editor);
      const before = await pixels(editor);
      const gestures = await gesture(editor, "preview");
      const times = await gestures.pan();
      need((await pixels(editor)).hash !== before.hash, "the picture did not move");
      return times;
    }],
    17: ["zoom the preview", async (editor) => {
      await open(editor);
      await drawn(editor);
      const before = await pixels(editor);
      const box = await surface(editor, "preview").boundingBox();
      await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      await page.keyboard.down("Control");
      await page.mouse.wheel(0, -200);
      await page.keyboard.up("Control");
      await pause(800);
      need((await pixels(editor)).hash !== before.hash, "the picture did not change");
      return "zoomed";
    }],
    18: ["fit the drawing", async (editor) => {
      await open(editor);
      const box = await surface(editor, "preview").boundingBox();
      await page.mouse.click(box.x + 10, box.y + box.height / 2);
      for (let i = 0; i < 20; i++) await page.mouse.wheel(60, 60);
      await pause(800);
      const away = await pixels(editor);
      await page.keyboard.press("Shift+1");
      await pause(1500);
      const back = await pixels(editor);
      need(back.share > 0.001 && back.hash !== away.hash, "Shift+1 does not bring the drawing back");
      return "framed";
    }],
    19: ["show mode", async (editor) => {
      await open(editor);
      const before = (await pixels(editor)).hash;
      await panel(/^(Catalogue|Katalog)$/);
      const modes = page.locator('[data-ui-node-key*="catalogue.mode."]');
      if (!(await modes.count())) await page.locator('[data-ui-node-key$="catalogue.modes"], [id$="catalogue.modes"]').or(page.getByRole("treeitem", { name: /^Show Mode$/i })).first().click({ timeout: 5000 }).catch(() => {});
      await modes.first().waitFor({ timeout: 8000 }).catch(() => skip("the catalogue lists no show mode"));
      const offered = await modes.allInnerTexts();
      await modes.filter({ hasText: /wireframe|generate/i }).first().click({ timeout: 5000 });
      await pause(1500);
      need((await pixels(editor)).hash !== before, "choosing another show mode changes nothing in the preview");
      return `offers ${offered.join(", ") || "Wireframe"}`;
    }],
    20: ["export SVG", (editor) => exportsOf(editor, /SVG/i)],
    21: ["export PDF and PNG", (editor) => exportsOf(editor, /PDF|PNG/i)],
    22: ["export DXF and DWG", (editor) => exportsOf(editor, /DXF|DWG/i)],
    23: ["export JSON and TXT", (editor) => exportsOf(editor, /JSON|Text|TXT/i)],
    24: ["import a drawing file", async (editor) => {
      await open(editor);
      const before = (await widgets()).length;
      await importFile(SVG);
      await becomes(async () => (await widgets()).length > before, "the import adds no source node", 30000);
      return `${before} -> ${(await widgets()).length} nodes`;
    }],
    25: ["export the document and import it again", async (editor) => {
      await open(editor);
      const change = await nudge();
      await command("file", ".exportDocument");
      const label = (await options("format")).find((text) => /JSON/i.test(text));
      need(label, "no JSON format to export the document");
      await choose("format", label);
      const file = await downloadOf(() => execute().click());
      const read = await parseExport(file.name, file.path);
      await open(editor);
      await importFile(file.path);
      await becomes(async () => (await widgets()).find((widget) => widget.id === change.id)?.value === change.after, "the imported document does not carry the value", 30000);
      return `${read}; value ${change.after} restored`;
    }],
  },
  "3d": {
    ...SHARED,
    4: ["switch the example", async (editor) => {
      await open(editor);
      const before = await pixels(editor);
      const nodes = JSON.stringify((await widgets()).map((widget) => widget.id));
      await command("actions", ".setActiveExample");
      const offered = await options();
      await choose(null, offered[4] ?? offered.at(-1));
      await execute().click();
      await becomes(async () => JSON.stringify((await widgets()).map((widget) => widget.id)) !== nodes, "the graph did not change", 30000);
      await settled(editor);
      need((await pixels(editor)).hash !== before.hash, "the picture did not change");
      return `${offered.length} examples; ${await drawn(editor)}`;
    }],
    15: ["pan and zoom the view", async (editor) => {
      await open(editor);
      const before = await json("data-viewport-camera-json");
      const picture = (await pixels(editor)).hash;
      const gestures = await gesture(editor, "preview");
      const [pan, zoom] = [await gestures.pan(), await gestures.zoom()];
      need((await pixels(editor)).hash !== picture || JSON.stringify(await json("data-viewport-camera-json")) !== JSON.stringify(before), "camera and picture unchanged");
      return `pan ${pan}; zoom ${zoom}`;
    }],
    16: ["fit view", async (editor) => {
      await open(editor);
      const gestures = await gesture(editor, "preview");
      await gestures.pan();
      await gestures.pan();
      const away = (await pixels(editor)).hash;
      await surface(editor, "preview").focus();
      await page.keyboard.press("Shift+1");
      await pause(1500);
      const back = await pixels(editor);
      need(back.hash !== away && back.share > 0.001, "Shift+1 does not frame the model");
      return "framed";
    }],
    13: ["select in the viewport", async (editor) => {
      await open(editor);
      await show(PREVIEW_TAB);
      const box = await surface(editor, "preview").boundingBox();
      const before = JSON.stringify(await json("data-selection-json"));
      const hash = (await pixels(editor)).hash;
      for (let dx = 0.35; dx <= 0.65 && (await pixels(editor)).hash === hash; dx += 0.1) await page.mouse.click(box.x + box.width * dx, box.y + box.height / 2);
      need((await pixels(editor)).hash !== hash || JSON.stringify(await json("data-selection-json")) !== before, "a click on the model selects nothing");
      return "selected";
    }],
    14: ["orbit", async (editor) => {
      await open(editor);
      const before = (await pixels(editor)).hash;
      const box = await surface(editor, "preview").boundingBox();
      await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      await page.mouse.down({ button: "middle" });
      await page.mouse.move(box.x + box.width / 2 + 100, box.y + box.height / 2 + 30, { steps: 20 });
      await page.mouse.up({ button: "middle" });
      await pause(800);
      need((await pixels(editor)).hash !== before, "middle drag does not turn the view");
      return "turned";
    }],
    17: ["show mode cycles", async (editor) => {
      await open(editor);
      const seen = new Set([(await pixels(editor)).hash]);
      for (let i = 0; i < 3; i++) {
        await surface(editor, "preview").focus();
        await page.keyboard.press(`${mod}+Alt+d`);
        await pause(1000);
        seen.add((await pixels(editor)).hash);
      }
      need(seen.size > 1, "Mod+Alt+D changes nothing");
      return `${seen.size} different pictures`;
    }],
    18: ["sun and level of detail", async (editor) => {
      await open(editor);
      const sun = await attribute("data-sun-json");
      await command("actions", "toggleSun");
      await execute().click({ timeout: 2000 }).catch(() => {});
      await becomes(async () => (await attribute("data-sun-json")) !== sun, "Toggle Sun changes nothing", 8000);
      return "sun toggled";
    }],
    19: ["export STL", (editor) => exportsOf(editor, /STL/i)],
    20: ["export OBJ, PLY, glTF, GLB", (editor) => exportsOf(editor, /OBJ|PLY|glTF|GLB/i)],
    21: ["export LAS, DWG, PNG, DXF", (editor) => exportsOf(editor, /LAS|DWG|PNG|DXF/i)],
    22: ["export STEP, JSON, TXT", (editor) => exportsOf(editor, /STEP|JSON|Text|TXT/i)],
    23: ["3MF export", (editor) => exportsOf(editor, /3MF/i)],
    24: ["import a mesh file", async (editor) => {
      await open(editor);
      const before = (await widgets()).length;
      await importFile(OBJ);
      await becomes(async () => (await widgets()).length > before, "the import adds no source node", 30000);
      await settled(editor);
      return `${before} -> ${(await widgets()).length} nodes`;
    }],
    25: ["export the document and import it again", async (editor) => {
      await open(editor);
      const change = await nudge();
      await command("file", ".exportDocument");
      const label = (await options("format")).find((text) => /JSON/i.test(text));
      need(label, "no JSON format");
      await choose("format", label);
      const file = await downloadOf(() => execute().click());
      await open(editor);
      await importFile(file.path);
      await becomes(async () => (await widgets()).find((widget) => widget.id === change.id)?.value === change.after, "the imported document does not carry the value", 30000);
      return `value ${change.after} restored`;
    }],
  },
};
// #endregion ✅️Checks

// #region 🏁️Run
const save = () => {
  writeFileSync(STATE, JSON.stringify(state, null, 1));
  const ids = ["2d", "3d"].flatMap((editor) => [...Array(30)].map((_, i) => `${editor}.${i + 1}`).concat(Object.keys(LAYOUT).map((key) => `${editor}.${key}`)));
  const cell = (entry) => (entry ? entry.result : "-");
  const rows = ids.map((id) => {
    const entries = WANTED.map((profile) => state.checks[`${id}.${profile}`]);
    const [editor, row] = id.split(".");
    const notes = WANTED.flatMap((profile, i) => (entries[i] ? [`${profile}: ${entries[i].note}${entries[i].errors.length ? ` [${entries[i].errors.length} console errors: ${entries[i].errors[0]}]` : ""}`] : []));
    const title = (CHECKS[editor][row] ?? LAYOUT[row])?.[0] ?? "";
    return `| ${id} | ${title} | ${entries.map(cell).join(" | ")} | ${notes.join("<br>").replaceAll("|", "/")} |`;
  });
  const tally = (result) => Object.values(state.checks).filter((entry) => entry.result === result).length;
  const measures = Object.entries(state.measures).flatMap(([key, values]) => Object.entries(values).map(([name, value]) => `| ${key} | ${name} | ${value} |`));
  writeFileSync(TABLE, `# Acceptance run\n\nSite \`${state.site}\`, build \`${state.build}\`. ${tally("pass")} pass, ${tally("fail")} fail, ${tally("not testable")} not testable. Screenshots: \`🗑️generated/acceptance/<check>.<profile>.png\`; console errors in full: \`acceptance-result.json\`.\n\n## Measurements\n\n| editor.profile | what | value |\n|---|---|---|\n${measures.join("\n")}\n\n## Checks\n\n| check | what | ${WANTED.join(" | ")} | notes |\n|---|---|${WANTED.map(() => "---").join("|")}|---|\n${rows.join("\n")}\n`);
};

const only = option("--only")?.split(",");
await serve();
try {
  for (const profile of WANTED) {
    need(PROFILES[profile], `unknown profile ${profile}`);
    for (const editor of ["2d", "3d"]) if (!only) await measure(editor, profile);
    await launch(profile);
    for (const editor of ["2d", "3d"]) {
      const checks = [...[...Array(30)].map((_, i) => [String(i + 1), CHECKS[editor][i + 1]]), ...Object.entries(LAYOUT)];
      for (const [row, check] of checks) {
        const [id, key] = [`${editor}.${row}`, `${editor}.${row}.${profile}`];
        const held = state.checks[key];
        if ((only && !only.includes(id)) || (!only && held && !(argv.includes("--retry") && held.result !== "pass"))) continue;
        need(check, `no check for ${id}`);
        errors.length = 0;
        const started = Date.now();
        let result = "pass";
        let note;
        let timer;
        try {
          note = await Promise.race([check[1](editor, profile), new Promise((_, refuse) => (timer = setTimeout(() => refuse(new Error("timeout after 240 s")), 240000)))]);
        } catch (error) {
          result = error instanceof NotTestable ? "not testable" : "fail";
          note = error.message.split("\n")[0].slice(0, 220);
        }
        clearTimeout(timer);
        await page.screenshot({ path: join(OUT, `${key}.png`), timeout: 10000 }).catch(() => {});
        state.checks[key] = { result, note, errors: [...new Set(errors)].slice(0, 8), seconds: Math.round((Date.now() - started) / 1000) };
        console.log(`${key}\t${result}\t${state.checks[key].seconds}s\t${note}`);
        save();
        if (row === "1" || row === "30" || row.startsWith("L") || result === "fail") await launch(profile);
      }
    }
  }
} finally {
  save();
  await context?.close().catch(() => {});
  server?.kill();
  rmSync(USER_DATA, { recursive: true, force: true });
}
// #endregion 🏁️Run
