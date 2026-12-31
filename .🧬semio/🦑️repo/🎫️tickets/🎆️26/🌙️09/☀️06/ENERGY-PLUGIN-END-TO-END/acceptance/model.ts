/** 🧭️ Model-editing helpers of the energy acceptance suite: the entity catalogue, the virtualised trees, the inspector,
 * the command palette, the window actions and the camera of the 3d window. */
import {readFileSync} from "node:fs";
import {join, resolve} from "node:path";
import {click, panel, rows, until, ARTIFACT as ARTIFACT_PANEL, INSPECTION, INSPECTOR, MOD, type Context} from "./lib.ts";

export const ARTIFACT = "energy-model-artifact";
export const ANY = resolve(import.meta.dirname, "../../../../../../../..", "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any");
export const EDITOR = join(ANY, "✏️editor");

export type Text = {en: string; de: string};
export type Family = {family: string; group: string; label: Text; idSpace: string};
export type Item = {item: string; category: string; label: Text; zone: boolean; objects: {family: string}[]};
export type Row = {id: string; key: string; text: string; description: string; selected: boolean};
export type Tree = typeof ARTIFACT | typeof INSPECTOR;

const json = (path: string) => JSON.parse(readFileSync(join(EDITOR, "🕹️interaction/🗂️catalogue", path), "utf8"));
export const families = (): Family[] => json("🔣️.json").families;
export const library = (): Item[] => json("📚️library/🔣️.json").items;

const SECTIONS: Record<string, string> = {zones: "zones", spaces: "zones", surfaces: "zones", fenestrations: "zones", shading_surfaces: "shading", materials: "materials", glazing_materials: "glazing-materials", gas_materials: "gas-materials", constructions: "constructions", space_lists: "grouping", thermal_enclosures: "grouping", adjacency_pairs: "grouping"};
const DESCRIPTIONS: Record<string, string[]> = {shading_surfaces: ["Shading", "Verschattung"], glazing_materials: ["Glazing", "Verglasung"]};

/** 🗄️ The artifact tree section a family is listed in. */
export const sectionOf = (family: Family): string => SECTIONS[family.family] ?? family.group;

/** 🎚️ Removes keyboard focus, so that history chords reach the editor and not a field. */
export const blur = (context: Context): Promise<void> => context.page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());

/** ⏪️ One undo step. */
export async function undo(context: Context): Promise<void> {
  await blur(context);
  await context.page.keyboard.press(MOD + "+z");
}

/** ⏩️ One redo step. */
export async function redo(context: Context): Promise<void> {
  await blur(context);
  await context.page.keyboard.press(MOD + "+Shift+z");
}

const tab = (tree: Tree): "artifact" | "inspection" => tree === ARTIFACT ? "artifact" : "inspection";
/** 🪧️ The id prefix the shell gives a panel tree's rows. */
const scope = (tree: Tree): string => `panel:framework.panel.${tab(tree)}/`;

/** 📂️ Unfolds a section or row of a panel tree. */
export async function open(context: Context, tree: Tree, key: string): Promise<void> {
  await panel(context, tab(tree));
  const header = await reveal(context, `[id="${scope(tree)}${tree}.${key}"]`, tree);
  if (header && await header.getAttribute("data-state") === "closed") await header.click();
}

/** 🛗️ Walks the scroll container of a virtualised tree from top to bottom, visiting every materialised band. */
export async function sweep(context: Context, tree: Tree, visit: () => Promise<boolean>): Promise<boolean> {
  await panel(context, tab(tree));
  const scroll = (to: "top" | "next") => context.page.evaluate(([prefix, to]: string[]) => {
    let element = document.querySelector<HTMLElement>(`[id^="${prefix}"]`)?.parentElement ?? null;
    while (element && !(element.scrollHeight > element.clientHeight + 1 && /auto|scroll/u.test(getComputedStyle(element).overflowY))) element = element.parentElement;
    if (!element) return false;
    const before = element.scrollTop;
    element.scrollTop = to === "top" ? 0 : before + element.clientHeight * 0.8;
    return to === "top" || element.scrollTop > before;
  }, [`${scope(tree)}`, to]);
  await scroll("top");
  for (let step = 0; step < 200; step++) {
    await context.page.waitForTimeout(120);
    if (await visit()) return true;
    if (!await scroll("next")) return false;
  }
  return false;
}

/** 🔭️ The locator of an element of a virtualised tree, scrolled into the materialised band; null when the tree lacks it. */
export async function reveal(context: Context, selector: string, tree: Tree): Promise<any | null> {
  const element = context.page.locator(selector).first();
  const found = await element.count() || await sweep(context, tree, async () => Boolean(await element.count()));
  if (!found) return null;
  await element.scrollIntoViewIfNeeded().catch(() => {});
  return element;
}

/** 🧾️ Every row of a panel tree, across all virtualised bands. */
export async function entries(context: Context, tree: Tree): Promise<Row[]> {
  const found = new Map<string, Row>();
  await sweep(context, tree, async () => {
    const rows: Row[] = await context.page.evaluate((prefix: string) => [...document.querySelectorAll(`[id^="${prefix}"][data-tree-row-kind]`)].map(element => ({
      id: element.id, key: element.id.slice(Math.max(element.id.lastIndexOf("/"), element.id.lastIndexOf("␟")) + 1), text: (element.textContent ?? "").trim(),
      description: (element.querySelector('[data-slot="tree-description"]')?.textContent ?? (element.id.includes("␟") ? (element.textContent ?? "").trim().replace(element.getAttribute("aria-label") ?? "", "") : "")).trim(), selected: element.getAttribute("aria-selected") === "true",
    })), `${scope(tree)}`);
    for (const row of rows) found.set(row.id, row);
    return false;
  });
  return [...found.values()];
}

/** 👨‍👩‍👧️ The artifact tree rows of one catalogue family. */
export async function listed(context: Context, family: Family): Promise<Row[]> {
  await open(context, ARTIFACT, sectionOf(family));
  const names = DESCRIPTIONS[family.family] ?? [family.label.en, family.label.de];
  return (await entries(context, ARTIFACT)).filter(row => !row.key.startsWith(ARTIFACT) && names.some(name => row.description === name || row.description.startsWith(name + " ·")));
}

/** ⚖️ Waits until a family lists exactly this many rows. */
export const counts = async (context: Context, family: Family, expected: number, milliseconds = 20_000) => until(async () => {
  const rows = await listed(context, family);
  return rows.length === expected ? rows : null;
}, milliseconds, 100);

/** 🖲️ Activates the row with this authored key or target id. */
export async function activate(context: Context, tree: Tree, key: string): Promise<boolean> {
  const row = (await until(() => reveal(context, `[id^="${scope(tree)}"][id$="/${key}"], [id^="${scope(tree)}"][id$="␟${key}"]`, tree), 6000, 300))?.value;
  return Boolean(row) && row.click({timeout: 8000}).then(() => true, () => false);
}

/** 🚫️ Clears the selection with the site row, so the inspector shows the document. */
export async function deselect(context: Context): Promise<void> {
  await activate(context, ARTIFACT, `${ARTIFACT}.site.row`);
  await panel(context, "inspection");
  await until(async () => Boolean(await reveal(context, `[id$="/${INSPECTOR}.summary.name"]`, INSPECTOR)), 10_000, 200);
}

/** 🪗️ Opens every collapsed entity row of the artifact tree: choosing a zone by a click also folds its walls away. */
async function unfold(context: Context): Promise<boolean> {
  const folded = context.page.locator(`[id^="${scope(ARTIFACT)}"][data-tree-row-kind][aria-expanded="false"]`);
  let opened = 0;
  for (const id of await folded.evaluateAll((rows: Element[]) => rows.filter(row => row.id.includes("␟")).map(row => row.id))) {
    await context.page.locator(`[id="${id}"]`).first().focus().catch(() => {});
    await context.page.keyboard.press("ArrowRight");
    await context.page.waitForTimeout(300);
    opened++;
  }
  return opened > 0;
}

/** 👉️ Selects the entity of an artifact tree row and waits for its form. */
export async function pick(context: Context, target: string, inspectorKey = "actions.delete"): Promise<boolean> {
  await deselect(context);
  const selector = `[id^="${scope(ARTIFACT)}"][id$="/${target}"][aria-selected="true"], [id^="${scope(ARTIFACT)}"][id$="␟${target}"][aria-selected="true"]`;
  for (let attempt = 0; attempt < 3; attempt++) {
    if (!await activate(context, ARTIFACT, target) && !(await unfold(context) && await activate(context, ARTIFACT, target))) continue;
    const selected = await until(async () => Boolean(await context.page.locator(selector).count()), 2500, 100);
    if (selected && await until(async () => Boolean(await reveal(context, `[id$="/${INSPECTOR}.${inspectorKey}"], [id$="␟${INSPECTOR}.${inspectorKey}"]`, INSPECTOR)), 10_000, 200)) return true;
  }
  return false;
}

/** 🎛️ The inspector control with this authored key, such as `zone.name.input`. */
export const control = (context: Context, key: string): Promise<any | null> => reveal(context, `[id$="/${INSPECTOR}.${key}"]`, INSPECTOR);

/** 🔡️ The visible text of the page. */
export const body = (context: Context): Promise<string> => context.page.evaluate(() => document.body.innerText);

async function argument(context: Context, owner: string, id: string, value: string, region = context.page): Promise<boolean> {
  const field = region.locator(`[id$=".${owner}.arg.${id}.input"], [id$="-${owner}-arg-${id}.input"]`).first();
  if (!await field.count()) return false;
  const input = await field.evaluate((element: Element) => element.tagName === "INPUT") ? field : field.locator("input").first();
  await input.fill(value);
  await input.press("Tab");
  return true;
}

/** ⌨️ Runs an artifact command from the command palette with typed arguments. */
export async function command(context: Context, id: string, args: Record<string, string> = {}): Promise<boolean> {
  const row = context.page.locator(`[id^="command."][id$=".${id}"]:not([id^="command.category."])`).first();
  const categories = context.page.locator('[id^="command.category."]:not([id$=".form"]):not([id$=".list"])');
  if (!await row.isVisible().catch(() => false)) {
    if (!await categories.count()) await click(context, "framework.category.command");
    for (let index = 0; index < await categories.count() && !await row.isVisible().catch(() => false); index++) await categories.nth(index).click().catch(() => {});
  }
  if (!await row.isVisible().catch(() => false)) return false;
  await row.click();
  for (const [key, value] of Object.entries(args)) if (!await argument(context, id, key, value)) return false;
  const execute = context.page.locator(`[id$=".${id}-execute"], [id$=".${id}.execute"]`).first();
  if (await execute.isVisible().catch(() => false)) await execute.click();
  await context.page.waitForTimeout(800);
  return true;
}

/** 🕹️ Runs a window action from the action pane of the 3d model window. */
export async function action(context: Context, id: string, args: Record<string, string> = {}): Promise<boolean> {
  const frame = host(context).locator('xpath=ancestor::*[@data-slot="window"][1]');
  const pane = frame.locator('[data-slot="window-action-pane"]');
  if (!await pane.isVisible()) {
    const toggle = frame.locator('[id$=".engagement.toggle"]');
    if (!await toggle.click({timeout: 8000}).then(() => true, () => false)) return false;
    if (!await pane.waitFor({state: "visible", timeout: 8000}).then(() => true, () => false)) return false;
  }
  const row = pane.locator(`[id="action.${id}"]`);
  if (!await row.isVisible().catch(() => false)) {
    for (const section of await pane.locator('[id^="action.category."][data-state="closed"]').all()) {
      await section.click({timeout: 5000}).catch(() => {});
      if (await row.isVisible()) break;
    }
  }
  const supplied = Object.entries(args);
  const segment = id.replace(/-(\w)/gu, (_, letter) => letter.toUpperCase());
  const execute = pane.locator(`[id$=".action.${segment}.execute"]`);
  if ((!supplied.length || !await execute.isVisible()) && !await row.click({timeout: 8000}).then(() => true, () => false)) return false;
  if (!supplied.length) return true;
  for (const [key, value] of supplied) if (!await argument(context, segment, key, value, pane)) return false;
  return execute.click({timeout: 8000}).then(() => true, () => false);
}

/** 🚪️ Dismisses the shell editing panels before interacting with the model window's controls. */
export async function closeEditingPanels(context: Context): Promise<boolean> {
  for (const [tab, prefix] of [["artifact", ARTIFACT_PANEL], ["inspection", INSPECTION]] as const) {
    if (!(await rows(context, prefix)).length) continue;
    const closed = await context.page.locator(`[data-tab-id="framework.panel.${tab}"]`).click({timeout: 8000}).then(() => true, () => false);
    if (!closed || !await until(async () => !(await rows(context, prefix)).length, 8000, 150)) return false;
  }
  return true;
}

/** 🗣️ Switches the shell language through the settings. */
export async function language(context: Context, name: RegExp): Promise<boolean> {
  if (!await context.page.locator('[id="framework.settings.language"]').count()) {
    await click(context, "framework.settings");
    await click(context, "framework.settings.general");
  }
  if (!await click(context, "framework.settings.language")) return false;
  return context.page.getByRole("option", {name}).first().click({timeout: 5000}).then(() => true, () => false);
}

export type V = [number, number, number];
export type Camera = {position: V; target: V; up: V | null; zoom: number; fov: number | null; projection: string | null};
export type Mark = {kind: "segment" | "point"; tone: string; from?: V; to?: V; position?: V};
export type Box = {x: number; y: number; width: number; height: number};

export const add = (a: V, b: V): V => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
export const sub = (a: V, b: V): V => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
export const scale = (a: V, factor: number): V => [a[0] * factor, a[1] * factor, a[2] * factor];
export const dot = (a: V, b: V): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const cross = (a: V, b: V): V => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
export const apart = (a: V, b: V): number => Math.hypot(...sub(a, b));
export const mean = (points: V[]): V => scale(points.reduce(add, [0, 0, 0] as V), 1 / points.length);
const unit = (a: V): V => scale(a, 1 / Math.hypot(...a));

/** 🧊️ The 3d model window's host element. */
export const host = (context: Context): any => context.page.locator('[data-surface-id*="energy.model.3d"][data-engagement-viewport]').first();

/** 🎥️ The camera the viewport currently draws with. */
export const camera = async (context: Context): Promise<Camera> => JSON.parse(await host(context).getAttribute("data-viewport-camera-json"));

/** 👁️ The gesture preview the viewport currently draws. */
export const preview = async (context: Context): Promise<Mark[]> => JSON.parse(await host(context).getAttribute("data-engagement-preview-json") ?? "[]");

function frame(view: Camera, box: Box) {
  const forward = unit(sub(view.target, view.position)), right = unit(cross(forward, view.up ?? [0, 0, 1])), up = cross(right, forward);
  const flat = view.projection === "orthographic";
  return {forward, right, up, flat, focal: flat ? view.zoom : box.height / 2 / Math.tan((view.fov === 45 ? 50 : view.fov ?? 50) * Math.PI / 360) * view.zoom, centre: [box.x + box.width / 2, box.y + box.height / 2] as const};
}

/** 📍️ The page point a world point is drawn at. */
export function project(view: Camera, box: Box, point: V): [number, number] {
  const axes = frame(view, box), offset = sub(point, view.position), depth = axes.flat ? 1 : dot(offset, axes.forward);
  return [axes.centre[0] + dot(offset, axes.right) / depth * axes.focal, axes.centre[1] - dot(offset, axes.up) / depth * axes.focal];
}

/** 🪃️ Where the pointer ray through a page point meets the level `z`. */
export function unproject(view: Camera, box: Box, [x, y]: [number, number], z: number): V {
  const axes = frame(view, box);
  const side = add(scale(axes.right, (x - axes.centre[0]) / axes.focal), scale(axes.up, (axes.centre[1] - y) / axes.focal));
  const origin = axes.flat ? add(view.position, side) : view.position, direction = axes.flat ? axes.forward : add(axes.forward, side);
  return add(origin, scale(direction, (z - origin[2]) / direction[2]));
}
