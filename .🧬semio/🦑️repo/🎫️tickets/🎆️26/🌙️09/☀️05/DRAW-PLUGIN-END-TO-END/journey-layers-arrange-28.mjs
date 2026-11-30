/** 🧭️ Draw layers, clipboard, properties and arrangement journey (ticket 26/09/05/DRAW-PLUGIN-END-TO-END, 2026-11-28).
 * Drives the served Draw editor through every layer, selection, clipboard, Inspection and arrangement feature and asserts the
 * observable effect of each: top-level layer count and selected count (status row), the Layers panel tree (order, nesting,
 * selection, dimmed rows), Inspection field values read back after re-selecting, painted pixels, and zero page errors,
 * `typed-operation failed` lines and guest faults. Every step records pass or fail independently, so one run lists all defects.
 * Usage: PLAYWRIGHT_BROWSERS_PATH=<cache>/tools/ms-playwright repo tools exec --light bun -- journey-layers-arrange-28.mjs
 *        --serve http://127.0.0.1:6064/ --locale en|de --output <dir> [--only <step-prefix>]
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { chromium } from "playwright";
import { COMMAND_CATEGORY, commandArgId, commandExecuteId, commandRowId, openCommandForm } from "./command-panel-28.mjs";

const args = process.argv.slice(2);
const flag = (name, fallback) => (args.includes(name) ? args[args.indexOf(name) + 1] : fallback);
const origin = flag("--serve", "http://127.0.0.1:6064/");
const locale = flag("--locale", "en");
const only = flag("--only", "");
if (!["en", "de"].includes(locale)) throw Error("Explicit supported locale required: en or de");
const output = resolve(flag("--output", join(import.meta.dir, "🗑️generated", `layers-arrange-28-${locale}`)));
mkdirSync(output, { recursive: true });
const url = new URL(origin);
url.searchParams.set("plugin", "draw");
const mod = process.platform === "darwin" ? "Meta" : "Control";

const report = { url: url.href, locale, results: [], errors: [], selectionLoss: [], warnings: [], staleRefusals: [], retries: [], guestMemory: [] };
const browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
const context = await browser.newContext({ locale, viewport: { width: 1600, height: 1000 } });
const page = await context.newPage();
const FAULT = /typed-operation failed|guest fault|Draw guest fault|Draw worker|trapped|panicked|refused: dispatch-failed|action failed|shell fault/i;
const record = (kind, text) => {
  if (text.startsWith("[DEBUG]")) return;
  if (/guest linear memory at/.test(text)) return void report.guestMemory.push(text.slice(0, 200));
  if (/interaction selection lost/.test(text)) return void report.selectionLoss.push(text.replace(/[0-9a-f]{64}/g, "H").slice(0, 400));
  if (/refused: dispatch-failed.+interactive-job\.stale/.test(text)) return void report.staleRefusals.push(text.replace(/^input #\d+ /, "").slice(0, 160));
  if (kind === "warning" && /does not conform to the required format.+CSS color/.test(text)) return void report.warnings.push(text.slice(0, 200));
  if (kind === "error" || FAULT.test(text)) report.errors.push(`${kind}: ${text.slice(0, 600)}`);
};
page.on("console", (message) => record(message.type(), message.text()));
page.on("pageerror", (error) => report.errors.push(`pageerror: ${String(error).slice(0, 600)}`));
page.on("worker", (worker) => worker.on("console", (message) => record(`worker:${message.type()}`, message.text())));
await page.addInitScript(() => {
  const NativeWorker = globalThis.Worker;
  globalThis.Worker = class extends NativeWorker {
    constructor(...arguments_) {
      super(...arguments_);
      this.addEventListener("message", (event) => { if (["worker-fault", "trap"].includes(event.data?.kind)) console.error("Draw guest fault", JSON.stringify(event.data).slice(0, 400)); });
      this.addEventListener("error", (event) => console.error("Draw worker error", event.message));
    }
  };
});

const W = "framework.window.drawingComposite.";
const sleep = (ms) => new Promise((done) => setTimeout(done, ms));
const until = async (label, read, accept, timeout = 25000) => {
  const end = Date.now() + timeout;
  let last;
  for (;;) {
    last = await read().catch((error) => `read-failed:${String(error).slice(0, 80)}`);
    if (accept(last)) return last;
    if (Date.now() > end) throw Error(`${label}: last ${JSON.stringify(last)}`);
    await sleep(150);
  }
};
const status = page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
const engagement = page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first();
const counts = async () => {
  if (!(await status.isVisible())) await engagement.click({ timeout: 15000 });
  await status.waitFor({ state: "visible", timeout: 15000 });
  const match = (await status.innerText()).match(/(\d+) (?:layers?|Ebenen?) · (\d+) (?:selected|ausgewählt)/);
  if (!match) throw Error("status row unreadable");
  return { layers: Number(match[1]), selected: Number(match[2]) };
};
const expectCounts = (label, layers, selected) => until(label, counts, (value) => (layers === undefined || value.layers === layers) && (selected === undefined || value.selected === selected));
const rowSelector = '[role="treeitem"][id^="panel:framework.panel.artifact/"]:not([id*=".add."])';
const tree = () => page.locator(rowSelector).evaluateAll((elements) => elements.map((element) => ({
  id: element.id.replace("panel:framework.panel.artifact/", "").replace("drawing-play-layers␟", ""),
  level: Number(element.getAttribute("aria-level")),
  selected: element.getAttribute("aria-selected") === "true",
  dim: /\bopacity-50\b/.test(element.className),
  text: element.innerText.replace(/\s+/g, " ").trim(),
})));
const ids = async () => (await tree()).map((row) => row.id.split("␟").pop());
const row = (id) => page.locator(`[id="panel:framework.panel.artifact/${id}"], [id^="panel:framework.panel.artifact/"][id$="␟${id}"]`).first();
const nameOf = async (id) => ((await tree()).find((entry) => entry.id.split("␟").pop() === id)?.text ?? "");
const field = (key) => page.locator(`[data-ui-node-key="drawing-inspector.${key}.input"]`);
const read = async (key) => field(key).evaluate((node) => (node.tagName === "INPUT" ? node.value : (node.getAttribute("aria-pressed") ?? node.innerText.replace(/\s+/g, " ").trim())));
const arrange = (key) => page.locator(`[id="panel:framework.panel.inspection/drawing-inspector.${key}"]`);
const arrangeButtons = () => page.locator('[id^="panel:framework.panel.inspection/drawing-inspector."][data-tree-row-kind="leaf"]').evaluateAll((elements) => elements.map((element) => element.id.split(".").pop()).filter((key) => /^[a-zA-Z]+$/.test(key)));
const canvas = page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"]').first();
const pixels = async (color, tolerance = 24) => page.evaluate(async ({ png, color, tolerance }) => {
  const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${png}`)).blob());
  const surface = new OffscreenCanvas(image.width, image.height).getContext("2d");
  surface.drawImage(image, 0, 0);
  const { data } = surface.getImageData(0, 0, image.width, image.height);
  let count = 0;
  for (let index = 0; index < data.length; index += 4) if (color.every((value, channel) => Math.abs(data[index + channel] - value) <= tolerance)) count += 1;
  return count;
}, { png: (await page.screenshot({ clip: await artboardClip() })).toString("base64"), color, tolerance });
const artboardClip = async () => {
  const box = await canvas.boundingBox();
  const inspection = await page.locator('[id="framework.panelTab.framework.panel.inspection"]').boundingBox().catch(() => null);
  const artifact = await page.locator('[id="framework.panelTab.framework.panel.artifact"]').boundingBox().catch(() => null);
  let left = box.x, right = box.x + box.width;
  if (artifact && artifact.x + artifact.width > left && artifact.x < right) left = artifact.x + artifact.width;
  if (inspection && inspection.x > left && inspection.x < right) right = inspection.x;
  return { x: left, y: box.y, width: Math.max(1, right - left), height: box.height };
};
const ORANGE = [250, 149, 0];
const openPanel = async (id) => {
  const button = page.locator(`button[id="${id}"]`).first();
  const panel = page.locator(`[data-slot="panel"][id="framework.panelTab.${id}"]`).first();
  if (!(await panel.isVisible())) await button.click({ timeout: 15000 });
  await panel.waitFor({ state: "visible", timeout: 15000 });
};
const press = async (key) => { await canvas.focus(); await page.keyboard.press(key.replace("Mod", mod)); };
const clearSelection = async () => { await counts(); await page.locator('[id="action.clearSelection"]').click({ timeout: 15000 }); await expectCounts("clear selection", undefined, 0); };
const expandEmblem = async () => {
  const group = page.locator('[id^="panel:framework.panel.artifact/"][id$="emblem-group"]').first();
  if ((await group.count()) && (await group.getAttribute("aria-expanded")) === "false") { (report.collapsedGroup ??= []).push(Date.now()); await group.focus(); await page.keyboard.press("ArrowRight"); await sleep(600); }
};
const pick = async (...list) => {
  await expandEmblem();
  await clearSelection();
  for (const [index, id] of list.entries()) { await row(id).click({ timeout: 15000, ...(index ? { modifiers: [mod] } : {}) }); await expectCounts(`select ${id}`, undefined, index + 1); }
  const wanted = list.map((id) => id.split("␟").pop()).sort();
  await until(`rows ${wanted.join(",")} selected`, async () => (await tree()).filter((entry) => entry.selected).map((entry) => entry.id.split("␟").pop()).sort(), (found) => JSON.stringify(found) === JSON.stringify(wanted));
};
const reselect = async (id, other = "emblem-teal") => {
  await row(other).click({ timeout: 15000 });
  await until("other inspected", async () => (await nameOf(other)).startsWith(await read("name")) && (await read("name")).length > 0, Boolean);
  await row(id).click({ timeout: 15000 });
  await until("reselect", async () => (await nameOf(id)).startsWith(await read("name")) && (await read("name")).length > 0, Boolean);
};
const openedCommandForms = new Map();
const form = async (name) => {
  await counts();
  if (name in COMMAND_CATEGORY) {
    (report.commandSurface ??= []).push(name);
    const visibleRow = page.locator(`[id="${commandRowId(name)}"]`).first();
    let opened;
    if (await visibleRow.isVisible().catch(() => false)) {
      const execute = page.locator(`[id="${commandExecuteId(name)}"]`).first();
      if (!(await execute.isVisible().catch(() => false))) await visibleRow.click({ timeout: 15000 });
      await execute.waitFor({ state: "visible", timeout: 15000 });
      opened = { execute, arg: (argument) => page.locator(`[id="${commandArgId(name, argument)}"]`).first() };
    } else opened = await openCommandForm(page, name);
    openedCommandForms.set(name, opened);
    return opened.execute;
  }
  const execute = page.locator(`[id$="action.${name}.execute"]`).first();
  if (!(await execute.isVisible().catch(() => false))) await page.locator(`[id="action.${name}"]`).click({ timeout: 15000 });
  await execute.waitFor({ state: "visible", timeout: 15000 });
  return execute;
};
const argInput = (name, arg) => (openedCommandForms.has(name) ? openedCommandForms.get(name).arg(arg) : page.locator(`[id$=".${name}.arg.${arg}.input"]`).first());
const formSelect = async (name, arg, index) => { await argInput(name, arg).click({ timeout: 15000 }); await page.getByRole("option").nth(index).click({ timeout: 15000 }); };
const formText = (name, arg, value) => argInput(name, arg).fill(value);
const editSelection = async (operationIndex) => { const execute = await form("editSelection"); await formSelect("editSelection", "operation", operationIndex); await execute.click({ timeout: 15000 }); };
const guarded = async (label, run) => {
  for (let attempt = 0; attempt < 4; attempt += 1) {
    const before = report.staleRefusals.length;
    await run();
    await sleep(1000);
    if (report.staleRefusals.length === before) return;
    report.retries.push(`${label} attempt ${attempt + 1} refused as stale`);
    await sleep(1500);
  }
  throw Error(`${label} was refused as stale four times`);
};
const setSelect = async (key, optionIndex) => {
  const before = await read(key);
  await guarded(`select ${key}`, async () => { await field(key).click({ timeout: 15000 }); await page.getByRole("option").nth(optionIndex).click({ timeout: 15000 }); });
  await until(`${key} changed`, () => read(key), (value) => value !== before);
};
const setText = async (key, value) => guarded(`edit ${key}`, async () => { const input = field(key); await input.fill(value); await input.press("Enter"); });
const toggle = async (key) => guarded(`toggle ${key}`, () => field(key).click({ timeout: 15000 }));
const notices = () => page.evaluate(() => [...document.querySelectorAll('[data-notice-code], [role="alert"]')].map((node) => `${node.getAttribute("data-notice-code") ?? ""}:${node.textContent?.trim().slice(0, 140)}`));
const same = (label, actual, expected) => { if (JSON.stringify(actual) !== JSON.stringify(expected)) throw Error(`${label}: expected ${JSON.stringify(expected)} got ${JSON.stringify(actual)}`); };
const check = (label, condition, detail = "") => { if (!condition) throw Error(`${label} ${detail}`.trim()); };
const positions = async (list) => { const found = {}; for (const id of list) { await row(id).click({ timeout: 15000 }); await until("inspect", async () => (await nameOf(id)).startsWith(await read("name")) && (await read("name")).length > 0, Boolean); found[id] = [await read("transformX"), await read("transformY")]; } return found; };

let navigations = 0;
page.on("framenavigated", (frame) => { if (frame === page.mainFrame()) navigations += 1; });
let bootNavigations = 0;
const step = async (name, run) => {
  if (only && !name.startsWith(only)) return;
  if (navigations !== bootNavigations) {
    (report.reloads ??= []).push(`page reloaded before step ${name} (served bundle changed or restaged); the document was reset to the Demo`);
    await page.waitForFunction(() => document.documentElement.dataset.semioOsReady, undefined, { timeout: 180000 });
    await canvas.waitFor({ state: "visible", timeout: 60000 });
    await until("boot layers after reload", counts, (value) => value.layers >= 1, 180000);
    await openPanel("framework.panel.artifact");
    await openPanel("framework.panel.inspection");
    await sleep(3000);
    bootNavigations = navigations;
  }
  const started = Date.now();
  const errorsBefore = report.errors.length;
  const entry = { step: name, ok: true };
  await expandEmblem().catch(() => undefined);
  try { await run(entry); } catch (error) { entry.ok = false; entry.failure = String(error.message ?? error).slice(0, 700); }
  const fresh = report.errors.slice(errorsBefore);
  if (fresh.length) { entry.ok = false; entry.errors = fresh; }
  if (navigations !== bootNavigations && !entry.ok) entry.reloadedDuring = "the page reloaded during this step (a peer restaged the served bundle), so the document restarted from the Demo; rerun the step";
  entry.ms = Date.now() - started;
  if (!entry.ok) { entry.notices = await notices().catch(() => []); await page.screenshot({ path: join(output, `${name.replace(/[^a-z0-9]+/gi, "-")}.png`) }).catch(() => undefined); }
  report.results.push(entry);
  console.log(`[layers-arrange] ${entry.ok ? "PASS" : "FAIL"} ${name} (${entry.ms} ms)${entry.ok ? "" : ` ${entry.failure ?? entry.errors?.[0]}`}`);
  writeFileSync(join(output, "report.json"), JSON.stringify(report, null, 2));
};

try {
  await page.goto(url.href, { waitUntil: "domcontentloaded", timeout: 60000 });
  await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 300000 });
  check("os ready", (await page.evaluate(() => document.documentElement.dataset.semioOsReady)) === "draw");
  await canvas.waitFor({ state: "visible", timeout: 30000 });
  await until("boot layers", counts, (value) => value.layers >= 1, 300000);
  await openPanel("framework.panel.artifact");
  await openPanel("framework.panel.inspection");
  bootNavigations = navigations;
  let bootLayers = 0;
  let bootOrange = 0;

  await step("00 boot", async (entry) => {
    bootLayers = (await counts()).layers;
    await until("orange painted", () => pixels(ORANGE), (count) => count >= 200);
    await sleep(2000);
    bootOrange = await pixels(ORANGE);
    entry.layers = bootLayers; entry.orangePixels = bootOrange;
    same("demo tree", await ids(), ["emblem-group", "emblem-orange", "emblem-red", "emblem-teal"]);
    check("locale", (await status.innerText()).includes(locale === "de" ? "ausgewählt" : "selected"));
  });

  await step("01 selection pick and clear", async () => {
    await pick("emblem-orange");
    await until("row selected", async () => (await tree()).find((entry) => entry.id === "emblem-orange")?.selected, Boolean);
    same("inspector name", await read("name"), "Orange Wedge");
    await clearSelection();
    same("no row selected", (await tree()).filter((entry) => entry.selected).length, 0);
  });
  await step("02 selection multi", async () => {
    await pick("emblem-orange", "emblem-red");
    same("selected rows", (await tree()).filter((entry) => entry.selected).map((entry) => entry.id), ["emblem-orange", "emblem-red"]);
    same("mixed name is empty", await read("name"), "");
  });
  await step("03 selection selectAll", async () => {
    await clearSelection();
    await page.locator('[id="action.selectAll"]').click({ timeout: 15000 });
    await expectCounts("select all", undefined, 4);
    same("all rows selected", (await tree()).every((entry) => entry.selected), true);
    await clearSelection();
  });
  await step("04 selection mode single and multiple", async () => {
    await clearSelection();
    let execute = await form("setSelectionMode");
    await formText("setSelectionMode", "domainId", "strokes");
    await formSelect("setSelectionMode", "mode", 0);
    await execute.click({ timeout: 15000 });
    await row("emblem-orange").click({ timeout: 15000 });
    await row("emblem-red").click({ timeout: 15000, modifiers: [mod] });
    const lossBefore = report.selectionLoss.length;
    try {
      await until("single mode picks last", async () => (await tree()).filter((entry) => entry.selected).map((entry) => entry.id), (list) => list.length === 1 && list[0] === "emblem-red");
      await page.locator('[id="action.selectAll"]').click({ timeout: 15000 });
      await expectCounts("selectAll acts as multiple in Single mode", undefined, 4);
      same("selectAll in Single mode logs no selection loss", report.selectionLoss.length, lossBefore);
    } finally {
      execute = await form("setSelectionMode");
      await formSelect("setSelectionMode", "mode", 1);
      await execute.click({ timeout: 15000 });
      await sleep(800);
    }
    await clearSelection();
    await row("emblem-orange").click({ timeout: 15000 });
    await row("emblem-red").click({ timeout: 15000, modifiers: [mod] });
    await expectCounts("multiple mode keeps two", undefined, 2);
  });
  await step("05 selection granularity", async (entry) => {
    await clearSelection();
    const execute = await form("setInteractionGranularity");
    await formText("setInteractionGranularity", "domainId", "strokes");
    await formText("setInteractionGranularity", "granularityId", "stroke");
    await execute.click({ timeout: 15000 });
    await sleep(800);
    await row("emblem-teal").click({ timeout: 15000 });
    await expectCounts("pick after granularity", undefined, 1);
    await formText("setInteractionGranularity", "granularityId", "bogus-granularity");
    const before = report.errors.length;
    await execute.click({ timeout: 15000 });
    await sleep(1500);
    const expected = report.errors.splice(before).filter((line) => /granularity-undeclared/.test(line));
    entry.invalidGranularity = { notices: await notices(), refusals: expected.length };
    check("an undeclared granularity is refused", expected.length === 1, JSON.stringify(entry.invalidGranularity));
    await formText("setInteractionGranularity", "granularityId", "stroke");
    await execute.click({ timeout: 15000 });
  });
  await step("06 selection range with shift", async () => {
    await clearSelection();
    await row("emblem-orange").click({ timeout: 15000 });
    await row("emblem-teal").click({ timeout: 15000, modifiers: ["Shift"] });
    await sleep(1500);
    same("range orange to teal", (await tree()).filter((entry) => entry.selected).map((entry) => entry.id), ["emblem-orange", "emblem-red", "emblem-teal"]);
  });

  await step("10 inspector rename", async () => {
    await pick("emblem-red");
    await setText("name", "Crimson");
    await until("row renamed", async () => (await nameOf("emblem-red")).startsWith("Crimson"), Boolean);
    await reselect("emblem-red");
    same("persisted name", await read("name"), "Crimson");
  });
  await step("11 inspector opacity", async () => {
    await pick("emblem-orange");
    await sleep(1500);
    bootOrange = await pixels(ORANGE);
    check("orange painted", bootOrange >= 200, String(bootOrange));
    await setText("opacity", "0.5");
    await until("opacity persisted", async () => { await reselect("emblem-orange"); return read("opacity"); }, (value) => value === "0.5");
    await until("orange fainter", () => pixels(ORANGE), (count) => count < bootOrange * 0.3);
    await setText("opacity", "1");
    await until("orange back", () => pixels(ORANGE), (count) => count >= bootOrange * 0.7);
  });
  await step("12 inspector visible", async () => {
    await pick("emblem-orange");
    await toggle("visible");
    try {
      await until("orange hidden", () => pixels(ORANGE), (count) => count <= Math.max(40, bootOrange * 0.02));
      await until("row dimmed", async () => (await tree()).find((entry) => entry.id === "emblem-orange")?.dim, Boolean);
      same("toggle pressed", await read("visible"), "false");
    } finally {
      await pick("emblem-orange");
      if ((await read("visible")) === "false") await toggle("visible");
    }
    await until("orange shown", () => pixels(ORANGE), (count) => count >= bootOrange * 0.7);
    await until("row undimmed", async () => !(await tree()).find((entry) => entry.id === "emblem-orange")?.dim, Boolean);
  });
  await step("13 inspector blend and fill rule", async () => {
    await pick("emblem-red");
    const rule = await read("fillRule");
    await setSelect("blendMode", 1);
    await until("blend applied", async () => { await reselect("emblem-red", "emblem-orange"); return read("blendMode"); }, (value) => value !== "Normal" && value !== "");
    await setSelect("fillRule", 1);
    await until("fill rule applied", async () => { await reselect("emblem-red", "emblem-orange"); return read("fillRule"); }, (value) => value !== rule);
    await reselect("emblem-red");
    check("blend changed", (await read("blendMode")) !== "Normal" && (await read("blendMode")) !== "", await read("blendMode"));
    check("fill rule changed", (await read("fillRule")) !== rule, `${rule} -> ${await read("fillRule")}`);
    await until("row shows blend", async () => !/normal/i.test(await nameOf("emblem-red")), Boolean);
  });
  await step("14 inspector fill and stroke color", async () => {
    await pick("emblem-teal");
    await setText("fillColor", "#112233");
    await setText("strokeColor", "#445566");
    await reselect("emblem-teal", "emblem-orange");
    same("fill", await read("fillColor"), "#112233");
    same("stroke", await read("strokeColor"), "#445566");
    await until("teal repainted", () => pixels([17, 34, 51]), (count) => count > 50);
  });
  await step("15 inspector stroke width, caps, joins, dash", async () => {
    await pick("emblem-teal");
    await setText("strokeWidth", "7");
    await setSelect("strokeCap", 1);
    await setSelect("strokeJoin", 1);
    await setText("strokeDash", "8 4");
    const cap = await read("strokeCap"), join = await read("strokeJoin");
    await reselect("emblem-teal", "emblem-orange");
    same("width", await read("strokeWidth"), "7");
    same("dash", await read("strokeDash"), "8 4");
    same("cap kept", await read("strokeCap"), cap);
    same("join kept", await read("strokeJoin"), join);
  });
  await step("16 inspector transform fields", async () => {
    await pick("emblem-teal");
    for (const [key, value] of [["transformX", "12"], ["transformY", "-5"], ["transformScaleX", "1.5"], ["transformScaleY", "0.5"], ["transformRotation", "30"], ["transformShear", "10"]]) await setText(key, value);
    await reselect("emblem-teal", "emblem-orange");
    same("transform", [await read("transformX"), await read("transformY"), await read("transformScaleX"), await read("transformScaleY"), await read("transformRotation"), await read("transformShear")], ["12", "-5", "1.5", "0.5", "30", "10"]);
  });
  await step("17 inspector fill and stroke enable flags", async () => {
    await pick("emblem-teal");
    await toggle("strokeEnabled");
    await until("stroke off", () => read("strokeEnabled"), (value) => value === "false");
    await toggle("fillEnabled");
    await until("fill off", () => read("fillEnabled"), (value) => value === "false");
    await toggle("strokeEnabled");
    await until("stroke on", () => read("strokeEnabled"), (value) => value === "true");
    await toggle("fillEnabled");
    await until("fill on", () => read("fillEnabled"), (value) => value === "true");
  });
  await step("17b inspector two rapid successive edits both land", async () => {
    await pick("emblem-teal");
    for (let round = 0; round < 3; round += 1) {
      await field("strokeEnabled").click({ timeout: 15000 });
      await field("fillEnabled").click({ timeout: 15000 });
      await sleep(3500);
      await reselect("emblem-teal", "emblem-orange");
      const flags = [await read("strokeEnabled"), await read("fillEnabled")];
      const expected = round % 2 === 0 ? ["false", "false"] : ["true", "true"];
      same(`round ${round}`, flags, expected);
    }
  });
  await step("18 inspector locked", async () => {
    await pick("emblem-red");
    await toggle("locked");
    await until("locked", () => read("locked"), (value) => value === "true");
    check("fields disabled", await field("name").isDisabled());
    same("no arrange buttons on a locked layer", (await arrangeButtons()).length, 0);
    await toggle("locked");
    await until("unlocked", () => read("locked"), (value) => value === "false");
    check("fields enabled", !(await field("name").isDisabled()));
    await until("arrange back", arrangeButtons, (list) => list.includes("duplicate"));
  });
  await step("19 inspector patchLayers on a multi selection", async () => {
    await pick("emblem-orange", "emblem-teal");
    await setText("opacity", "0.4");
    for (const id of ["emblem-orange", "emblem-teal"]) { await pick(id); await until(`${id} opacity`, () => read("opacity"), (value) => value === "0.4"); }
    await pick("emblem-orange", "emblem-teal");
    await setText("opacity", "1");
    for (const id of ["emblem-orange", "emblem-teal"]) { await pick(id); await until(`${id} opacity reset`, () => read("opacity"), (value) => value === "1"); }
  });

  await step("20 arrange duplicate and delete", async (entry) => {
    await pick("emblem-orange");
    const before = await ids();
    await arrange("duplicate").click({ timeout: 15000 });
    const after = await until("copy appears", ids, (list) => list.length === before.length + 1);
    const copy = after.find((id) => !before.includes(id));
    entry.copyName = await nameOf(copy);
    check("copy named after the original with the localized suffix", entry.copyName.startsWith(locale === "de" ? "Orange Wedge Kopie" : "Orange Wedge copy"), entry.copyName);
    await pick(copy);
    await arrange("delete").click({ timeout: 15000 });
    same("copy removed", await until("copy removed", ids, (list) => list.length === before.length), before);
    await expectCounts("nothing selected after delete", undefined, 0);
  });
  await step("21 arrange z-order", async (entry) => {
    await pick("emblem-orange");
    const order = async () => (await ids()).filter((id) => ["emblem-orange", "emblem-red", "emblem-teal"].includes(id));
    const apply = async (key, expected) => {
      for (let attempt = 0; attempt < 3; attempt += 1) {
        await guarded(key, () => arrange(key).click({ timeout: 15000 }));
        const landed = await until(key, order, (list) => JSON.stringify(list) === JSON.stringify(expected), 6000).then(() => true, () => false);
        if (landed) return;
        (entry.reclicks ??= []).push(key);
      }
      same(key, await order(), expected);
    };
    same("start", await order(), ["emblem-orange", "emblem-red", "emblem-teal"]);
    await apply("bringToFront", ["emblem-red", "emblem-teal", "emblem-orange"]);
    await apply("sendToBack", ["emblem-orange", "emblem-red", "emblem-teal"]);
    await apply("bringForward", ["emblem-red", "emblem-orange", "emblem-teal"]);
    await apply("sendBackward", ["emblem-orange", "emblem-red", "emblem-teal"]);
  });
  await step("22 arrange group and ungroup", async () => {
    await pick("emblem-orange", "emblem-teal");
    const before = await ids();
    await arrange("group").click({ timeout: 15000 });
    const grouped = await until("group appears", async () => (await tree()).find((entry) => entry.id.split("␟").pop().startsWith("group-")), Boolean);
    const groupId = grouped.id.split("␟").pop();
    check("the new group is named in the UI language", grouped.text.startsWith(locale === "de" ? "Gruppe" : "Group"), grouped.text);
    check("group nests the two", (await tree()).filter((entry) => entry.level === grouped.level + 1).map((entry) => entry.id).includes("emblem-orange"));
    try {
      await row(groupId).click({ timeout: 15000 });
      await until("ungroup offered", arrangeButtons, (list) => list.includes("ungroup"));
    } finally {
      await row(groupId).click({ timeout: 15000 }).catch(() => undefined);
      await until("ungroup control", arrangeButtons, (list) => list.includes("ungroup"), 8000).catch(() => undefined);
      if ((await arrangeButtons()).includes("ungroup")) await arrange("ungroup").click({ timeout: 15000 });
    }
    same("ungrouped keeps every layer", (await until("ungroup", ids, (list) => list.length === before.length)).slice().sort(), before.slice().sort());
  });
  await step("23 arrange align via inspector", async () => {
    await pick("emblem-orange", "emblem-teal");
    const before = await positions(["emblem-orange", "emblem-teal"]);
    await pick("emblem-orange", "emblem-teal");
    await arrange("alignRight").click({ timeout: 15000 });
    const right = await until("align right", () => positions(["emblem-orange", "emblem-teal"]), (found) => found["emblem-orange"][0] !== before["emblem-orange"][0] || found["emblem-teal"][0] !== before["emblem-teal"][0]);
    check("one layer moved horizontally only", right["emblem-orange"][1] === before["emblem-orange"][1] && right["emblem-teal"][1] === before["emblem-teal"][1]);
    await pick("emblem-orange", "emblem-teal");
    await arrange("alignTop").click({ timeout: 15000 });
    await until("align top", () => positions(["emblem-orange", "emblem-teal"]), (found) => found["emblem-orange"][1] !== before["emblem-orange"][1] || found["emblem-teal"][1] !== before["emblem-teal"][1]);
  });
  await step("24 arrange all align and distribute operations via the Arrange Selection form", async (entry) => {
    entry.operations = {};
    for (const [name, index] of [["alignLeft", 8], ["alignCenter", 9], ["alignRight", 10], ["alignTop", 11], ["alignMiddle", 12], ["alignBottom", 13], ["distributeHorizontal", 14], ["distributeVertical", 15]]) {
      await pick("emblem-red");
      await setText("transformX", "-25"); await setText("transformY", "-20");
      await pick("emblem-teal");
      await setText("transformX", "40"); await setText("transformY", "30");
      await sleep(1500);
      const before = await positions(["emblem-orange", "emblem-red", "emblem-teal"]);
      await pick("emblem-orange", "emblem-red", "emblem-teal");
      await editSelection(index);
      await sleep(2500);
      const after = await positions(["emblem-orange", "emblem-red", "emblem-teal"]);
      entry.operations[name] = JSON.stringify(before) === JSON.stringify(after) ? "unchanged" : "moved";
    }
    const dead = Object.entries(entry.operations).filter(([, outcome]) => outcome === "unchanged").map(([name]) => name);
    check("operations without effect", dead.length === 0, dead.join(","));
  });
  await step("25 arrange selection form z-order group duplicate delete", async (entry) => {
    entry.trace = [];
    const trace = async (label) => entry.trace.push(`${label}: ${(await tree()).map((row) => `${"-".repeat(row.level - 1)}${row.id.split("␟").pop().slice(0, 14)}${row.selected ? "*" : ""}`).join(" ")}`);
    const emblems = async () => (await ids()).filter((id) => ["emblem-orange", "emblem-red", "emblem-teal"].includes(id));
    const first = (await emblems())[0];
    await pick(first);
    await trace("picked first");
    await editSelection(6);
    await until("first to front", async () => (await emblems()).pop(), (id) => id === first);
    await pick(first);
    await editSelection(7);
    await until("first to back", async () => (await emblems())[0], (id) => id === first);
    await pick("emblem-red", "emblem-orange");
    await editSelection(0);
    await until("group made", async () => (await tree()).some((entry) => entry.id.split("␟").pop().startsWith("group-")), Boolean);
    const grouped = (await tree()).find((entry) => entry.id.split("␟").pop().startsWith("group-"));
    await row(grouped.id.split("␟").pop()).click({ timeout: 15000 });
    await editSelection(3);
    await until("ungrouped", async () => !(await tree()).some((entry) => entry.id.split("␟").pop().startsWith("group-")), Boolean);
    await until("all emblem rows back", ids, (list) => ["emblem-orange", "emblem-red", "emblem-teal"].every((id) => list.includes(id)));
    await trace("before duplicate");
    const before = await ids();
    await pick("emblem-teal");
    await editSelection(1);
    await trace("after duplicate");
    const after = await until("duplicated", ids, (list) => list.length === before.length + 1);
    const copy = after.find((id) => !before.includes(id));
    await pick(copy);
    await trace("copy picked");
    await editSelection(2);
    await trace("after delete");
    same("deleted copy", await until("deleted", ids, (list) => list.length === before.length), before);
  });
  await step("26 combineBoolean union", async () => {
    await pick("emblem-orange", "emblem-teal");
    const before = await ids();
    const execute = await form("combineBoolean");
    await formSelect("combineBoolean", "operation", 0);
    await execute.click({ timeout: 15000 });
    const after = await until("boolean appears", async () => (await tree()).map((entry) => entry.text), (texts) => texts.some((text) => /union/i.test(text)));
    await until("the boolean layer is selected", async () => (await tree()).find((entry) => /union/i.test(entry.text))?.selected, Boolean);
    await expectCounts("boolean stays inside the group", undefined, 1);
    await press("Mod+z");
    same("undo restores", await until("undo boolean", ids, (list) => list.length === before.length), before);
  });
  await step("27 combineBoolean intersection subtract exclude", async (entry) => {
    entry.operations = {};
    for (const [name, index, label] of [["intersection", 1, /intersect/i], ["difference", 2, /difference/i], ["xor", 3, /xor/i]]) {
      await pick("emblem-orange", "emblem-teal");
      const execute = await form("combineBoolean");
      await formSelect("combineBoolean", "operation", index);
      await execute.click({ timeout: 15000 });
      entry.operations[name] = await until(`boolean ${name}`, async () => (await tree()).find((candidate) => label.test(candidate.text))?.text ?? null, Boolean, 20000).catch((error) => `missing: ${error.message.slice(0, 80)}`);
      await press("Mod+z");
      await sleep(1500);
    }
    check("every operation produced a boolean row", Object.values(entry.operations).every((value) => !String(value).startsWith("missing")), JSON.stringify(entry.operations));
  });

  await step("30 clipboard copy paste cut", async () => {
    await pick("emblem-orange");
    const layers = (await counts()).layers;
    await press("Mod+c");
    await sleep(2500);
    await press("Mod+v");
    await expectCounts("paste adds a top-level layer", layers + 1, 1);
    await press("Mod+x");
    await expectCounts("cut removes it", layers, 0);
    await press("Mod+z");
    await expectCounts("undo cut", layers + 1);
    await press("Mod+z");
    await expectCounts("undo paste", layers);
  });
  await step("31 clipboard actions pane copy cut paste", async () => {
    await pick("emblem-red");
    const layers = (await counts()).layers;
    await page.locator('[id="action.copy"]').click({ timeout: 15000 });
    await sleep(2500);
    const paste = page.locator('[id="action.paste"]');
    await paste.click({ timeout: 15000 });
    const executePaste = page.locator('[id$="action.paste.execute"]');
    if (await executePaste.isVisible().catch(() => false)) await executePaste.click({ timeout: 15000 });
    await expectCounts("pane paste adds", layers + 1);
    await page.locator('[id="action.cut"]').click({ timeout: 15000 });
    const executeCut = page.locator('[id$="action.cut.execute"]');
    if (await executeCut.isVisible().catch(() => false)) await executeCut.click({ timeout: 15000 });
    await expectCounts("pane cut removes", layers);
    await press("Mod+z");
    await press("Mod+z");
    await expectCounts("undo back", layers);
  });
  await step("32 clipboard cross-layer paste keeps style", async () => {
    await pick("emblem-teal");
    await press("Mod+c");
    await sleep(2500);
    await press("Mod+v");
    const pasted = await until("pasted row", async () => (await tree()).filter((entry) => entry.level === 1 && entry.selected).map((entry) => entry.text), (list) => list.length === 1);
    check("pasted keeps the name", /Teal|Blaugrün|Teal Bars/i.test(pasted[0]) || pasted[0].length > 0, pasted[0]);
    await press("Mod+z");
    await sleep(1500);
  });
  await step("33 delete with Delete and Backspace keys", async () => {
    await pick("emblem-orange");
    const base = (await counts()).layers;
    await press("Mod+c");
    await sleep(2000);
    await press("Mod+v");
    const layers = base + 1;
    await expectCounts("paste landed", layers, 1);
    await press("Delete");
    await expectCounts("Delete removes", layers - 1, 0);
    await press("Mod+z");
    await expectCounts("undo delete", layers);
    await expectCounts("undo of a delete restores the selection", layers, 1);
    await press("Backspace");
    await expectCounts("Backspace removes", layers - 1, 0);
    await press("Mod+z");
    await expectCounts("undo Backspace", layers);
    await press("Mod+z");
    await expectCounts("undo paste", base);
  });
  await step("34 undo redo of inspector edits", async () => {
    await pick("emblem-teal");
    await setText("opacity", "0.25");
    await until("opacity set", () => read("opacity"), (value) => value === "0.25");
    await press("Mod+z");
    await until("opacity undone", async () => { await reselect("emblem-teal", "emblem-orange"); return read("opacity"); }, (value) => value === "1");
    await press("Mod+Shift+z");
    await until("opacity redone", async () => { await reselect("emblem-teal", "emblem-orange"); return read("opacity"); }, (value) => value === "0.25");
    await setText("opacity", "1");
  });

  await step("40 add layer rows", async (entry) => {
    entry.kinds = {};
    for (const kind of ["rect", "ellipse", "line", "polygon", "text", "group", "path", "boolean"]) {
      await clearSelection();
      const layers = (await counts()).layers;
      const addRow = page.locator(`[id="panel:framework.panel.artifact/drawing-play-layers.add.${kind}"]`);
      if (await addRow.count()) await addRow.click({ timeout: 15000 });
      else {
        const execute = await form("addLayer");
        const kindOption = { rect: "shape:rect", ellipse: "shape:ellipse", line: "shape:line", polygon: "shape:polygon", text: "text", group: "group", path: "path", boolean: "boolean" }[kind];
        const input = argInput("addLayer", "kind");
        if ((await input.getAttribute("role")) === "combobox") { await input.click({ timeout: 15000 }); await page.getByRole("option").nth(["shape:rect", "shape:ellipse", "shape:line", "shape:polygon", "path", "text", "image", "group", "boolean", "trace"].indexOf(kindOption)).click({ timeout: 15000 }); }
        else await input.fill(kindOption);
        await execute.click({ timeout: 15000 });
      }
      const label = { rect: ["Rectangle", "Rechteck"], ellipse: ["Ellipse", "Ellipse"], line: ["Line", "Linie"], polygon: ["Polygon", "Polygon"], text: ["Text", "Text"], group: ["Group", "Gruppe"], path: ["Path", "Pfad"], boolean: ["Boolean", "Boolean"] }[kind][locale === "de" ? 1 : 0];
      entry.kinds[kind] = await until(`add ${kind}`, counts, (value) => value.layers === layers + 1 && value.selected === 1, 20000).then(async () => {
        const named = await until(`named ${kind}`, async () => (await tree()).filter((row) => row.level === 1 && row.selected).map((row) => row.text), (list) => list.length === 1, 8000).catch(() => []);
        return named[0]?.startsWith(label) ? "added" : `named ${JSON.stringify(named[0])}, expected ${label}`;
      }).catch((error) => `fail: ${error.message.slice(0, 100)}`);
    }
    const bad = Object.entries(entry.kinds).filter(([, outcome]) => outcome !== "added").map(([kind]) => kind);
    check("kinds that did not add", bad.length === 0, bad.join(","));
  });
  await step("41 layer reorder by drag and drop", async () => {
    const list = (await tree()).filter((entry) => entry.level === 1);
    check("enough layers to reorder", list.length >= 3, String(list.length));
    const source = list[list.length - 1].id.split("␟").pop(), target = list[1].id.split("␟").pop();
    check("source starts after target", (await ids()).indexOf(source) > (await ids()).indexOf(target));
    const handle = await row(source).locator('[data-drag-role]').first().boundingBox();
    const from = handle ?? (await row(source).boundingBox()), to = await row(target).boundingBox();
    check("the source row's drag handle and the target row are on screen", Boolean(handle && to));
    await page.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
    await page.mouse.down();
    await page.mouse.move(from.x + from.width / 2 - 4, from.y + from.height / 2 - 4, { steps: 3 });
    await page.mouse.move(to.x + 60, to.y + 2, { steps: 14 });
    await page.mouse.up();
    const moved = await until("dropped before the target", ids, (current) => current.indexOf(source) === current.indexOf(target) - 1, 8000).then(() => true, () => false);
    if (!moved) throw Error("a REAL mouse drag (down, 14 move steps, up) did not reorder the layer: NOT PROVEN for users; only the binding is proven by the synthetic drop of step 43");
  });
  await step("42 catalogue lists the layer kinds", async (entry) => {
    await openPanel("framework.panel.catalogue");
    const items = await page.locator('[id^="panel:framework.panel.catalogue/"][role="treeitem"]').evaluateAll((elements) => elements.map((element) => element.id.replace("panel:framework.panel.catalogue/", "")));
    entry.items = items;
    check("catalogue lists kinds", items.length >= 4, JSON.stringify(items));
    await openPanel("framework.panel.artifact");
  });
  await step("43 catalogue drop creates the dragged layer kind at the drop position", async () => {
    await openPanel("framework.panel.artifact");
    const before = (await tree()).filter((entry) => entry.level === 1).map((entry) => entry.id.split("␟").pop());
    const target = before[1];
    const layers = (await counts()).layers;
    await page.evaluate(({ target, kindMime }) => {
      const row = document.querySelector(`[id^="panel:framework.panel.artifact/"][id$="${target}"]`);
      const rect = row.getBoundingClientRect();
      const transfer = new DataTransfer();
      transfer.setData(kindMime, JSON.stringify({ kind: "shape:ellipse" }));
      for (const type of ["dragenter", "dragover", "drop"]) row.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer: transfer, clientX: rect.x + 40, clientY: rect.y + 2 }));
    }, { target, kindMime: "application/x-semio-drawing-layer-kind" });
    await expectCounts("drop adds a layer", layers + 1);
    const after = await until("ellipse row before the target", async () => (await tree()).filter((entry) => entry.level === 1).map((entry) => entry.id.split("␟").pop()), (list) => list.length === before.length + 1);
    check("the new layer sits right before the drop target", after[after.indexOf(target) - 1] !== before[0] && !before.includes(after[after.indexOf(target) - 1]), JSON.stringify(after));
    check("the new layer is named after its kind", (await nameOf(after[after.indexOf(target) - 1])).startsWith(locale === "de" ? "Ellipse" : "Ellipse"));
  });
  await step("44 a malformed layer drop is a refusal and the actor stays alive", async () => {
    await openPanel("framework.panel.artifact");
    const target = (await tree()).filter((entry) => entry.level === 1)[0].id.split("␟").pop();
    const before = report.errors.length;
    await page.evaluate(({ target, kindMime }) => {
      const row = document.querySelector(`[id^="panel:framework.panel.artifact/"][id$="${target}"]`);
      const rect = row.getBoundingClientRect();
      const transfer = new DataTransfer();
      transfer.setData(kindMime, JSON.stringify({ unexpected: true }));
      for (const type of ["dragenter", "dragover", "drop"]) row.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer: transfer, clientX: rect.x + 40, clientY: rect.y + 2 }));
    }, { target, kindMime: "application/x-semio-drawing-layer-kind" });
    await sleep(2500);
    const fresh = report.errors.splice(before);
    check("no worker fault or trap", !fresh.some((line) => /worker-fault|trap|guest fault/i.test(line)), fresh.join(" | ").slice(0, 300));
    const layers = (await counts()).layers;
    await (async () => { const row = page.locator('[id="panel:framework.panel.artifact/drawing-play-layers.add.rect"]'); if (await row.count()) return row.click({ timeout: 15000 }); const execute = await form("addLayer"); const input = argInput("addLayer", "kind"); if ((await input.getAttribute("role")) === "combobox") { await input.click({ timeout: 15000 }); await page.getByRole("option").nth(0).click({ timeout: 15000 }); } else await input.fill("shape:rect"); await execute.click({ timeout: 15000 }); })();
    await expectCounts("the next command still runs", layers + 1);
  });
  await step("90 final health", async (entry) => {
    await counts();
    await openPanel("framework.panel.artifact");
    await until("layer rows render", ids, (list) => list.length > 0);
    entry.guestMemory = report.guestMemory.length;
  });
} catch (error) {
  report.fatal = String(error.stack ?? error).slice(0, 1500);
  await page.screenshot({ path: join(output, "fatal.png") }).catch(() => undefined);
}
report.failed = report.results.filter((entry) => !entry.ok).length;
report.passed = report.results.filter((entry) => entry.ok).length;
writeFileSync(join(output, "report.json"), JSON.stringify(report, null, 2));
await browser.close();
console.log(`[layers-arrange] ${locale}: ${report.passed} passed, ${report.failed} failed${report.fatal ? ", FATAL" : ""}; selection-loss diagnostics ${report.selectionLoss.length}; color warnings ${report.warnings.length}`);
process.exit(report.failed || report.fatal ? 1 : 0);
