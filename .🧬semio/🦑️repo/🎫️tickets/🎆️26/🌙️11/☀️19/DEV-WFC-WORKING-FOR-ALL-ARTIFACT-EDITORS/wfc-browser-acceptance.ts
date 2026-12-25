/** 🀄️ Data-driven browser acceptance of interactive solving in the five WFC editors; every verdict is decided by `./wfc-browser-witness.ts`. */
import { appendFileSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createHash } from "node:crypto";
import type { Response } from "playwright";
import { fileURLToPath } from "node:url";
import type { TimeTravelScenarioV1 } from "@semio-tech/framework-time-travel-ts/testing/scenario";
import { page, renderer, mod, currentLocale, cancelled, OUT, stamp, expectedReloads, setExpectedReloads, setProbeReloadAt } from "@semio-tech/framework-time-travel-ts/testing/state";
import { verdict } from "@semio-tech/framework-time-travel-ts/testing/report";
import { waitUntil, sleep } from "@semio-tech/framework-time-travel-ts/testing/page";
import { openHistory } from "@semio-tech/framework-time-travel-ts/testing/history";
import { attachFolder } from "@semio-tech/framework-time-travel-ts/testing/history-session";
import { closePanels, openTab, resolveDomId, waitForBoot } from "@semio-tech/framework-time-travel-ts/testing/chrome";
import { productLabelCataloguesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🏷️catalogues/🟦️.ts";
import { resolveLabelV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🏷️labels/🟦️.ts";
import { click, clickCommandRow, clickUncovered, fillStagedArgument, submitStagedVerb, unfoldActionsRail, readShell, witness } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🟦️.ts";
import * as w from "./wfc-browser-witness.ts";
import * as g from "./wfc-browser-geometry.ts";
import { readSlotRows, SlotWitness, slotWindowKey } from "../../../🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END/wfc-graph-slot-witness.ts";
import { importNoticeOutcome } from "../../../🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END/wfc-browser-scenario.ts";

type Window = { window: string; surface: string; read: "canvas" | "selection"; id: string; needsSolve: boolean };
type Inspector = { root: string; keys: { state: string; count: string; entropy: string }; states: Partial<Record<w.SlotState, w.Text>>; pin: string; toggle: string; release: string; keep: string; collapse: string; pinnedSummary: string; pinLabel: w.Text };
type GraphStatus = w.LineWords & { line: string; states: w.Text[]; decided: w.Text; contradiction: w.Text };
type Layout = { kind: "pixels" | "grid" | "fit" | "volume" | "orbit"; size: string; constants: Record<string, { file: string; pattern: string }> };
type Variant = { problemFiles: { formats: string[]; sameProblem: string[]; refused: OpenedFile; broken: OpenedFile }; variant: string; port: number; editor: string; preview: number; views: Window[]; heading: w.Text; multi: w.Text; inspector: Inspector; examples: { directory: string; ids: string[] }; handExample: string; contradictionExample: string; author: string; graph: boolean; graphStatus: GraphStatus | null; pinnedTree: boolean; layout: Layout; marquee: "rectangle" | "surface" | null; keyboard: { family: "grid" | "graph"; mask: boolean; depth: boolean }; drag: { select: string; lasso: string } | null; keep: { kind: "command"; verb: string } | { kind: "row"; key: string }; history: w.Form; authorForms: w.Form[]; workload: { action: string; axes: string[]; floor: number }; tree: string; missing: w.Refusal; excludedNotice: w.Refusal; selectionLimit: { cells: number; code: string } | null; backtrackLimit: { example: string; forms: w.Form[]; kept: string[]; total: number; words: w.Text } | null; unavailable: w.Text; mirror: w.Mirror | null; legend: w.Text | null; names: boolean; measure: { slots: number | null; archive: boolean } | null };
type Chords = { collapse: string; keep: string; release: string; all: string; mask: string; deeper: string; shallower: string; unboundOnGrids: string[]; grid: Record<"first" | "move" | "extend" | "pin" | "delete" | "backspace", string>; graph: Record<"pin" | "neighbours" | "connected", string> };
type Cases = { chords: Chords; schema: string; timeoutMs: number; pauseHoldMs: number; maxSteps: number; steps: number[]; measure: { edges: number[]; steps: number; cancelMs: number; timeoutMs: number }; panels: { artifact: string; inspection: string; toolRun: string; history: string }; runStates: Record<string, w.Text>; variants: Variant[] };
type OpenedFile = w.FileRefusal & { name: string; payload: string };
type Modifiers = ("Shift" | "Control" | "Meta")[];

const cases = JSON.parse(readFileSync(new URL("./wfc-browser-cases.json", import.meta.url), "utf8")) as Cases;
const workspace = fileURLToPath(new URL("../../../../../../../", import.meta.url));
const locale = () => currentLocale as w.Locale;
const hash = (value: string) => createHash("sha256").update(value).digest("hex");
const fill = (template: string, key: string) => template.replace("{key}", key).replace("{tile}", key);

const surface = (view: Window) => page.locator('[data-surface-id="window:' + view.window + '"]:visible, [data-surface-id="' + view.surface + '"]:visible').first();

async function activate(view: Window): Promise<boolean> {
  const selector = '[data-slot="mode-dock-tab"][data-window-id^="' + view.window + '"]';
  const active = page.locator(selector + '[data-active="true"]');
  if (await active.count() === 0 && await clickUncovered(page, selector + ' [role="tab"]') !== "ok") return false;
  return (await waitUntil(() => active.count(), count => count > 0, 10000, 100)).ok;
}

/** 👁️ What a window visibly holds: the selected ids of a hosted scene or graph, else a digest of its drawn pixels. */
async function look(view: Window): Promise<string[] | string | null> {
  if (!(await activate(view))) return null;
  await page.mouse.move(0, 0);
  let previous = "";
  const stable = await waitUntil(async () => {
    const value = await surface(view).evaluate((element, read) => {
      const holder = (name: string) => element.getAttribute(name) ?? element.querySelector("[" + name + "]")?.getAttribute(name) ?? null;
      if (read === "selection") return holder("data-selection-json");
      const canvas = element instanceof HTMLCanvasElement ? element : [...element.querySelectorAll("canvas")].find(node => node.width > 0 && node.getBoundingClientRect().width > 0);
      return canvas ? canvas.toDataURL() : null;
    }, view.read).catch(() => null);
    const same = value !== null && value === previous;
    previous = value ?? "";
    return same ? value : null;
  }, value => value !== null, 8000, 150);
  if (!stable.ok) return null;
  return view.read === "selection" ? ((JSON.parse(stable.value!) as { selectedIds?: string[] }).selectedIds ?? []) : hash(stable.value!);
}

/** 🖼️ The visible content of the preview window, independent of its selection. */
async function picture(variant: Variant): Promise<string | null> {
  const view = variant.views[variant.preview]!;
  if (view.read === "canvas") return (await look(view)) as string | null;
  if (!(await activate(view))) return null;
  const drawn = await surface(view).evaluate(element => ["data-instances-json", "data-meshes-json", "data-status-json"].map(name => element.getAttribute(name) ?? element.querySelector("[" + name + "]")?.getAttribute(name) ?? "").join("")).catch(() => "");
  return drawn === "" ? null : hash(drawn);
}

async function panel(id: string): Promise<boolean> {
  const root = page.locator('[data-slot="panel"][id="framework.panelTab.' + id + '"]').first();
  if (!(await root.isVisible().catch(() => false))) await openTab(id);
  return (await waitUntil(() => root.isVisible().catch(() => false), visible => visible, 8000, 100)).ok;
}

/** 🌳️ Every treeitem of one panel with its visible label, described value and selection, after unfolding it by keyboard. */
async function rows(id: string): Promise<w.Row[]> {
  if (!(await panel(id))) return [];
  const items = page.locator('[data-slot="panel"][id="framework.panelTab.' + id + '"] [role="treeitem"]');
  for (let turn = 0; turn < 24 && !cancelled.aborted; turn += 1) {
    const closed = items.and(page.locator('[aria-expanded="false"]')).first();
    if (!(await closed.count())) break;
    await closed.focus();
    await closed.press("ArrowRight");
  }
  return items.evaluateAll(nodes => nodes.map(node => {
    const label = node.querySelector('[data-slot="tree-label"]');
    const name = (label?.textContent ?? "").trim();
    const described = (label?.getAttribute("aria-describedby") ?? node.getAttribute("aria-describedby") ?? "").split(" ").map(ref => document.getElementById(ref)?.textContent ?? "").join(" ").trim();
    return { id: node.id, label: name, text: (name + " " + described).trim(), selected: node.getAttribute("aria-selected") === "true" };
  }));
}

async function press(id: string, key: string): Promise<boolean> {
  const row = w.rowByKey(await rows(id), key);
  return row !== null && await click(page, '[id="' + row.id + '"]') === "ok";
}

const inspector = () => rows(cases.panels.inspection);
const heading = async (variant: Variant) => w.headingKey(await inspector(), variant.heading, locale());
const facts = async (variant: Variant) => w.slotFacts(await inspector(), variant.heading, variant.inspector.keys, variant.inspector.states, locale());
const settledFacts = async (variant: Variant, accept: (value: w.Facts | null) => boolean) => (await waitUntil(() => facts(variant), accept, 30000, 250)).value;

async function clearSelection(variant: Variant): Promise<boolean> {
  await closePanels();
  if (!(await activate(variant.views[0]!))) return false;
  await page.keyboard.press("Escape");
  return (await waitUntil(() => heading(variant), key => key === null, 8000, 200)).ok;
}

async function summary(variant: Variant): Promise<{ text: string; pinned: number | null }> {
  await clearSelection(variant);
  const list = await inspector();
  const row = w.rowByKey(list, variant.inspector.pinnedSummary);
  return { text: list.filter(item => item.id.includes(variant.inspector.root)).map(item => item.text).join("\n"), pinned: row ? w.firstInteger(row.text.replace(row.label, "")) : null };
}
const pinned = async (variant: Variant) => (await summary(variant)).pinned;
const masked = async (variant: Variant) => variant.layout.kind === "volume" || variant.layout.kind === "grid" ? Number(w.rowByKey(await inspector(), variant.inspector.pinnedSummary)?.text.match(/\d+/gu)?.at(-1) ?? 0) : 0;
const still = async (variant: Variant): Promise<w.Still> => ({ picture: await picture(variant), summary: (await summary(variant)).text, edits: (await ledger()).length });

const notices = () => page.evaluate(() => [...document.querySelectorAll("[data-semio-transient-notice][data-notice-code]")].filter(node => node.getClientRects().length > 0).map(node => ({ code: node.getAttribute("data-notice-code")!, text: [...node.childNodes].filter(child => child.nodeType === Node.TEXT_NODE).map(child => child.textContent ?? "").join("").trim() })));
const notice = async (code?: string) => (await waitUntil(async () => (await notices()).find(item => code === undefined || item.code === code) ?? null, item => item !== null, 8000, 100)).value;
async function dismissNotices(): Promise<void> {
  for (const button of await page.locator("[data-semio-transient-notice] button:visible").all()) await button.click({ timeout: 2000 }).catch(() => {});
}

const source = (file: string) => readFileSync(join(workspace, file), "utf8");
const constant = (variant: Variant, name: string) => Number(new RegExp(variant.layout.constants[name]!.pattern, "u").exec(source(variant.layout.constants[name]!.file))![1]);

/** 📂️ The text of one example file, found by the example's folder name. */
function exampleFile(variant: Variant, id: string, suffix: string): string {
  const root = join(workspace, variant.examples.directory);
  const folder = readdirSync(root).find(name => name.endsWith(id))!;
  const file = readdirSync(join(root, folder), { recursive: true, encoding: "utf8" }).find(name => name.endsWith(suffix) && !name.includes("tests"))!;
  return readFileSync(join(root, folder, file), "utf8");
}

async function sizes(variant: Variant): Promise<number[]> {
  await clearSelection(variant);
  const row = w.rowByKey(await inspector(), variant.layout.size);
  const numbers = row?.text.replace(row.label, "").match(/\d+/gu)?.map(Number) ?? [];
  return numbers.slice(0, variant.layout.kind === "volume" ? 3 : variant.graph ? 1 : 2);
}

const slotRects = async () => (await rows(cases.panels.artifact)).flatMap(row => g.parseRect(row.label, row.text) ?? []);

/** 🎥️ The opening pose of a 3D editor's interactive view and the boxes it draws. */
function volume(variant: Variant, rects: readonly g.Rect[]): { boxes: readonly g.Rect[]; camera: { position: g.Vector; target: g.Vector } } {
  if (variant.layout.kind === "orbit") return { boxes: rects, camera: g.slotCamera(rects, constant(variant, "factor"), constant(variant, "minimum"), [constant(variant, "x"), -constant(variant, "y"), constant(variant, "z")]) };
  const dsl = exampleFile(variant, variant.handExample, ".dsl.semio");
  const sizes = ["x", "y", "z"].map(axis => g.listedNumbers(dsl, "cell-sizes-" + axis)) as [number[], number[], number[]];
  const extent = sizes.map(axis => axis.reduce((sum, size) => sum + size, 0)) as unknown as g.Vector;
  return { boxes: g.cellBoxes(sizes), camera: g.gridCamera(extent, constant(variant, "spans"), constant(variant, "minimum")) };
}

/** 🗺️ Surface offsets of every slot in one view, derived from the editor's layout and the loaded document. */
async function points(variant: Variant, view: Window): Promise<Map<string, g.Point>> {
  const size = variant.graph ? [] : await sizes(variant);
  const rects = variant.graph ? await slotRects() : [];
  await closePanels();
  if (!(await activate(view))) return new Map();
  const box = await surface(view).boundingBox();
  if (!box) return new Map();
  let entries: [string, g.Point][];
  if (variant.layout.kind === "fit") entries = [...g.fittedPoints(rects, constant(variant, "extent"), constant(variant, "zoom"), box)];
  else if (variant.layout.kind === "orbit") {
    const { camera } = volume(variant, rects);
    entries = rects.flatMap(rect => { const point = g.project(rect.low.map((low, axis) => low + rect.size[axis]! / 2) as unknown as g.Vector, camera.position, camera.target, constant(variant, "fov"), box); return point ? [[rect.id, point]] : []; });
  } else if (variant.layout.kind === "volume") {
    const dsl = exampleFile(variant, variant.handExample, ".dsl.semio");
    entries = g.lidPoints([g.listedNumbers(dsl, "cell-sizes-x"), g.listedNumbers(dsl, "cell-sizes-y"), g.listedNumbers(dsl, "cell-sizes-z")], constant(variant, "spans"), constant(variant, "minimum"), constant(variant, "fov"), box).map(row => [row.key, row.point]);
  } else {
    const example = variant.layout.kind === "grid" ? exampleFile(variant, variant.handExample, "🦀️.rs") : "";
    const extent: [number, number] = example ? [Number(/cell_width: ([0-9.]+)/u.exec(example)![1]), Number(/cell_height: ([0-9.]+)/u.exec(example)![1])] : [1, 1];
    const zoom = variant.layout.kind === "pixels" ? constant(variant, "zoom") : 1;
    entries = Array.from({ length: size[0]! * size[1]! }, (_, index) => [index % size[0]!, Math.floor(index / size[0]!)] as const).map(cell => [cell[0] + ":" + cell[1], g.cellScreen(cell, [size[0]!, size[1]!], extent, zoom, box)]);
  }
  return new Map(entries.filter(([, point]) => point.x > 0 && point.y > 0 && point.x < box.width && point.y < box.height));
}

/** 👆️ Clicks one slot's derived point in one view, with the given modifiers held. */
async function clickSlot(variant: Variant, view: Window, key: string, modifiers: Modifiers = []): Promise<boolean> {
  const point = (await points(variant, view)).get(key);
  if (!point) return false;
  await closePanels();
  await surface(view).click({ position: point, modifiers, timeout: 8000 });
  return true;
}

const treeKey = (variant: Variant, key: string) => fill(variant.tree, key);
const pointView = (variant: Variant) => variant.views[variant.graph ? variant.preview : 0]!;

/** 🎯️ Selects one slot, through the document tree for graph editors and on the canvas otherwise, and returns the slot the inspector then names. */
async function select(variant: Variant, key: string): Promise<string | null> {
  if (!(variant.graph ? await press(cases.panels.artifact, treeKey(variant, key)) : await clickSlot(variant, pointView(variant), key))) return null;
  return (await waitUntil(() => heading(variant), shown => shown === key, 10000, 200)).value;
}

/** ↔️ Moves the selection through a pickable inspector neighbour row. */
async function neighbour(variant: Variant, name = ""): Promise<string | null> {
  const from = await heading(variant);
  for (const row of (await inspector()).filter(item => /neighbour\./u.test(item.id) && item.id.endsWith(name))) {
    await click(page, '[id="' + row.id + '"]');
    const moved = await waitUntil(() => heading(variant), key => key !== null && key !== from, 2500, 200);
    if (moved.ok) return moved.value;
  }
  return null;
}

async function slotKeys(variant: Variant): Promise<string[]> {
  if (variant.graph) return (await slotRects()).map(rect => rect.id);
  const keys = [...(await points(variant, pointView(variant))).keys()];
  const middle = keys.length >> 1;
  return keys.map((key, index) => [key, Math.abs(index - middle)] as const).sort((a, b) => a[1] - b[1]).map(row => row[0]);
}

/** 🔓️ The first `count` slots nearest the middle that the rules still leave open. */
async function openKeys(variant: Variant, count: number): Promise<string[]> {
  const found: string[] = [];
  for (const key of (await slotKeys(variant)).slice(0, 24)) {
    if (cancelled.aborted || found.length === count) break;
    if (await select(variant, key) === key && w.openSlot(await facts(variant))) found.push(key);
  }
  return found;
}

const many = async (variant: Variant) => w.headingKey(await inspector(), variant.multi, locale());
const awaitMany = async (variant: Variant, expected: number) => (await waitUntil(() => many(variant), shown => Number(shown) === expected, 8000, 200)).value;

/** ➕️ Plain selection of the first slot, then additive click on each further one. */
async function selectBoth(variant: Variant, keys: readonly string[]): Promise<boolean> {
  if (await select(variant, keys[0]!) !== keys[0]) return false;
  for (const key of keys.slice(1)) if (!(await clickSlot(variant, pointView(variant), key, ["Shift"]))) return false;
  return w.selectedCount(await awaitMany(variant, keys.length), keys.length);
}

/** ⌨️ Activates one panel row by keyboard. */
async function enter(panelId: string, key: string): Promise<boolean> {
  const row = w.rowByKey(await rows(panelId), key);
  if (!row) return false;
  await page.locator('[id="' + row.id + '"]').first().focus();
  await page.keyboard.press("Enter");
  return true;
}

async function stage(key: string, value: string): Promise<void> {
  const slider = page.locator('[id$=".arg.' + key + '"][role="slider"], [id$=".arg.' + key + '"] [role="slider"]').first();
  if (!(await slider.count())) return void await fillStagedArgument(page, key, value, "__unused_live_id__");
  await slider.focus();
  let current = Number(await slider.getAttribute("aria-valuenow"));
  for (let turn = 0; turn < 512 && current !== Number(value) && !cancelled.aborted; turn += 1) {
    await slider.press(current < Number(value) ? "ArrowRight" : "ArrowLeft");
    const next = Number(await slider.getAttribute("aria-valuenow"));
    if (current === next) break;
    current = next;
  }
}

/** 📜️ The authored document edits the History panel lists. */
async function ledger(): Promise<string[]> {
  if (!(await openHistory())) await openHistory();
  const snapshot = await readShell(page);
  const own = snapshot.ledger.filter(entry => entry.id.includes("framework.history.commands␟framework.history.entry.") && !entry.id.includes(".revert"));
  return witness({ ...snapshot, ledger: own }).ledger.map(row => row.replace(/^.*framework\.history\.entry\.\d+~?:/u, ""));
}

async function form(variant: Variant, entry: w.Form): Promise<boolean> {
  await closePanels();
  if (!(await activate(variant.views.find(view => view.window === variant.author)!))) return false;
  await unfoldActionsRail(page);
  if (await clickCommandRow(page, entry.action) !== "ok") return false;
  for (const [key, value] of Object.entries(entry.args)) await stage(key, value);
  return await submitStagedVerb(page, entry.action) === "ok";
}

function exampleLabel(variant: Variant, id: string): string {
  const catalogues = productLabelCataloguesV1(workspace, { examples: { kind: "rust-examples", directory: variant.examples.directory } });
  return resolveLabelV1(catalogues, "examples:examples[" + id + "].label", locale());
}

async function loadExample(variant: Variant, id: string): Promise<boolean> {
  await closePanels();
  const label = exampleLabel(variant, id);
  const trigger = page.locator('[id="playground.navbar.fixture"]').first();
  if (!(await waitUntil(() => trigger.isVisible().catch(() => false), visible => visible, 20000, 100)).ok) return false;
  if (((await trigger.textContent()) ?? "").trim() === label && !(await loadExample(variant, variant.examples.ids.find(other => other !== id)!))) return false;
  await trigger.click({ timeout: 8000 });
  const option = page.getByRole("option", { name: label, exact: true }).first();
  if (!(await waitUntil(() => option.isVisible().catch(() => false), visible => visible, 8000, 100)).ok) return false;
  await option.click({ timeout: 8000 });
  return (await waitUntil(async () => ((await trigger.textContent()) ?? "").trim(), text => text === label, 15000, 100)).ok;
}

async function historyControl(kind: "undo" | "redo"): Promise<boolean> {
  await closePanels();
  if (!(await openHistory())) await openHistory();
  const id = (await resolveDomId("framework.history." + kind + ".run")) ?? (await resolveDomId("framework.history." + kind));
  if (id === null || !(await page.locator('[id="' + id + '"]').first().isEnabled().catch(() => false))) return false;
  return await click(page, '[id="' + id + '"]') === "ok";
}

async function readRun(): Promise<(w.Run & { scope: string }) | null> {
  await panel(cases.panels.toolRun);
  const raw = await page.evaluate(() => {
    const node = [...document.querySelectorAll('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]')].filter(item => !item.getAttribute("data-ui-node-key")!.startsWith("framework.toolRun.ready")).at(-1);
    if (!node) return null;
    const scope = node.getAttribute("data-ui-node-key")!.slice(0, -7);
    const read = (part: string) => (document.querySelector('[data-ui-node-key="' + scope + "." + part + '"]')?.textContent ?? "").trim();
    return { scope, status: (node.textContent ?? "").trim(), resolved: read("resolved"), steps: read("progress-value") || read("progress") };
  });
  if (!raw) return null;
  const decided = w.ratio(raw.resolved);
  return { scope: raw.scope, state: w.runState(raw.status, cases.runStates), decided: decided?.decided ?? 0, total: decided?.total ?? 0, steps: w.firstInteger(raw.steps) ?? 0 };
}

const control = async (action: string, scope: string) => await click(page, '[data-ui-node-key="' + scope + "." + action + '"]') === "ok";
const until = async (accept: (run: w.Run) => boolean, timeoutMs = 30000) => (await waitUntil(readRun, run => run !== null && accept(run), timeoutMs, 50)).value;
const done = (run: w.Run) => ["finalized", "aborted", "failed"].includes(run.state);

async function startFill(variant: Variant): Promise<string | null> {
  await closePanels();
  if (!(await activate(variant.views.find(view => view.window === variant.author)!))) return null;
  const tool = page.locator('[id="tool.fill"]').first();
  if (!(await tool.isVisible())) await click(page, '[id="framework.category.tool"]');
  if (!(await waitUntil(() => tool.isVisible(), visible => visible, 8000, 100)).ok) return null;
  if (await tool.getAttribute("aria-selected") !== "true") await tool.click({ timeout: 8000 });
  await panel(cases.panels.toolRun);
  const previous = (await readRun())?.scope;
  if (!(await control("toolRunStart", "framework.toolRun.ready")) && !(previous !== undefined && await control("toolRunStart", previous))) await page.keyboard.press(mod + "+Enter");
  const began = await waitUntil(readRun, run => run !== null && run.scope !== previous, 10000, 16);
  return began.ok ? began.value!.scope : null;
}

/** ✅️ Waits for a run to complete and commits it when the framework asks for it. */
async function finish(scope: string): Promise<number | null> {
  const ended = await until(run => done(run) || run.state === "ready", cases.timeoutMs);
  if (ended?.state === "ready") await control("toolRunFinalize", scope);
  const last = await until(run => run.state === "finalized", 30000);
  return last?.state === "finalized" ? Math.max(ended?.decided ?? 0, last.decided) : null;
}

async function exampleStep(variant: Variant): Promise<void> {
  const name = variant.variant + ".example." + locale();
  const [first, second] = [variant.examples.ids.find(id => id !== variant.handExample)!, variant.handExample];
  if (!verdict(name + ".first-loads", await loadExample(variant, first), { first })) return;
  const before = await summary(variant);
  const drawn = await picture(variant);
  if (!verdict(name + ".second-loads", await loadExample(variant, second), { second })) return;
  const after = await waitUntil(() => summary(variant), value => value.text !== "" && value.text !== before.text, 30000, 500);
  verdict(name + ".document-changes", after.ok, { before: before.text, after: after.value?.text });
  const redrawn = await waitUntil(() => picture(variant), value => value !== null && value !== drawn, 30000, 500);
  verdict(name + ".preview-changes", drawn !== null && redrawn.ok, { drawn, redrawn: redrawn.value });
}

async function selectionStep(variant: Variant): Promise<void> {
  const name = variant.variant + ".selection." + locale();
  if (!verdict(name + ".example", await loadExample(variant, variant.handExample))) return;
  if (!verdict(name + ".cleared", await clearSelection(variant))) return;
  const views = variant.views.filter(view => !view.needsSolve);
  const before = [];
  for (const view of views) before.push(await look(view));
  const [key, other] = await openKeys(variant, 2);
  if (!verdict(name + ".two-open-slots", key !== undefined && other !== undefined, { key, other })) return;
  if (!verdict(name + ".heading-shown", await select(variant, key!) === key, { key })) return;
  const single = [];
  for (const [index, view] of views.entries()) {
    const after = await look(view);
    single.push(after);
    verdict(name + ".shown-in." + view.window, w.selectionShown(before[index]!, after, fill(view.id, key!)), { key, before: before[index], after });
  }
  const shown = await facts(variant);
  verdict(name + ".inspector-state-domain-entropy", shown !== null && shown.key === key && shown.count > 0, { shown });
  if (variant.graph) verdict(name + ".tree-row-selected", w.rowByKey(await rows(cases.panels.artifact), treeKey(variant, key!))?.selected === true, { key });

  if (verdict(name + ".additive-click", await selectBoth(variant, [key!, other!]), { key, other })) for (const [index, view] of views.entries()) {
    const both = await look(view);
    verdict(name + ".addition-shown-in." + view.window, w.additionShown(single[index]!, both, [fill(view.id, key!), fill(view.id, other!)]), { single: single[index], both });
  }

  await select(variant, key!);
  const moved = variant.graph ? (await clickSlot(variant, pointView(variant), other!), (await waitUntil(() => heading(variant), value => value === other, 8000, 200)).value) : await neighbour(variant);
  if (verdict(name + ".reverse-changes-slot", moved !== null && moved !== key, { from: key, moved })) {
    for (const [index, view] of views.entries()) {
      const after = await look(view);
      verdict(name + ".reverse-shown-in." + view.window, Array.isArray(after) ? after.includes(fill(view.id, moved!)) : after !== null && after !== before[index] && after !== single[index], { moved, after });
    }
    if (variant.graph) verdict(name + ".reverse-tree-row-selected", w.rowByKey(await rows(cases.panels.artifact), treeKey(variant, moved!))?.selected === true, { moved });
  }

  if (variant.graph) {
    await select(variant, key!);
    const near = await neighbour(variant);
    if (verdict(name + ".inspector-neighbour-selects", near !== null && near !== key, { from: key, near })) for (const view of views) {
      const after = await look(view);
      verdict(name + ".neighbour-shown-in." + view.window, Array.isArray(after) && after.includes(fill(view.id, near!)), { near, after });
    }
  }

  const size = await sizes(variant);
  const total = size.reduce((product, value) => product * value, 1);
  const hidden = await masked(variant);
  await clearSelection(variant);
  await activate(views[0]!);
  await page.keyboard.press(mod + "+a");
  const all = await awaitMany(variant, total - hidden);
  verdict(name + ".select-all", w.selectedAll(all, total, hidden), { all, total, hidden });

  if (variant.graph) await previewClick(variant, key!);
  if (variant.marquee === null) return;
  if (variant.marquee === "surface") return surfaceDrags(variant, key!, total - hidden);
  if (variant.graph) return previewRectangle(variant);
  await clearSelection(variant);
  const view = variant.views[0]!;
  const layout = await points(variant, view);
  await closePanels();
  await activate(view);
  const box = await surface(view).boundingBox();
  const [x, y] = key!.split(":").map(Number);
  const [from, to] = [layout.get(x + ":" + y), layout.get(x! + 1 + ":" + (y! + 1))];
  if (!verdict(name + ".marquee-corners", !!box && !!from && !!to, { from, to })) return;
  await page.mouse.move(box!.x + from!.x, box!.y + from!.y);
  await page.mouse.down();
  await page.mouse.move(box!.x + to!.x, box!.y + to!.y, { steps: 12 });
  await page.mouse.up();
  const boxed = await awaitMany(variant, 4);
  verdict(name + ".marquee", w.selectedCount(boxed, 4), { boxed });
}

/** 👆️ One plain click in the preview, from an empty selection, selects that slot in every view, the tree and the inspector. */
async function previewClick(variant: Variant, key: string): Promise<void> {
  const name = variant.variant + ".selection." + locale() + ".preview-click";
  if (!verdict(name + ".cleared", await clearSelection(variant))) return;
  const views = variant.views.filter(view => !view.needsSolve);
  const before = [];
  for (const view of views) before.push(await look(view));
  if (!verdict(name + ".clicked", await clickSlot(variant, pointView(variant), key), { key })) return;
  verdict(name + ".inspector", (await waitUntil(() => heading(variant), shown => shown === key, 10000, 200)).ok, { key });
  for (const [index, view] of views.entries()) {
    const after = await look(view);
    verdict(name + ".shown-in." + view.window, w.selectionShown(before[index]!, after, fill(view.id, key)), { key, before: before[index], after });
  }
  verdict(name + ".tree-row-selected", w.rowByKey(await rows(cases.panels.artifact), treeKey(variant, key))?.selected === true, { key });
}

/** 🔲️ A left drag over the preview selects exactly the three slots it touches, in every view, the tree and the inspector. */
async function previewRectangle(variant: Variant): Promise<void> {
  const name = variant.variant + ".selection." + locale() + ".marquee";
  if (!verdict(name + ".cleared", await clearSelection(variant))) return;
  const views = variant.views.filter(view => !view.needsSolve);
  const before = [];
  for (const view of views) before.push(await look(view));
  const span = g.spanningDrag(await slotRects(), 3);
  const view = pointView(variant);
  const layout = await points(variant, view);
  await closePanels();
  await activate(view);
  const box = await surface(view).boundingBox();
  const [from, to] = [layout.get(span?.from ?? ""), layout.get(span?.to ?? "")];
  if (!verdict(name + ".corners", !!span && !!box && !!from && !!to, { span, from, to })) return;
  await page.mouse.move(box!.x + from!.x, box!.y + from!.y);
  await page.mouse.down();
  await page.mouse.move(box!.x + to!.x, box!.y + to!.y, { steps: 12 });
  await page.mouse.up();
  const boxed = await awaitMany(variant, 3);
  verdict(name + ".inspector", w.selectedCount(boxed, 3), { boxed, span });
  for (const [index, shown] of views.entries()) {
    const after = await look(shown);
    verdict(name + ".shown-in." + shown.window, Array.isArray(after) ? after.length === 3 && span!.ids.every(id => after.includes(fill(shown.id, id))) : w.selectionShown(before[index]!, after, ""), { span, after });
  }
  const tree = await rows(cases.panels.artifact);
  verdict(name + ".tree-rows-selected", (await slotRects()).every(rect => (w.rowByKey(tree, treeKey(variant, rect.id))?.selected === true) === span!.ids.includes(rect.id)), { span });
}

const selectedTotal = async (variant: Variant) => Number(await many(variant) ?? (await heading(variant) === null ? 0 : 1));

/** 🖱️ One drag across the whole 3D surface, left to right, with the given keys held. */
async function drag(view: Window, held: readonly string[]): Promise<void> {
  await closePanels();
  await activate(view);
  const box = await surface(view).boundingBox();
  if (!box) return;
  for (const key of held) await page.keyboard.down(key);
  await page.mouse.move(box.x + 3, box.y + 3);
  await page.mouse.down();
  await page.mouse.move(box.x + box.width - 3, box.y + box.height - 3, { steps: 12 });
  await page.mouse.up();
  for (const key of held) await page.keyboard.up(key);
}

/** 🪛️ Toggles one utility of a view's utility bar; a second toggle disarms it. */
async function toggleUtility(view: Window, utility: string): Promise<boolean> {
  await activate(view);
  const unfold = page.locator('[id="framework.window.' + view.window + '.utilityBar.unfold"]');
  if (await unfold.isVisible()) await unfold.click({ timeout: 5000 });
  const toggle = page.locator('[id="ui.utilities.' + view.window + '"] [id="' + utility + '"], [id="ui.utilities.' + view.window + '"] [id$=".' + utility + '"]').first();
  if (!(await toggle.count())) return false;
  await toggle.click({ timeout: 5000 });
  return true;
}

/** 🪢️ Draws a closed path around the leftmost slot and its nearest neighbour on screen. */
async function lasso(variant: Variant, rects: readonly g.Rect[]): Promise<void> {
  const name = variant.variant + ".drag." + locale() + ".lasso";
  const view = pointView(variant);
  await clearSelection(variant);
  await closePanels();
  await activate(view);
  const box = await surface(view).boundingBox();
  if (!verdict(name + ".surface", !!box)) return;
  const { boxes, camera } = volume(variant, rects);
  const at = (point: g.Vector) => g.project(point, camera.position, camera.target, constant(variant, "fov"), box!)!;
  const centres = boxes.map(item => ({ id: item.id, point: at(item.low.map((low, axis) => low + item.size[axis]! / 2) as unknown as g.Vector) })).sort((a, b) => a.point.x - b.point.x);
  const near = centres.slice(1).sort((a, b) => Math.hypot(a.point.x - centres[0]!.point.x, a.point.y - centres[0]!.point.y) - Math.hypot(b.point.x - centres[0]!.point.x, b.point.y - centres[0]!.point.y))[0]!;
  const chosen = [centres[0]!.id, near.id];
  const path = g.lassoPath(boxes.filter(item => chosen.includes(item.id)).flatMap(item => g.boxCorners(item).map(at)), 3);
  await page.mouse.move(box!.x + path[0]!.x, box!.y + path[0]!.y);
  await page.mouse.down();
  for (const point of path.slice(1)) await page.mouse.move(box!.x + point.x, box!.y + point.y, { steps: 8 });
  await page.mouse.up();
  const outside = centres.filter(item => !g.insidePolygon(item.point, path)).map(item => fill(view.id, item.id));
  const wanted = chosen.map(id => fill(view.id, id));
  const selected = (await waitUntil(() => look(view), value => Array.isArray(value) && wanted.every(id => value.includes(id)), 8000, 200)).value;
  verdict(name + ".takes-chosen-only", w.lassoTaken(Array.isArray(selected) ? selected : null, wanted, outside), { wanted, outside, selected });
}

/** 🔲️ Modifier drags always draw rectangles; a plain drag draws only while Select or Lasso is armed and otherwise orbits. */
async function surfaceDrags(variant: Variant, key: string, total: number): Promise<void> {
  const name = variant.variant + ".drag." + locale();
  const view = pointView(variant);
  const rects = variant.graph ? await slotRects() : [];
  const prepare = async (from: "none" | "one" | "all") => {
    await clearSelection(variant);
    if (from === "one") await select(variant, key);
    if (from === "all") await page.keyboard.press(mod + "+a");
    return (await waitUntil(() => selectedTotal(variant), count => count === (from === "none" ? 0 : from === "one" ? 1 : total), 8000, 200)).value!;
  };
  const check = async (kind: Parameters<typeof w.dragEffect>[0], from: "none" | "one" | "all", held: readonly string[], label: string = kind) => {
    const before = await prepare(from);
    const shot = async () => {
      await closePanels();
      await activate(view);
      await page.mouse.move(0, 0);
      await sleep(cases.pauseHoldMs);
      return hash((await surface(view).screenshot()).toString("base64"));
    };
    const drawn = await shot();
    await drag(view, held);
    const expected = kind === "replace" || kind === "add" ? total : kind === "subtract" ? 0 : kind === "invert" ? total - before : before;
    await sleep(cases.pauseHoldMs);
    const after = (await waitUntil(() => selectedTotal(variant), count => count === expected, 8000, 200)).value!;
    const moved = kind === "orbit" && (await shot()) !== drawn;
    verdict(name + "." + label, w.dragEffect(kind, before, after, total, moved), { before, after, total, moved });
  };
  await check("replace", "none", ["Shift"]);
  await check("add", "one", ["Shift"]);
  await check("subtract", "all", [mod]);
  await check("invert", "one", ["Shift", mod]);
  const utilities = variant.drag;
  if (utilities === null) return;
  if (verdict(name + ".select-armed", await toggleUtility(view, utilities.select))) await check("replace", "none", [], "select-drag");
  if (verdict(name + ".lasso-armed", await toggleUtility(view, utilities.lasso))) {
    await lasso(variant, rects);
    await toggleUtility(view, utilities.lasso);
  }
  await check("orbit", "one", [], "disarmed-drag-orbits");
  const reset = await loadExample(variant, variant.handExample);
  verdict(name + ".camera-reset", reset && await clickSlot(variant, view, key) && (await waitUntil(() => heading(variant), shown => shown === key, 10000, 200)).ok, { key });
}

/** ⌨️ Every chord of the shared scheme, without a pointer on the canvas; graph slots are picked through the document tree. */
async function keyboardCheck(variant: Variant): Promise<void> {
  const name = variant.variant + ".keyboard." + locale();
  if (!verdict(name + ".example", await loadExample(variant, variant.handExample))) return;
  const chords = cases.chords;
  const grid = variant.keyboard.family === "grid";
  const [start, next] = grid ? [] : await slotKeys(variant);
  const chord_ = async (chord: string) => { await closePanels(); await activate(variant.views[0]!); await page.keyboard.press(g.playwrightChord(chord, mod)); };
  const moved = async (from: string | null) => (await waitUntil(() => heading(variant), shown => shown !== null && shown !== from, 8000, 200)).value ?? null;
  const counted = async (accept: (count: number) => boolean) => (await waitUntil(() => selectedTotal(variant), accept, 8000, 200)).value!;
  const pins = async (accept: (count: number) => boolean) => (await waitUntil(() => pinned(variant), value => value !== null && accept(value), 30000, 500)).value ?? null;
  const first = async (): Promise<string | null> => {
    await clearSelection(variant);
    if (grid) await chord_(chords.grid.first);
    else await enter(cases.panels.artifact, treeKey(variant, start!));
    return moved(null);
  };
  const at = await first();
  if (!verdict(name + ".select-one", at !== null, { at })) return;
  if (grid) await chord_(chords.grid.move);
  else await enter(cases.panels.artifact, treeKey(variant, next!));
  const second = await moved(at);
  verdict(name + ".move", second !== null && second !== at, { at, second });
  if (variant.keyboard.depth) {
    await chord_(chords.deeper);
    if (await heading(variant) === second) await chord_(chords.shallower);
    const layered = await moved(second);
    verdict(name + ".move-layer", layered !== null && second !== null && layered.split(":")[2] !== second.split(":")[2], { second, layered });
  }
  await first();
  await chord_(grid ? chords.grid.extend : chords.graph.neighbours);
  const extended = await counted(count => count > 1);
  verdict(name + ".extend", extended > 1, { extended });
  if (!grid) {
    await first();
    await chord_(chords.graph.connected);
    const connected = await counted(count => count > 1);
    verdict(name + ".connected", connected > 1 && connected >= extended, { extended, connected });
  }
  const total = (await sizes(variant)).reduce((product, value) => product * value, 1);
  await clearSelection(variant);
  await chord_(chords.all);
  const all = await counted(count => count > 1);
  verdict(name + ".select-all", all > 1 && all <= total, { all, total });

  const free = await pinned(variant);
  for (const [label, chord] of [["release", chords.release], ...(grid ? [["release-delete", chords.grid.delete], ["release-backspace", chords.grid.backspace]] : [])]) {
    await first();
    await chord_(grid ? chords.grid.pin : chords.graph.pin);
    const held = await pins(value => value > free!);
    verdict(name + ".pin-before-" + label, free !== null && held !== null && held > free, { free, held });
    await first();
    await chord_(chord!);
    const released = await pins(value => value === free);
    verdict(name + "." + label, held !== null && released === free, { free, held, released });
  }

  if (variant.keyboard.mask) {
    const masked = async () => Number((await inspector()).find(row => row.id.endsWith("." + variant.inspector.pinnedSummary))?.text.match(/\d+/gu)?.at(-1) ?? Number.NaN);
    await clearSelection(variant);
    const before = await masked();
    await first();
    await chord_(chords.mask);
    await clearSelection(variant);
    const raised = (await waitUntil(masked, value => value === before + 1, 15000, 500)).value;
    await first();
    await chord_(chords.mask);
    await clearSelection(variant);
    const lowered = (await waitUntil(masked, value => value === before, 15000, 500)).value;
    verdict(name + ".mask", raised === before + 1 && lowered === before, { before, raised, lowered });
  }

  if (!verdict(name + ".collapse-example", await loadExample(variant, variant.handExample))) return;
  const [target, other] = await openKeys(variant, 2);
  if (!verdict(name + ".collapse-target", target !== undefined && other !== undefined)) return;
  const unpinned = await pinned(variant);
  const previous = (await readRun())?.scope;
  await select(variant, target!);
  await chord_(chords.collapse);
  const began = await waitUntil(readRun, run => run !== null && run.scope !== previous, 15000, 50);
  const finished = began.ok && await finish(began.value!.scope) !== null;
  await select(variant, target!);
  const collapsed = await settledFacts(variant, w.collapsedByHand);
  verdict(name + ".collapse", finished && w.collapsedByHand(collapsed), { collapsed });
  if (grid) for (const chord of chords.unboundOnGrids) {
    await select(variant, other!);
    const before = { facts: await facts(variant), pins: await pinned(variant), run: (await readRun())?.scope ?? null };
    await select(variant, other!);
    await chord_(chord);
    await sleep(cases.pauseHoldMs);
    const after = { run: (await readRun())?.scope ?? null, pins: await pinned(variant), facts: await facts(variant) };
    verdict(name + ".unbound-" + chord, w.nothingHappened(before.facts, after.facts, before.pins, after.pins, before.run, after.run), { before, after });
  }
  await clearSelection(variant);
  await activate(variant.views[0]!);
  await chord_(chords.keep);
  const kept = await pins(value => value > unpinned!);
  verdict(name + ".keep", unpinned !== null && kept !== null && kept > unpinned, { unpinned, kept });
}

async function tileNames(variant: Variant): Promise<string[]> {
  const matcher = new RegExp(variant.inspector.toggle.replaceAll(".", "\\.").replace("{tile}", "([^./]+)") + "$", "u");
  return (await inspector()).flatMap(row => matcher.exec(row.id)?.[1] ?? []);
}

async function historyStep(variant: Variant): Promise<void> {
  const name = variant.variant + ".history." + locale();
  const before = (await summary(variant)).text;
  if (!verdict(name + ".edit-submitted", await form(variant, variant.history))) return;
  const edited = await waitUntil(async () => (await summary(variant)).text, text => text !== "" && text !== before, 30000, 500);
  if (!verdict(name + ".edit-changes-document", edited.ok, { before, edited: edited.value })) return;
  if (!verdict(name + ".undo-pressed", await historyControl("undo"))) return;
  const undone = await waitUntil(async () => (await summary(variant)).text, text => text === before, 30000, 500);
  if (!verdict(name + ".redo-pressed", undone.ok && await historyControl("redo"))) return;
  const redone = await waitUntil(async () => (await summary(variant)).text, text => text === edited.value, 30000, 500);
  verdict(name + ".undo-redo", w.undoRedo(before, edited.value, undone.value, redone.value), { before, edited: edited.value, undone: undone.value, redone: redone.value });
  await historyControl("undo");
}

/** 💽️ Without a data folder the document is kept in the browser: an edit survives a reload and can still be undone and redone. */
async function browserReloadCheck(variant: Variant): Promise<void> {
  const band = page.locator("[data-semio-browser-documents]");
  if (!(await waitUntil(() => band.count(), count => count > 0, 10000, 500)).ok) return;
  const name = variant.variant + ".browser-reload." + locale();
  const text = async () => (await summary(variant)).text;
  const before = await text();
  if (!verdict(name + ".edit-submitted", await form(variant, variant.history))) return;
  const edited = await waitUntil(text, value => value !== "" && value !== before, 30000, 500);
  const saved = await waitUntil(() => band.getAttribute("data-semio-browser-documents"), state => state === "saved", 30000, 250);
  if (!verdict(name + ".saved-in-this-browser", edited.ok && saved.ok, { state: saved.value })) return;
  const history = await ledger();
  const drawn = await persisted(variant);
  setExpectedReloads(expectedReloads + 1);
  setProbeReloadAt(Date.now());
  await page.reload({ waitUntil: "domcontentloaded", timeout: 90000 });
  if (!verdict(name + ".booted", await waitForBoot("WFC browser document reload", 30, 1))) return;
  const restored = await waitUntil(ledger, list => w.historyRestored(history, list), 180000, 500);
  verdict(name + ".history-survives", restored.ok, { history, restored: restored.value });
  const after = await waitUntil(() => persisted(variant), value => w.reloadedSame(drawn.drawn, value.drawn), 90000, 1000);
  verdict(name + ".document-survives", after.ok, { before: drawn.drawn, after: after.value?.drawn });
  if (!verdict(name + ".undo-pressed", await historyControl("undo"))) return;
  const undone = await waitUntil(text, value => value === before, 30000, 500);
  if (!verdict(name + ".redo-pressed", undone.ok && await historyControl("redo"))) return;
  const redone = await waitUntil(text, value => value === edited.value, 30000, 500);
  verdict(name + ".undo-after-reload", w.undoRedo(before, edited.value, undone.value, redone.value), { before, edited: edited.value, undone: undone.value, redone: redone.value });
  await historyControl("undo");
}

const problem = async (variant: Variant) => {
  const text = (await summary(variant)).text;
  await panel(cases.panels.artifact);
  return w.problemOf(await rows(cases.panels.artifact), text);
};
const settledProblem = async (variant: Variant, accept: (value: string) => boolean) => (await waitUntil(() => problem(variant), accept, 30000, 500)).value;

/** 📂️ Asks for a file and hands the picker `file`, a path or a named text. */
async function openFile(variant: Variant, file: string | { name: string; payload: string }): Promise<boolean> {
  const chooser = page.waitForEvent("filechooser", { timeout: 20000 }).catch(() => null);
  await closePanels();
  if (!(await activate(variant.views.find(view => view.window === variant.author)!))) return false;
  await unfoldActionsRail(page);
  if (await clickCommandRow(page, "loadMediaRequest") !== "ok") return false;
  const picker = await Promise.race([chooser, sleep(1500).then(() => null)]) ?? (await submitStagedVerb(page, "loadMediaRequest"), await chooser);
  if (picker === null) return false;
  await picker.setFiles(typeof file === "string" ? file : { name: file.name, mimeType: "text/plain", buffer: Buffer.from(file.payload) });
  return true;
}

async function problemFilesStep(variant: Variant): Promise<void> {
  const name = variant.variant + ".files." + locale();
  const files = variant.problemFiles;
  if (!verdict(name + ".example-loaded", await loadExample(variant, variant.handExample))) return;
  const original = await problem(variant);
  const solve = await startFill(variant);
  if (!verdict(name + ".solved-before-export", solve !== null && await finish(solve) !== null)) return;
  const saved = new Map<string, string>();
  for (const format of files.formats) {
    const download = page.waitForEvent("download", { timeout: 30000 }).catch(() => null);
    const submitted = await form(variant, { action: "exportMedia", args: { format } });
    const received = submitted ? await download : null;
    const path = received === null ? null : join(OUT, variant.variant + "-" + stamp + "-" + locale() + "-" + received.suggestedFilename());
    if (path !== null) await received!.saveAs(path);
    const bytes = path === null ? 0 : readFileSync(path).length;
    if (verdict(name + ".export." + format, received !== null && w.exportDelivered(received.suggestedFilename(), bytes, format), { submitted, bytes })) saved.set(format, path!);
  }
  const otherExample = variant.examples.ids.find(id => id !== variant.handExample)!;
  for (const format of files.sameProblem) {
    const path = saved.get(format);
    if (path === undefined || !verdict(name + ".other-loaded." + format, await loadExample(variant, otherExample))) continue;
    const other = await problem(variant);
    if (!verdict(name + ".file-requested." + format, await openFile(variant, path))) continue;
    const imported = await settledProblem(variant, value => value !== other);
    const undone = await historyControl("undo") ? await settledProblem(variant, value => value === other) : "";
    verdict(name + ".import-and-undo." + format, w.importedAndUndone(original, other, imported, undone), { original, other, imported, undone });
  }
  for (const [kind, file] of [["refused-format", files.refused], ["broken-file", files.broken]] as const) {
    await dismissNotices();
    const before = await problem(variant);
    if (!verdict(name + "." + kind + ".file-requested", await openFile(variant, file))) continue;
    const shown = await notice(file.code);
    const after = await problem(variant);
    verdict(name + "." + kind, w.fileRefused(shown, file, locale(), before, after), { shown, expected: file.code });
  }
}

async function handChecks(variant: Variant): Promise<void> {
  const name = variant.variant + ".hand." + locale();
  if (!verdict(name + ".example", await loadExample(variant, variant.handExample))) return;
  const free = await pinned(variant);
  const [key] = await openKeys(variant, 1);
  if (!verdict(name + ".target-open", key !== undefined)) return;
  await select(variant, key!);
  const open = await facts(variant);
  const tiles = await tileNames(variant);
  const act = async (action: string, expected: (value: w.Facts | null) => boolean) => await press(cases.panels.inspection, action) ? settledFacts(variant, expected) : null;
  const reselect = async () => { await select(variant, key!); return facts(variant); };
  if (!verdict(name + ".candidates-listed", tiles.length >= 2, { tiles })) return;
  const before = await picture(variant);
  const restricted = await act(fill(variant.inspector.toggle, tiles[0]!), value => value !== null && value.count === open!.count - 1);
  const restrictedPinned = await pinned(variant);
  verdict(name + ".restrict", w.handEffect("restrict", open, restricted, free, restrictedPinned), { open, restricted, free, restrictedPinned });
  await reselect();
  await act(variant.inspector.release, w.openSlot);
  const freed = await reselect();
  const freedPinned = await pinned(variant);
  verdict(name + ".release-restriction", w.handEffect("release", restricted, freed, free, freedPinned), { restricted, freed, freedPinned });
  await reselect();
  const full = await act(fill(variant.inspector.pin, tiles.at(-1)!), value => value?.state === "pinned");
  const fullPinned = await pinned(variant);
  verdict(name + ".pin", w.handEffect("pin", freed, full, free, fullPinned), { full, fullPinned });
  await reselect();
  if (locale() === "de") {
    const shown = [...await inspector(), ...await rows(cases.panels.artifact)];
    verdict(name + ".wording-angeheftet", full !== null && full.text.includes(variant.inspector.states.pinned!.de) && w.wordingViolations(shown, variant.inspector.states).length === 0, { state: full?.text, violations: w.wordingViolations(shown, variant.inspector.states) });
  }
  if (variant.graphStatus) {
    const sample = await idleGraph(variant);
    verdict(name + ".graph-line-counts-solver-only", w.countsSolverOnly(lineOf(variant, sample), sample.nodes, variant.graphStatus.collapsed, variant.graphStatus.pinned, locale()), { line: sample.line, nodes: sample.nodes });
    await reselect();
  }
  verdict(name + ".pin-label", w.pinWording(await inspector(), new RegExp(variant.inspector.pin.replaceAll(".", "\\.").replace("{tile}", "[^./]+") + "$", "u"), variant.inspector.pinLabel, locale()));
  const repainted = await picture(variant);
  verdict(name + ".pin-repaints-preview", before !== null && repainted !== null && repainted !== before, { before, repainted });
  if (variant.pinnedTree) {
    await clearSelection(variant);
    const picked = await press(cases.panels.artifact, fill(variant.tree, key!));
    const back = await waitUntil(() => heading(variant), value => value === key, 10000, 200);
    verdict(name + ".pinned-row-selects-slot", picked && back.ok, { key, shown: back.value });
  }
  if (verdict(name + ".undo-pressed", await historyControl("undo"))) verdict(name + ".pin-is-one-undo-step", (await waitUntil(() => pinned(variant), value => value === free, 30000, 500)).ok);
  if (verdict(name + ".redo-pressed", await historyControl("redo"))) verdict(name + ".redo-pins-again", (await waitUntil(() => pinned(variant), value => value === free! + 1, 30000, 500)).ok);
  await reselect();
  await act(variant.inspector.release, w.openSlot);
  const released = await reselect();
  const releasedPinned = await pinned(variant);
  verdict(name + ".release-pin", w.handEffect("release", full, released, fullPinned, releasedPinned), { released, releasedPinned });
}

const pinnedKeys = async () => (await rows(cases.panels.artifact)).flatMap(row => /(?:^|[./]|cell:)(\d+:\d+)$/u.exec(row.id)?.[1] ?? []);

async function collapseSelectedCheck(variant: Variant): Promise<void> {
  const name = variant.variant + ".collapse-selected." + locale();
  if (!verdict(name + ".example", await loadExample(variant, variant.handExample))) return;
  const free = await pinned(variant);
  const chosen = await openKeys(variant, 2);
  if (!verdict(name + ".two-open-slots", chosen.length === 2, { chosen })) return;
  const all = await slotKeys(variant);
  const probes = variant.graph ? all.filter(key => !chosen.includes(key)) : [...all].reverse().filter(key => !chosen.includes(key)).slice(0, 4);
  const before = [];
  for (const key of probes) before.push(await select(variant, key) === key ? await facts(variant) : null);
  const listed = variant.pinnedTree ? await pinnedKeys() : null;
  const previous = (await readRun())?.scope;
  if (!verdict(name + ".two-selected", await selectBoth(variant, chosen), { chosen })) return;
  if (!verdict(name + ".pressed", await press(cases.panels.inspection, variant.inspector.collapse))) return;
  const began = await waitUntil(readRun, run => run !== null && run.scope !== previous, 15000, 50);
  if (!verdict(name + ".run-finishes", began.ok && await finish(began.value!.scope) !== null, { run: began.value })) return;
  const selected = [];
  for (const key of chosen) selected.push(await select(variant, key) === key ? await settledFacts(variant, w.collapsedByHand) : null);
  const outside: [w.Facts | null, w.Facts | null][] = [];
  for (const [index, key] of probes.entries()) outside.push([before[index]!, await select(variant, key) === key ? await facts(variant) : null]);
  const after = await pinned(variant);
  const added = listed === null ? null : (await pinnedKeys()).filter(key => !listed.includes(key));
  verdict(name + ".only-selected-changed", w.onlySelectedChanged(selected, outside, free, after, added), { selected, outside, free, after, added });
}

async function offered(key: string): Promise<boolean> {
  const row = w.rowByKey(await inspector(), key);
  return row !== null && await page.locator('[id="' + row.id + '"]').first().isEnabled().catch(() => false);
}

/** 🚧️ A pin keeps the restriction: an allowed tile pins, the excluded one is refused; the pinned slot is the same in the canvas, the second window, the artifact panel and the inspector. */
async function pinRestrictionCheck(variant: Variant): Promise<void> {
  const name = variant.variant + ".pin-restriction." + locale();
  if (!verdict(name + ".example", await loadExample(variant, variant.handExample))) return;
  const [key] = await openKeys(variant, 1);
  if (!verdict(name + ".target-open", key !== undefined)) return;
  await select(variant, key!);
  const tiles = await tileNames(variant);
  if (!verdict(name + ".restricted", tiles.length >= 2 && await press(cases.panels.inspection, fill(variant.inspector.toggle, tiles[0]!)), { tiles })) return;
  await settledFacts(variant, value => value?.state === "restricted" || value?.state === "collapsed");
  await select(variant, key!);
  await press(cases.panels.inspection, fill(variant.inspector.pin, tiles.at(-1)!));
  const held = await settledFacts(variant, value => value?.state === "pinned");
  if (!verdict(name + ".allowed-tile-pinned", held?.state === "pinned", { held })) return;
  const count = await pinned(variant);
  const row = fill(variant.tree, key!);
  await select(variant, key!);
  verdict(name + ".tree-row-selected", w.treeSynced(await rows(cases.panels.artifact), row), { row });
  await clearSelection(variant);
  const views = variant.views.filter(view => !view.needsSolve);
  const before = [];
  for (const view of views) before.push(await look(view));
  const picked = await press(cases.panels.artifact, row);
  const named = await waitUntil(() => heading(variant), value => value === key, 10000, 200);
  verdict(name + ".tree-selects-inspector", picked && named.ok, { key, shown: named.value });
  for (const [index, view] of views.entries()) {
    const after = await look(view);
    verdict(name + ".tree-selects-" + view.window, w.selectionShown(before[index]!, after, fill(view.id, key!)), { before: before[index], after });
  }
  const refused = async (label: string, available: () => Promise<boolean>, act: () => Promise<unknown>) => {
    await select(variant, key!);
    await dismissNotices();
    const usable = await available();
    if (usable) await act();
    const told = usable ? await notice(variant.excludedNotice.code) : null;
    await sleep(cases.pauseHoldMs);
    await select(variant, key!);
    const after = await facts(variant);
    const countAfter = await pinned(variant);
    verdict(name + "." + label, w.excludedPinRefused(held, after, count, countAfter, usable, told, variant.excludedNotice, locale()), { held, after, count, countAfter, usable, told });
  };
  const button = fill(variant.inspector.pin, tiles[0]!);
  await select(variant, key!);
  const listed = await inspector();
  verdict(name + ".excluded-shown-unavailable", w.unavailableShown(listed, variant.unavailable, await offered(button), locale()), { rows: listed.map(item => item.text) });
  await refused("excluded-tile-refused", () => offered(button), () => press(cases.panels.inspection, button));
  if (variant.keyboard.family === "grid") await refused("excluded-digit-refused", async () => true, () => page.keyboard.press(cases.chords.grid.pin));
  if (verdict(name + ".undo-pressed", await historyControl("undo"))) {
    await select(variant, key!);
    const back = await settledFacts(variant, value => value?.state !== "pinned");
    verdict(name + ".restriction-back-after-undo", back !== null && (back.state === "restricted" || back.state === "collapsed"), { back });
  }
  await select(variant, key!);
  await press(cases.panels.inspection, variant.inspector.release);
}

/** 🧱️ One excluded target among several selected slots refuses the whole pin. */
async function severalTargetsCheck(variant: Variant): Promise<void> {
  const name = variant.variant + ".pin-several." + locale();
  if (!verdict(name + ".example", await loadExample(variant, variant.handExample))) return;
  const chosen = await openKeys(variant, 2);
  if (!verdict(name + ".two-open-slots", chosen.length === 2, { chosen })) return;
  await select(variant, chosen[0]!);
  const tiles = await tileNames(variant);
  if (!verdict(name + ".one-restricted", tiles.length >= 2 && await press(cases.panels.inspection, fill(variant.inspector.toggle, tiles[0]!)), { tiles })) return;
  await settledFacts(variant, value => value?.state === "restricted" || value?.state === "collapsed");
  const each = async () => {
    const list: (w.Facts | null)[] = [];
    for (const key of chosen) list.push(await select(variant, key) === key ? await facts(variant) : null);
    return list;
  };
  const before = await each();
  const count = await pinned(variant);
  const button = fill(variant.inspector.pin, tiles[0]!);
  const refused = async (label: string, available: () => Promise<boolean>, act: () => Promise<unknown>, affected = 1) => {
    if (!verdict(name + "." + label + "-selected", await selectBoth(variant, chosen), { chosen })) return;
    await dismissNotices();
    const usable = await available();
    if (usable) await act();
    const told = usable ? await notice(variant.excludedNotice.code) : null;
    await sleep(cases.pauseHoldMs);
    const after = await each();
    const countAfter = await pinned(variant);
    verdict(name + "." + label, w.excludedBatchRefused(before, after, count, countAfter, usable, told, variant.excludedNotice, locale(), affected), { before, after, count, countAfter, usable, told });
  };
  await refused("button-refused-whole", () => offered(button), () => press(cases.panels.inspection, button));
  if (variant.keyboard.family === "grid") {
    await refused("digit-refused-whole", async () => true, () => page.keyboard.press(cases.chords.grid.pin));
    await select(variant, chosen[1]!);
    if (verdict(name + ".both-restricted", await press(cases.panels.inspection, fill(variant.inspector.toggle, tiles[0]!)))) {
      await settledFacts(variant, value => value?.state === "restricted" || value?.state === "collapsed");
      before.splice(0, before.length, ...await each());
      await refused("digit-refused-both", async () => true, () => page.keyboard.press(cases.chords.grid.pin), 2);
      await select(variant, chosen[1]!);
      await press(cases.panels.inspection, variant.inspector.release);
    }
  }
  await select(variant, chosen[0]!);
  await press(cases.panels.inspection, variant.inspector.release);
}

/** 🧯️ The own document of the cases, an example grown by free slots and an odd ring, stops at a backtrack budget of zero and keeps what it decided. */
async function backtrackLimitCheck(variant: Variant): Promise<void> {
  const own = variant.backtrackLimit;
  if (!own) return;
  const name = variant.variant + ".backtrack-limit." + locale();
  if (!verdict(name + ".example", await loadExample(variant, own.example))) return;
  for (const [index, entry] of own.forms.entries()) {
    const before = (await ledger()).length;
    const sent = await form(variant, entry);
    if (!verdict(name + ".author." + index + "." + entry.action, sent && (await waitUntil(ledger, list => list.length === before + 1, 60000, 500)).ok, { entry })) return;
  }
  const scope = await startFill(variant);
  if (!verdict(name + ".starts", scope !== null)) return;
  const ended = await until(run => done(run) || run.state === "ready", cases.timeoutMs);
  await panel(cases.panels.toolRun);
  const said = await page.locator('[data-slot="panel"][id="framework.panelTab.' + cases.panels.toolRun + '"]').first().innerText({ timeout: 5000 }).catch(() => "");
  if (ended?.state === "ready") await control("toolRunFinalize", scope!);
  await until(done, 30000);
  const kept: (w.Facts | null)[] = [];
  for (const key of own.kept) kept.push(await select(variant, key) === key ? await settledFacts(variant, w.collapsedByHand) : null);
  verdict(name + ".keeps-decided", w.keptAtBacktrackLimit(ended, kept, own.total, said, own.words, locale()), { ended, kept, said });
}

/** 🫙️ Collapse selected with nothing selected reports the missing selection before anything else. */
async function collapseNothingCheck(variant: Variant): Promise<void> {
  const name = variant.variant + ".collapse-nothing." + locale();
  if (!verdict(name + ".example", await loadExample(variant, variant.handExample))) return;
  const previous = (await readRun())?.scope ?? null;
  const before = await still(variant);
  await clearSelection(variant);
  await activate(variant.views[0]!);
  await dismissNotices();
  await page.keyboard.press(g.playwrightChord(cases.chords.collapse, mod));
  const told = await notice(variant.missing.code);
  await sleep(cases.pauseHoldMs);
  const run = (await readRun())?.scope ?? null;
  const after = await still(variant);
  verdict(name + ".names-missing-selection", w.refusedEmpty(told, variant.missing, locale(), previous, run, before, after), { told, previous, run, before, after });
}

/** 🏔️ The grown document takes select all, and loading an example over it is one step that undoes and redoes. */
async function largeDocumentCheck(variant: Variant, total: number, large: string): Promise<void> {
  const name = variant.variant + ".large." + locale();
  await clearSelection(variant);
  const hidden = await masked(variant);
  await activate(variant.views[0]!);
  await dismissNotices();
  await page.keyboard.press(mod + "+a");
  const refused = variant.selectionLimit !== null && total - hidden > variant.selectionLimit.cells;
  const told = refused ? await notice(variant.selectionLimit!.code) : null;
  const counted = refused ? null : await awaitMany(variant, total - hidden);
  verdict(name + ".select-all", w.largeSelection(counted, total, hidden, variant.selectionLimit, told), { counted, total, hidden, told });
  const other = variant.examples.ids.find(id => id !== variant.handExample)!;
  if (!verdict(name + ".example-loads", await loadExample(variant, other), { other })) return;
  const loaded = (await waitUntil(async () => (await summary(variant)).text, text => text !== "" && text !== large, 30000, 500)).value;
  if (!verdict(name + ".undo-pressed", await historyControl("undo"))) return;
  const undone = await waitUntil(async () => (await summary(variant)).text, text => text === large, 60000, 500);
  if (!verdict(name + ".redo-pressed", undone.ok && await historyControl("redo"), { large, undone: undone.value })) return;
  const redone = await waitUntil(async () => (await summary(variant)).text, text => text === loaded, 60000, 500);
  verdict(name + ".example-is-one-undo-step", w.undoRedo(large, loaded, undone.value, redone.value), { large, loaded, undone: undone.value, redone: redone.value });
}

/** 🧪️ Pin pairs that cannot hold: learned-pattern gaps for the bitmap, otherwise every tile pair on neighbouring slots. */
async function contradictionCheck(variant: Variant): Promise<void> {
  const name = variant.variant + ".contradiction." + locale();
  if (!verdict(name + ".example", await loadExample(variant, variant.contradictionExample))) return;
  const gaps = variant.layout.kind === "pixels" ? g.forbiddenPairs(g.bitmapSample(exampleFile(variant, variant.contradictionExample, ".dsl.semio"))).slice(0, 6) : [];
  const [key] = await openKeys(variant, 1);
  if (!verdict(name + ".target", key !== undefined)) return;
  await select(variant, key!);
  const tiles = await tileNames(variant);
  const attempts = variant.layout.kind === "pixels"
    ? gaps.map(gap => ({ tiles: [String(gap.first), String(gap.second)], steps: [...Array(gap.dx).fill("neighbour.Right"), ...Array(gap.dy).fill("neighbour.Below")] }))
    : tiles.flatMap(first => tiles.map(second => ({ tiles: [first, second], steps: [""] })));
  for (const attempt of attempts.slice(0, 16)) {
    if (cancelled.aborted || !(await loadExample(variant, variant.contradictionExample))) break;
    if (await select(variant, key!) !== key || !(await press(cases.panels.inspection, fill(variant.inspector.pin, attempt.tiles[0]!)))) continue;
    await select(variant, key!);
    let second: string | null = key!;
    if (variant.graph) {
      const near = (await inspector()).flatMap(row => /neighbour\./u.test(row.id) ? /(?:→|:)\s*(\S+)\s*$/u.exec(row.label)?.[1] ?? [] : []);
      second = near[0] ? await select(variant, near[0]) : null;
    } else for (const step of attempt.steps) second = second === null ? null : await neighbour(variant, step);
    const pressed = second !== null && second !== key && await press(cases.panels.inspection, fill(variant.inspector.pin, attempt.tiles[1]!));
    const broken = pressed ? await settledFacts(variant, w.contradictionShown) : null;
    if (!w.contradictionShown(broken)) continue;
    verdict(name + ".shown-at-slot", broken!.key === second || broken!.key === key, { attempt, broken });
    if (variant.graphStatus) {
      const sample = await idleGraph(variant);
      verdict(name + ".shown-in-graph-window", w.graphContradiction(sample, lineOf(variant, sample), variant.graphStatus.contradiction, locale()), { sample });
      await select(variant, broken!.key);
    }
    await press(cases.panels.inspection, variant.inspector.release);
    const healed = await settledFacts(variant, value => value !== null && value.state !== "contradiction");
    verdict(name + ".recovered", w.contradictionRecovered(broken, healed), { broken, healed });
    return;
  }
  verdict(name + ".shown-at-slot", false, { attempts: attempts.slice(0, 16) });
}

async function graphSample(variant: Variant, run: w.Run): Promise<w.GraphSample> {
  const view = variant.views[0]!;
  await activate(view);
  const [status, nodes] = await surface(view).evaluate(element => [
    element.getAttribute("data-status-json") ?? element.querySelector("[data-status-json]")?.getAttribute("data-status-json") ?? "",
    JSON.stringify(Object.fromEntries([...element.querySelectorAll("[data-graph-outline-node]")].map(node => [node.getAttribute("data-graph-outline-node"), node.querySelector("button")?.textContent ?? ""]))),
  ]);
  const caption = variant.graphStatus ? page.locator('[data-ui-node-key$="' + variant.graphStatus.line + '"]').first() : null;
  const line = caption && await caption.count() ? (await caption.innerText({ timeout: 5000 })).replace(/\s+/gu, " ") : "";
  return { decided: run.decided, status: status ? JSON.parse(status) : null, nodes: nodes === "{}" ? "" : nodes!, line };
}

const lineOf = (variant: Variant, sample: w.GraphSample) => w.runLine(sample.line, variant.graphStatus!, locale());

/** 📰️ The graph window of an editor with a status line, read without a run. */
async function idleGraph(variant: Variant): Promise<w.GraphSample> {
  await closePanels();
  return graphSample(variant, { state: "other", decided: 0, total: 0, steps: 0 });
}

async function keepShown(variant: Variant): Promise<boolean> {
  await clearSelection(variant);
  return variant.keep.kind === "command" ? form(variant, { action: variant.keep.verb, args: {} }) : press(cases.panels.inspection, variant.keep.key);
}

/** 🏋️ Grows a fresh document until a run is long enough to pause, then returns that paused run. */
async function pausedWorkload(variant: Variant): Promise<{ scope: string; run: w.Run; untouched: w.Still; size: number[] } | null> {
  for (let attempt = 0; attempt < 3 && !cancelled.aborted; attempt += 1) {
    if (!(await loadExample(variant, variant.handExample))) return null;
    const example = await sizes(variant);
    const size = g.workloadSize(example, cases.maxSteps, attempt, variant.workload.floor);
    const entries: w.Form[] = variant.graph
      ? Array.from({ length: size[0]! - example[0]! }, (_, index) => ({ action: variant.workload.action, args: { id: "bulk-" + locale() + "-" + String(index).padStart(3, "0"), x: String((index % 16) * 2), y: String(10 + Math.floor(index / 16) * 2), width: "1", height: "1" } }))
      : [{ action: variant.workload.action, args: Object.fromEntries(variant.workload.axes.map((axis, index) => [axis, String(size[index])])) }];
    const archive = variant.graph && process.env.WFC_CONTROL_ARCHIVES ? join(process.env.WFC_CONTROL_ARCHIVES, variant.variant + "-" + size[0] + ".semio-archive") : null;
    if (archive) { if (!(await importDocument(archive, variant.variant + ".control-workload"))) return null; }
    else for (const entry of entries) if (!(await form(variant, entry))) { verdict(variant.variant + ".solve.workload-form", false, { entry }); return null; }
    const untouched = await still(variant);
    const scope = await startFill(variant);
    if (scope === null) return null;
    await control("toolRunPause", scope);
    const run = await until(value => value.state === "paused" || value.state === "ready" || done(value));
    if (run?.state === "paused" && run.decided < run.total) return { scope, run, untouched, size };
    await control("toolRunAbort", scope);
  }
  return null;
}

async function solveCheck(variant: Variant): Promise<void> {
  const name = variant.variant + ".solve." + locale();
  if (!verdict(name + ".example", await loadExample(variant, variant.handExample))) return;
  const free = await pinned(variant);
  const empty = await picture(variant);
  if (!verdict(name + ".preview-visible-before", empty !== null)) return;
  const edits = (await ledger()).length;
  const complete = await startFill(variant);
  const decided = complete === null ? null : await finish(complete);
  if (!verdict(name + ".completes", decided !== null && decided > 0, { decided })) return;
  const solved = await picture(variant);
  verdict(name + ".run-is-read-only", (await ledger()).length === edits, { edits });
  await panel(cases.panels.toolRun);
  await control("toolRunDismiss", complete!);
  const removed = await waitUntil(() => page.locator('[data-ui-node-key="' + complete + '.status"]').count(), count => count === 0, 10000, 200);
  const retained = await picture(variant);
  verdict(name + ".dismiss-keeps-preview", w.dismissedKeepsPreview(removed.ok, solved, retained), { solved, retained });
  if (verdict(name + ".seed-form", await form(variant, { action: "change-seed", args: { seed: "4001" } }))) {
    const edited = await waitUntil(() => picture(variant), value => value !== null && value !== solved, 30000, 500);
    const again = await startFill(variant);
    if (again !== null) await finish(again);
    const redrawn = await picture(variant);
    verdict(name + ".edit-hides-solution-and-refill-renders", w.refilled(solved, edited.value ?? null, redrawn), { solved, edited: edited.value, redrawn });
  }
  for (const view of variant.views.filter(item => item.needsSolve)) {
    await clearSelection(variant);
    const before = await look(view);
    await select(variant, (await slotKeys(variant))[0]!);
    const after = await look(view);
    verdict(name + ".shown-in." + view.window, before !== null && after !== null && before !== after, { before, after });
  }
  const held = await keepShown(variant) ? (await waitUntil(() => pinned(variant), value => value !== null && value > free!, 30000, 500)).value : null;
  verdict(name + ".keep-preview", w.keptPreview(free, held, decided!), { free, held, decided });
  if (verdict(name + ".keep-undo-pressed", await historyControl("undo"))) verdict(name + ".keep-is-one-undo-step", (await waitUntil(() => pinned(variant), value => value === free, 30000, 500)).ok);

  const work = await pausedWorkload(variant);
  if (!verdict(name + ".workload-paused", work !== null)) return;
  const { scope, untouched } = work!;
  try {
    verdict(name + ".workload-size", w.workloadShown(work!.run.total, work!.size), { total: work!.run.total, size: work!.size });
    await sleep(cases.pauseHoldMs);
    const again = await readRun();
    if (!verdict(name + ".pause-holds", w.heldPause(work!.run, again), { paused: work!.run, again })) return;
    const sample = async (run: w.Run): Promise<w.Sample> => ({ decided: run.decided, total: run.total, steps: run.steps, picture: await picture(variant) });
    const samples = [await sample(again!)];
    const graphs: w.GraphSample[] = variant.graph ? [await graphSample(variant, again!)] : [];
    let current: w.Run = again!;
    for (let turn = 0; turn < cases.maxSteps && !cancelled.aborted && (samples.length < 3 || samples.at(-1)!.decided === samples[0]!.decided); turn += 1) {
      await control("toolRunStep", scope);
      const next = await until(run => run.state === "paused" && run.steps > current.steps);
      if (!verdict(name + ".single-step." + turn, w.singleStep(current, next), { current, next })) return;
      current = next!;
      samples.push(await sample(current));
      if (variant.graph) graphs.push(await graphSample(variant, current));
    }
    verdict(name + ".live-candidates-per-step", w.liveSteps(samples), { samples });
    const slots = variant.graph ? (await slotRects()).map(rect => rect.id) : [];
    if (variant.graph) verdict(name + ".graph-window-shows-run", w.graphRunShown(graphs, slots), { graphs: graphs.map(row => ({ decided: row.decided, status: row.status })) });
    const words = variant.graphStatus;
    if (words) {
      verdict(name + ".graph-line-follows-run", w.runLinesFollow(graphs.map(row => lineOf(variant, row)), slots), { lines: graphs.map(row => row.line) });
      verdict(name + ".graph-nodes-say-state", w.nodesStated(graphs.at(-1)!.nodes, slots, words.states, words.decided, locale()), { nodes: graphs.at(-1)!.nodes });
    }
    await control("toolRunResume", scope);
    const later = await until(run => run.state !== "paused" && run.steps > current.steps);
    verdict(name + ".resume", w.resumed(current, later), { current, later });
    await control("toolRunAbort", scope);
    const aborted = await until(done);
    const after = await still(variant);
    verdict(name + ".cancel-leaves-document-and-preview", w.cancelledCleanly(aborted, untouched, after), { aborted, untouched, after });
    if (variant.graph) {
      const cleared = await graphSample(variant, aborted!);
      verdict(name + ".graph-window-cleared", w.graphRunCleared(cleared.status), { status: cleared.status });
      if (words) verdict(name + ".graph-line-leaves-run", !["solving", "paused", undefined].includes(lineOf(variant, cleared)?.phase), { line: cleared.line });
    }
    const fresh = await startFill(variant);
    if (fresh !== null) await control("toolRunAbort", fresh);
    const stopped = fresh === null ? null : await until(done);
    const untouchedStill = await still(variant);
    verdict(name + ".cancel-at-start", w.cancelledCleanly(stopped, after, untouchedStill), { stopped, after, untouchedStill });
    await largeDocumentCheck(variant, work!.size.reduce((product, axis) => product * axis, 1), after.summary);
  } finally {
    const run = await readRun().catch(() => null);
    if (run && !done(run)) await control("toolRunAbort", run.scope).catch(() => false);
  }
}

/** 🕸️ Digest of every public virtual slot row, independent of the graph camera. */
async function slotGeometry(variant: Variant, total: number): Promise<string | null> {
  if (!(await panel(cases.panels.artifact))) return null;
  const key = slotWindowKey(variant.variant as "wfc2d" | "wfc3d");
  const root = page.locator('[id="framework.panelTab.' + cases.panels.artifact + '"]');
  const section = root.locator('[data-slot="tree-section-row"][id="panel:framework.panel.artifact/' + key + '"]');
  if (await section.getAttribute("aria-expanded", { timeout: 5000 }) === "false") await section.click({ timeout: 5000 });
  const list = root.locator('[data-tree-window-key="' + key + '"]');
  if (!(await waitUntil(() => list.count(), count => count === 1, 15000, 200)).ok) return null;
  const seen = new SlotWitness(variant.variant === "wfc2d" ? 2 : 3, total);
  for (let turn = 0; turn < 1024 && !cancelled.aborted; turn += 1) {
    seen.add(await list.evaluate(readSlotRows));
    const missing = seen.firstMissing();
    if (missing === null) return hash(JSON.stringify(seen.complete()));
    await list.evaluate((element, share) => {
      let parent = element.parentElement;
      while (parent && !(/^(auto|scroll)$/u.test(getComputedStyle(parent).overflowY) && parent.scrollHeight > parent.clientHeight)) parent = parent.parentElement;
      if (!parent) return;
      const box = element.getBoundingClientRect();
      parent.scrollTop += box.top - parent.getBoundingClientRect().top + box.height * share - parent.clientHeight / 3;
      parent.dispatchEvent(new Event("scroll"));
    }, missing / total);
    await sleep(150);
  }
  return null;
}

const tile = async () => w.tileRow(await rows(cases.panels.artifact), "scenario-tile", "Scenario");

async function persisted(variant: Variant): Promise<{ drawn: (string | null)[]; tile: w.Row | null }> {
  const [count] = variant.graph ? await sizes(variant) : [0];
  const drawn = [(await summary(variant)).text, await picture(variant)];
  if (variant.graph) drawn.push(await slotGeometry(variant, count!));
  else { const view = variant.views[0]!; const seen = await look(view); drawn.push(typeof seen === "string" ? seen : JSON.stringify(seen)); }
  if (variant.pinnedTree) drawn.push((await pinnedKeys()).join());
  return { drawn, tile: variant.authorForms.some(entry => entry.action === "create-tile") ? await tile() : null };
}

/** 🔁️ Authored edits, tile media and kept pins survive a reload from the same folder; the run does not. */
async function reloadCheck(variant: Variant): Promise<void> {
  const name = variant.variant + ".reload." + locale();
  for (const [index, entry] of variant.authorForms.entries()) {
    const before = (await ledger()).length;
    const sent = await form(variant, entry);
    const listed = await waitUntil(ledger, list => list.length === before + 1, 180000, 500);
    if (!verdict(name + ".author." + index + "." + entry.action, sent && listed.ok, { entry, before })) return;
  }
  const tiled = variant.authorForms.some(entry => entry.action === "create-tile");
  if (tiled) verdict(name + ".tile-media-listed", (await tile()) !== null);
  const complete = await startFill(variant);
  const solved = complete !== null && await finish(complete) !== null;
  const free = await pinned(variant);
  verdict(name + ".kept-before-reload", solved && await keepShown(variant) && (await waitUntil(() => pinned(variant), value => value !== null && value > free!, 90000, 500)).ok);
  const archiveId = (response: Response) => {
    const url = new URL(response.url());
    return response.status() === 200 && response.request().method() === "GET" && url.pathname === "/semio-backbone" ? url.searchParams.get("documentId") : null;
  };
  const folder = join(OUT, "wfc-folder-" + variant.variant + "-" + stamp + "-" + locale());
  mkdirSync(folder, { recursive: true });
  const written = page.waitForResponse(response => archiveId(response) !== null, { timeout: 30000 }).catch(() => null);
  const attached = await attachFolder(folder);
  const files = await waitUntil(async () => readdirSync(folder), names => names.length > 0, 30000);
  const saved = await written;
  const document = saved === null ? null : archiveId(saved);
  if (!verdict(name + ".folder-written", attached.card && attached.attachButton && files.ok && document !== null, { attached, files: files.value, document })) return;
  const before = await persisted(variant);
  const history = await ledger();
  await panel(cases.panels.toolRun);
  const prior = await readRun();
  setExpectedReloads(expectedReloads + 1);
  setProbeReloadAt(Date.now());
  const reread = page.waitForResponse(response => archiveId(response) === document, { timeout: 180000 }).catch(() => null);
  await page.reload({ waitUntil: "domcontentloaded", timeout: 90000 });
  const booted = await waitForBoot("WFC persisted reload", 30, 1);
  const reconnect = page.locator('[data-semio-folder-reconnect="offered"] [id="s-folder-reconnect"]');
  const offered = await waitUntil(() => reconnect.isVisible(), visible => visible, 8000, 100);
  if (offered.ok) await reconnect.click({ timeout: 5000 }).catch(async () => { await reconnect.focus(); await page.keyboard.press("Enter"); });
  if (!verdict(name + ".same-folder-reopened", booted && (await reread) !== null, { document, offered: offered.ok })) return;
  const restored = await waitUntil(ledger, list => w.historyRestored(history, list), 180000, 500);
  verdict(name + ".authored-history-survives", restored.ok, { history, restored: restored.value });
  const after = await waitUntil(() => persisted(variant), value => w.reloadedSame(before.drawn, value.drawn), 90000, 1000);
  verdict(name + ".document-preview-and-geometry-survive", after.ok, { before: before.drawn, after: after.value?.drawn });
  if (tiled) verdict(name + ".tile-media-survives", w.tileRestored(before.tile, after.value?.tile ?? null), { before: before.tile, after: after.value?.tile });
  if (variant.layout.kind === "pixels") verdict(name + ".pinned-canvas-painted", await painted(variant.views[0]!));
  await panel(cases.panels.toolRun);
  const reset = await waitUntil(readRun, run => run === null, 10000, 100);
  verdict(name + ".tool-run-reset", prior !== null && reset.ok, { prior });
}

async function painted(view: Window): Promise<boolean> {
  await activate(view);
  return surface(view).evaluate(root => {
    const canvas = root instanceof HTMLCanvasElement ? root : root.querySelector("canvas");
    if (!canvas || !canvas.width || !canvas.height) return false;
    const copy = document.createElement("canvas");
    copy.width = canvas.width;
    copy.height = canvas.height;
    const context = copy.getContext("2d")!;
    context.drawImage(canvas, 0, 0);
    const pixels = context.getImageData(0, 0, copy.width, copy.height).data;
    return pixels.some((value, index) => value !== pixels[index % 4]);
  });
}

async function importDocument(path: string, purpose: string): Promise<boolean> {
  page.on("console", message => {
    if (/archive load made no progress|folder read-back could not be restored|plugin\.document-load\.failed|DocumentArchiveFaultError/u.test(message.text())) appendFileSync(join(OUT, `archive-${purpose}-${stamp}-${currentLocale}.ndjson`), JSON.stringify({ type: message.type(), text: message.text() }) + "\n");
  });
  const filename = path.split(/[\\/]/u).at(-1)!;
  await closePanels();
  await page.keyboard.press(mod + "+p");
  const input = page.locator("[role=dialog] [data-slot=command-input]").first();
  await input.fill(locale() === "de" ? "Dokument importieren" : "Import Document");
  const chooser = page.waitForEvent("filechooser", { timeout: 20000 }).catch(() => null);
  if (await clickUncovered(page, '[data-command-item-id$="editor.importArtifactDocument"]') !== "ok") await input.press("Enter");
  const picker = await chooser;
  if (!verdict(purpose + ".public-import", picker !== null) || picker === null) return false;
  await picker.setFiles(path);
  const outcome = await waitUntil(() => page.evaluate(importNoticeOutcome, { filename, locale: currentLocale }), value => value !== null, 90000, 175);
  return verdict(purpose + ".opened-as-document", outcome.ok && outcome.value === "opened", { filename, outcome: outcome.value });
}

/** 📦️ Replays an exported browser archive when one is named. */
async function archiveCheck(variant: Variant): Promise<void> {
  const path = process.env.WFC_ARCHIVE_REPLAY;
  if (!path || !(await importDocument(path, variant.variant + ".archive"))) return;
  const restored = await waitUntil(ledger, list => list.length >= 2, 20000);
  verdict(variant.variant + ".archive.authored-history", restored.ok, { actual: restored.value });
}

const section = async (variant: Variant) => (await inspector()).filter(item => item.id.includes(variant.inspector.root) && !/legend\./u.test(item.id)).map(item => item.text).join("\n");

const annotations = () => page.evaluate(() => [...document.querySelectorAll("li[data-annotation-id]")].map(node => ({ id: node.getAttribute("data-annotation-id")!, text: node.textContent ?? "" })));

/** 🗺️ What the graph or board windows say about one slot; canvas editors give the picture digest. */
async function boardTexts(variant: Variant, key: string): Promise<{ board: string | null; lines: string[] }> {
  if (!variant.graph) return { board: await picture(variant), lines: [] };
  const sample = await graphSample(variant, { state: "other", decided: 0, total: 0, steps: 0 });
  const node = (sample.nodes ? JSON.parse(sample.nodes) as Record<string, string> : {})[key] ?? null;
  return { board: node, lines: [...node === null ? [] : [node], ...(await annotations()).filter(item => item.id.endsWith(":" + key)).map(item => item.text)] };
}

/** 👁️ Inspector, graph or board of the current selection, read without a click, with the count words of both checked. */
async function sight(variant: Variant, name: string): Promise<w.Sight> {
  const text = await section(variant);
  const key = await heading(variant);
  const read = await facts(variant);
  const seen = key === null ? { board: variant.graph ? null : await picture(variant), lines: [] } : await boardTexts(variant, key);
  if (!w.countWordsAgree(text.split("\n"), seen.lines, read?.count ?? null)) verdict(name + ".count-words-agree", false, { text, board: seen.lines, count: read?.count });
  return { key, text, state: read?.state ?? null, count: read?.count ?? null, board: seen.board };
}

/** 🛰️ On a grown document the inspector follows the running solve, for one and several slots, until cancel, keep or discard. */
async function inspectorFollowsCheck(variant: Variant): Promise<void> {
  const name = variant.variant + ".follow." + locale();
  const work = await pausedWorkload(variant);
  if (!verdict(name + ".workload", work !== null)) return;
  await control("toolRunAbort", work!.scope);
  await until(done);
  const [key, other] = await openKeys(variant, 2);
  if (!verdict(name + ".two-open-slots", key !== undefined && other !== undefined)) return;
  const idle = async (chosen: string) => { await select(variant, chosen); return section(variant); };
  const before = { [key!]: await idle(key!), [other!]: await idle(other!) };
  try {
    await select(variant, key!);
    const scope = await startFill(variant);
    if (!verdict(name + ".starts", scope !== null)) return;
    const live: w.Sight[] = [];
    const ends = Date.now() + cases.timeoutMs;
    while (!cancelled.aborted && Date.now() < ends && !w.inspectorFollowed(before[key!]!, live, key!)) {
      const run = await readRun();
      if (run === null || run.state !== "running") break;
      const next = await sight(variant, name);
      if (next.text !== live.at(-1)?.text) live.push(next);
    }
    verdict(name + ".changes-while-running", w.inspectorFollowed(before[key!]!, live, key!), { key, before: before[key!], live });
    await control("toolRunPause", scope!);
    if (!verdict(name + ".paused", (await until(run => run.state === "paused" || run.state === "ready"))?.state === "paused")) return;
    const stepped = async (turns: number) => {
      const seen = [await sight(variant, name)];
      for (let turn = 0; turn < turns && !cancelled.aborted; turn += 1) {
        const current = await readRun();
        if (current?.state !== "paused") break;
        await control("toolRunStep", scope!);
        await until(run => run.state !== "paused" || run.steps > current.steps);
        seen.push(await sight(variant, name));
      }
      return seen;
    };
    const steps = await stepped(cases.maxSteps >> 1);
    verdict(name + ".matches-board", variant.mirror ? steps.every(row => w.mirrored(row, variant.mirror!, locale())) : w.boardRepainted(steps), { steps });
    await select(variant, other!);
    const moved = await sight(variant, name);
    verdict(name + ".follows-new-selection", moved.key === other && (!variant.mirror || w.mirrored(moved, variant.mirror, locale())), { other, moved });
    if (verdict(name + ".several-selected", await selectBoth(variant, [key!, other!]))) {
      const several = await stepped(2);
      verdict(name + ".several-shown", several.every(row => row.text !== "" && row.key === null) && (await many(variant)) === "2", { several: several.map(row => row.text) });
    }
    await select(variant, key!);
    const running = await section(variant);
    await control("toolRunAbort", scope!);
    await until(done);
    const cleared = await section(variant);
    verdict(name + ".cancel-removes-section", w.sectionGone(before[key!]!, running, cleared), { before: before[key!], running, cleared });

    const complete = await startFill(variant);
    if (!verdict(name + ".completes", complete !== null && (await until(run => run.state === "ready" || done(run), cases.timeoutMs))?.state === "ready")) return;
    const finished = await section(variant);
    await sleep(cases.pauseHoldMs);
    const held = await section(variant);
    verdict(name + ".last-state-stays", w.sectionStays(before[key!]!, finished, held), { finished, held });
    await control("toolRunAbort", complete!);
    await until(done);
    const discarded = await section(variant);
    verdict(name + ".discard-removes-section", w.sectionGone(before[key!]!, finished, discarded), { before: before[key!], finished, discarded });

    const again = await startFill(variant);
    if (again === null || await finish(again) === null) { verdict(name + ".completes-again", false); return; }
    await select(variant, key!);
    const final = await section(variant);
    const kept = await keepShown(variant) && await select(variant, key!) === key ? await settledFacts(variant, value => value?.state === "pinned") : null;
    verdict(name + ".keep-ends-last-state", kept?.state === "pinned" && await section(variant) !== final, { final, kept });
    await historyControl("undo");
  } finally {
    const run = await readRun().catch(() => null);
    if (run && !done(run)) await control("toolRunAbort", run.scope).catch(() => false);
  }
}

/** 🗝️ The legend of the 3D editors, without a selection. */
async function legendCheck(variant: Variant): Promise<void> {
  if (!variant.legend) return;
  const name = variant.variant + ".legend." + locale();
  if (!verdict(name + ".example", await loadExample(variant, variant.handExample))) return;
  await clearSelection(variant);
  const listed = await inspector();
  verdict(name + ".shown", w.legendShown(listed, variant.legend, locale()), { labels: listed.map(item => item.label) });
}

/** 🪧️ The names of selected slots are readable in the graph and in the preview. */
async function selectedNamesCheck(variant: Variant): Promise<void> {
  if (!variant.names) return;
  const name = variant.variant + ".names." + locale();
  if (!verdict(name + ".example", await loadExample(variant, variant.handExample))) return;
  const chosen = await openKeys(variant, 2);
  if (!verdict(name + ".selected", chosen.length === 2 && await selectBoth(variant, chosen), { chosen })) return;
  const nodes: string[] = [];
  for (const key of chosen) nodes.push((await boardTexts(variant, key)).board ?? "");
  verdict(name + ".in-graph", w.namesShown(nodes, chosen), { chosen, nodes });
  if (variant.layout.kind === "orbit") {
    await activate(variant.views[variant.preview]!);
    const labels = (await annotations()).map(item => item.text);
    verdict(name + ".in-preview", w.namesShown(labels, chosen), { chosen, labels });
  }
}

/** 📡️ Records time and size of every message between page and workers, from the next load on. */
async function meterWorkers(): Promise<boolean> {
  await page.addInitScript(() => {
    const traffic: { at: number; out: boolean; bytes: number }[] = [];
    const size = (value: unknown): number => value instanceof ArrayBuffer || ArrayBuffer.isView(value) ? value.byteLength : typeof value === "string" ? value.length : value && typeof value === "object" ? Object.values(value).reduce<number>((sum, item) => sum + size(item), 0) : 0;
    Object.assign(window, { __wfcTraffic: traffic, Worker: class extends Worker {
      constructor(...args: ConstructorParameters<typeof Worker>) { super(...args); this.addEventListener("message", event => traffic.push({ at: performance.now(), out: false, bytes: size(event.data) })); }
      postMessage(message: unknown, options?: unknown): void { traffic.push({ at: performance.now(), out: true, bytes: size(message) }); super.postMessage(message, options as StructuredSerializeOptions); }
    } });
  });
  setExpectedReloads(expectedReloads + 1);
  setProbeReloadAt(Date.now());
  await page.reload({ waitUntil: "domcontentloaded", timeout: 90000 });
  return waitForBoot("WFC measurement reload", 30, 1);
}

/** 🖱️ Clicks one run control inside the page and waits there for its effect and the painted frame. */
const timedControl = (scope: string, action: string, watched: string, prefixes: string[], timeoutMs: number) => page.evaluate(async ({ scope, action, watched, prefixes, timeoutMs }) => {
  const node = (part: string) => document.querySelector('[data-ui-node-key="' + scope + "." + part + '"]');
  const read = () => (node(watched) ?? node("progress"))?.textContent?.trim() ?? "";
  const frame = () => new Promise<number>(resolve => requestAnimationFrame(resolve));
  const button = node(action);
  const target = button?.querySelector<HTMLElement>("button") ?? button as HTMLElement | null;
  if (!target) return null;
  const first = read();
  let longest = 0, last = performance.now();
  const clicked = last;
  target.click();
  while (performance.now() - clicked < timeoutMs) {
    const now = await frame();
    longest = Math.max(longest, now - last);
    last = now;
    const text = read();
    if (prefixes.length ? prefixes.some(prefix => text.startsWith(prefix)) : text !== first) {
      const painted = await frame();
      longest = Math.max(longest, painted - last);
      const traffic = (window as unknown as { __wfcTraffic?: { at: number; out: boolean; bytes: number }[] }).__wfcTraffic ?? [];
      return { clicked, painted, ms: painted - clicked, longest, traffic: traffic.filter(row => row.at >= clicked && row.at <= painted) };
    }
  }
  return null;
}, { scope, action, watched, prefixes, timeoutMs });

/** 📏️ Cost of visible steps and of cancel on large 3D documents, written as JSON; only cancel passes or fails. */
async function measureCheck(variant: Variant): Promise<void> {
  const plan = variant.measure;
  if (!plan || locale() !== "en" || process.env.WFC_MEASURE === "off") return;
  const name = variant.variant + ".measure";
  if (!verdict(name + ".metered", await meterWorkers())) return;
  const rows: unknown[] = [];
  const out = join(OUT, "wfc-measure-" + variant.variant + "-" + stamp + ".json");
  const note = (row: unknown) => { rows.push(row); writeFileSync(out, JSON.stringify({ variant: variant.variant, rows }, null, 2)); };
  for (const edge of cases.measure.edges) {
    if (cancelled.aborted) break;
    const cells = edge ** 3;
    if (plan.slots !== null && cells > plan.slots) { note({ edge, cells, skipped: "above the editor limit of " + plan.slots + " slots" }); continue; }
    if (plan.archive) {
      const archive = process.env.WFC_CONTROL_ARCHIVES ? join(process.env.WFC_CONTROL_ARCHIVES, variant.variant + "-" + cells + ".semio-archive") : null;
      if (archive === null || !existsSync(archive)) { note({ edge, cells, skipped: "no archive of this size in WFC_CONTROL_ARCHIVES" }); continue; }
      if (!(await importDocument(archive, variant.variant + ".measure-" + cells))) { note({ edge, cells, skipped: "import failed" }); continue; }
    } else if (!(await loadExample(variant, variant.handExample) && await form(variant, { action: variant.workload.action, args: Object.fromEntries(variant.workload.axes.map(axis => [axis, String(edge)])) }))) { note({ edge, cells, skipped: "resize failed" }); continue; }
    const scope = await startFill(variant);
    if (scope === null) { note({ edge, cells, skipped: "no run started" }); continue; }
    await control("toolRunPause", scope);
    await until(run => run.state === "paused" || run.state === "ready" || done(run), cases.measure.timeoutMs);
    const steps = [];
    for (let turn = 0; turn < cases.measure.steps && (await readRun())?.state === "paused"; turn += 1) {
      const step = await timedControl(scope, "toolRunStep", "progress-value", [], cases.measure.timeoutMs);
      if (step === null) break;
      steps.push({ ...w.stepCost(step.traffic, step.clicked, step.painted), totalMs: step.ms, longestFrameMs: step.longest });
    }
    await control("toolRunResume", scope);
    await until(run => run.state !== "paused", cases.measure.timeoutMs);
    const labels = cases.runStates.aborted!;
    const stopped = await timedControl(scope, "toolRunAbort", "status", [labels.en, labels.de], 10000);
    const ended = await readRun();
    note({ edge, cells, decided: ended?.decided, steps, cancel: stopped ? { ms: stopped.ms, longestFrameMs: stopped.longest } : { ms: null, state: ended?.state } });
    if (stopped || ended?.state === "running") verdict(name + ".cancel-within-limit." + edge, w.cancelPrompt(stopped?.ms ?? null, cases.measure.cancelMs), { ms: stopped?.ms ?? null });
    if (ended && !done(ended)) await control("toolRunAbort", scope);
  }
}

/** 🧩️ The harness owns launch, locales, cancellation and reports; `--variant` picks the data row. */
function scenario(variantId: string): TimeTravelScenarioV1<object> {
  const variant = cases.variants.find(row => row.variant === variantId);
  if (!variant) throw new Error("unknown WFC variant " + variantId);
  return {
    variant: variantId, defaultServes: { react: "http://127.0.0.1:" + variant.port + "/", wgpu: "http://127.0.0.1:" + variant.port + "/" },
    bootWindowPrefix: variant.author, editorNumbers: [], paletteQuery: { en: "WFC", de: "WFC" },
    stepNumbers: cases.steps, order: cases.steps,
    context: () => ({}),
    prepare: async () => renderer === "react" ? null : { name: "wfc.scenario.react-required", prerequisite: "these observers read the React DOM", exempt: [] },
    beforeStep: async () => {}, afterSteps: async () => {},
    steps: { 106: () => exampleStep(variant), 101: () => selectionStep(variant), 107: async () => { await historyStep(variant); if (!cancelled.aborted) await browserReloadCheck(variant); }, 103: () => problemFilesStep(variant), 102: async () => { for (const check of [legendCheck, selectedNamesCheck, handChecks, pinRestrictionCheck, severalTargetsCheck, keyboardCheck, collapseNothingCheck, collapseSelectedCheck, contradictionCheck, solveCheck, inspectorFollowsCheck, backtrackLimitCheck, reloadCheck, archiveCheck, measureCheck]) if (!cancelled.aborted) await check(variant); } },
    diagnostics: async () => ({ variant: variantId, run: await readRun(), shell: await readShell(page) }),
    exploreInventory: async () => ({ variant: variantId, shell: await readShell(page) }),
  };
}

const flag = process.argv.indexOf("--variant");
const chosen = process.env.SEMIO_ACCEPTANCE_VARIANT ?? (flag < 0 ? undefined : process.argv[flag + 1]);
if (!chosen) throw new Error("A WFC variant is required");
export const timeTravelScenarioV1 = scenario(chosen);
