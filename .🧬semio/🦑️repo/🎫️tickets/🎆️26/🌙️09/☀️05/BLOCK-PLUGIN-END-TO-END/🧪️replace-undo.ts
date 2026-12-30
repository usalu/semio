/** 🧪️ "Import Block File" replaces the current document's content: does one Undo bring the edited content back exactly, also
 * after a reload, and do the earlier edits stay undoable? Previous content: an imported mesh, a new name and two added
 * connection points. The incoming block arrives as JSON, text or ZIP through the menu, or as a JSON dropped on the drawing.
 *
 * Run: `node 🧪️replace-undo.ts <base URL> <screenshot folder> block2d|block3d|block5d json|txt|zip|drop`
 */
import assert from "node:assert/strict";
import { mkdtemp, readFile, rm, stat, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { chromium, type Page } from "playwright";
import { Mesh } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";

const base = new URL(process.argv[2] ?? "");
const only = undefined as string | undefined;
const editors = [
  { route: "block2d", group: "Handles", add: "Add Handle", world: false, first: "Hexagonal Cut Concrete Forest Left", other: { name: "Hexagonal Cut Concrete Forest Right", option: "Hexagonal Cut Concrete Forest Right" } },
  { route: "block3d", group: "Vortices", add: "Add Vortex", world: true, first: "Hexagonal Cut Concrete Forest Left", other: { name: "Capsule J", option: "Nakagin Capsule" } },
  { route: "block5d", group: "Grips", add: "Add Grip", world: true, first: "Hexagonal Cut Concrete Forest Left", other: { name: "Capsule J", option: "Nakagin Capsule" } },
].filter(editor => only === undefined || editor.route === only);
assert.ok(editors.length, `unknown editor ${only}`);


/** 🔁️ Polls `read` until it deep-equals `expected`, then asserts it. */
async function until<T>(read: () => Promise<T>, expected: T, message: string, timeout = 8000): Promise<void> {
  const deadline = Date.now() + timeout;
  let actual = await read();
  while (!isDeepStrictEqual(actual, expected) && Date.now() < deadline) {
    await new Promise(resolve => setTimeout(resolve, 200));
    actual = await read();
  }
  assert.deepEqual(actual, expected, message);
}

async function ready(page: Page): Promise<void> {
  await page.waitForSelector("[data-semio-os-ready]", { timeout: 90_000, state: "attached" });
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
  await page.locator("[data-surface-id] canvas").first().waitFor({ timeout: 45_000 });
  await page.waitForTimeout(2500);
}

/** 🗂️ Shows or hides a dock panel by what is on screen: its toggle stays pressed while the panel is folded away. */
async function panel(page: Page, name: "Artifact" | "Inspection", open: boolean): Promise<void> {
  const content = name === "Inspection" ? page.getByRole("textbox", { name: "Name", exact: true }) : page.locator('[role="treeitem"][aria-level="1"]').filter({ hasText: /^(Handles|Vortices|Grips)$/u });
  for (let press = 0; press < 2 && ((await content.count()) > 0) !== open; press++) {
    await page.getByRole("button", { name, exact: true }).first().click();
    await page.waitForTimeout(600);
  }
  assert.equal((await content.count()) > 0, open, `the ${name} panel did not ${open ? "open" : "close"}`);
}

async function menu(page: Page, top: string, item: RegExp): Promise<void> {
  await page.getByRole("menuitem", { name: top, exact: true }).click();
  await page.getByRole("menuitem", { name: item }).first().click({ timeout: 8000 });
  await page.waitForTimeout(400);
}

async function closeMenus(page: Page): Promise<void> {
  for (let press = 0; press < 3 && await page.getByRole("menu").count(); press++) await page.keyboard.press("Escape");
}

/** 🚫️ Switching, New, open and import keep the edited document by themselves: any question before them is a failure. */
async function discard(page: Page): Promise<void> {
  const asked = page.getByRole("button", { name: /^(Continue without saving|Stay here)$/u }).first();
  if (await asked.waitFor({ state: "visible", timeout: 3000 }).then(() => true, () => false)) throw new Error(`a dialog asked before the document was replaced: ${(await page.locator('[role="dialog"],[role="alertdialog"]').allTextContents()).join(" | ").slice(0, 200)}`);
}

const field = (page: Page, name: "Name" | "Label") => page.getByRole("textbox", { name, exact: true }).last();

async function values(page: Page): Promise<{ name: string; label: string }> {
  await panel(page, "Inspection", true);
  return { name: await field(page, "Name").inputValue(), label: await field(page, "Label").inputValue() };
}

/** ✍️ Types a new value and commits it the way a user does. */
async function rename(page: Page, name: "Name" | "Label", value: string, commit: "Tab" | "Enter"): Promise<void> {
  await panel(page, "Inspection", true);
  await field(page, name).click();
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.type(value);
  await page.keyboard.press(commit);
}

/** 🔌️ The connection-point rows of the artifact tree, each with its text and selection. */
async function points(page: Page, group: string): Promise<{ text: string; selected: boolean }[]> {
  await panel(page, "Artifact", true);
  return page.evaluate(group => {
    const rows = [...document.querySelectorAll('[role="treeitem"]')];
    const start = rows.findIndex(row => row.getAttribute("aria-level") === "1" && row.textContent?.trim() === group);
    const found: { text: string; selected: boolean }[] = [];
    for (const row of start < 0 ? [] : rows.slice(start + 1)) {
      if (row.getAttribute("aria-level") !== "2") break;
      found.push({ text: row.textContent?.trim() ?? "", selected: row.getAttribute("aria-selected") === "true" });
    }
    return found;
  }, group);
}

const count = async (page: Page, group: string): Promise<number> => (await points(page, group)).length;

/** 🖼️ What the canvas or viewport currently shows of the document's title. */
async function drawn(page: Page, route: string, world: boolean): Promise<string> {
  await panel(page, "Artifact", false);
  await panel(page, "Inspection", false);
  if (world) return (await page.locator(`[data-surface-id="window:${route}-world"]`).first().getAttribute("data-instances-json")) ?? "";
  await page.mouse.move(1000, 700);
  await page.waitForTimeout(500);
  return (await page.screenshot({ clip: { x: 140, y: 90, width: 1160, height: 750 } })).toString("base64");
}

/** 🎯️ The page position of the added connection point in the canvas or viewport. */
async function target(page: Page, route: string, world: boolean, row: string): Promise<{ x: number; y: number }> {
  const surface = page.locator(`[data-surface-id="window:${route}-${world ? "world" : "board"}"]`).first();
  const box = await surface.boundingBox();
  assert.ok(box, `no surface for ${route}`);
  if (world) {
    const hits = JSON.parse((await surface.getAttribute("data-vortex-hits")) ?? "[]") as { sx: number; sy: number }[];
    const hit = hits.at(-1);
    assert.ok(hit, "the viewport publishes no pickable connection point");
    return { x: box.x + hit.sx, y: box.y + hit.sy };
  }
  const angle = Number(/(-?\d+\.\d+)$/u.exec(row)?.[1]);
  assert.ok(Number.isFinite(angle), `no angle in row ${row}`);
  const shot = (await page.screenshot({ clip: box })).toString("base64");
  const node = await page.evaluate(async data => {
    const bitmap = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob());
    const canvas = new OffscreenCanvas(bitmap.width, bitmap.height);
    const context = canvas.getContext("2d")!;
    context.drawImage(bitmap, 0, 0);
    const pixels = context.getImageData(0, 0, bitmap.width, bitmap.height).data;
    let sumX = 0, sumY = 0, area = 0;
    for (let y = 70; y < bitmap.height - 70; y++) for (let x = 120; x < bitmap.width - 20; x++) {
      const [r, g, b] = [pixels[(y * bitmap.width + x) * 4]!, pixels[(y * bitmap.width + x) * 4 + 1]!, pixels[(y * bitmap.width + x) * 4 + 2]!];
      if (b - r > 60 && b - g > 25) [sumX, sumY, area] = [sumX + x, sumY + y, area + 1];
    }
    return area ? { x: sumX / area, y: sumY / area, radius: Math.sqrt(area / Math.PI) } : null;
  }, shot);
  assert.ok(node, "no node is drawn on the board");
  return { x: box.x + node.x + node.radius * Math.cos(angle), y: box.y + node.y + node.radius * Math.sin(angle) };
}

const meshGrid = 520;

/** 🕸️ A wavy, upright-walled sheet written as a Wavefront OBJ of about 20 MB. */
function wavyObj(grid: number): string {
  const lines: string[] = [];
  for (let row = 0; row <= grid; row++) for (let column = 0; column <= grid; column++) {
    const [x, y] = [(column / grid) * 8 - 4, (row / grid) * 8 - 4];
    lines.push(`v ${x.toFixed(6)} ${y.toFixed(6)} ${(2.5 + 1.5 * Math.sin(x * 2) * Math.cos(y * 2)).toFixed(6)}`);
  }
  for (let row = 0; row < grid; row++) for (let column = 0; column < grid; column++) {
    const corner = row * (grid + 1) + column + 1;
    lines.push(`f ${corner} ${corner + 1} ${corner + grid + 2}`, `f ${corner} ${corner + grid + 2} ${corner + grid + 1}`);
  }
  return `${lines.join("\n")}\n`;
}

/** 📐️ The triangles of every mesh below one three.js object. */
function triangles(root: { traverse(visit: (child: unknown) => void): void }): number {
  let total = 0;
  root.traverse(child => {
    if (child instanceof Mesh) total += (child.geometry.index?.count ?? child.geometry.getAttribute("position").count) / 3;
  });
  return total;
}

/** 🖼️ The share of viewport pixels that differ visibly between two screenshots. */
async function changed(page: Page, one: string, two: string): Promise<number> {
  return page.evaluate(async ([first, second]) => {
    const read = async (data: string) => {
      const bitmap = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob());
      const context = new OffscreenCanvas(bitmap.width, bitmap.height).getContext("2d")!;
      context.drawImage(bitmap, 0, 0);
      return context.getImageData(0, 0, bitmap.width, bitmap.height).data;
    };
    const [a, b] = [await read(first!), await read(second!)];
    let differing = 0;
    for (let index = 0; index < a.length; index += 4) if (Math.abs(a[index]! - b[index]!) + Math.abs(a[index + 1]! - b[index + 1]!) + Math.abs(a[index + 2]! - b[index + 2]!) > 30) differing++;
    return differing / (a.length / 4);
  }, [one, two]);
}

/** 📷️ The viewport without panels or pointer. */
async function viewport(page: Page): Promise<string> {
  await panel(page, "Artifact", false);
  await panel(page, "Inspection", false);
  await page.mouse.move(2, 450);
  await page.waitForTimeout(1500);
  const size = page.viewportSize()!;
  return (await page.screenshot({ clip: { x: 200, y: 120, width: size.width - 400, height: size.height - 260 } })).toString("base64");
}

async function pickMesh(page: Page, file: string): Promise<void> {
  const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 15_000 }), menu(page, "File", /Import Mesh…/u)]);
  await chooser.setFiles(file);
}

const progress = (page: Page) => page.locator('[role="progressbar"], progress').first();

const [out, route, way] = process.argv.slice(3) as [string, "block2d" | "block3d" | "block5d", "json" | "txt" | "zip" | "drop"];
const group = { block2d: "Handles", block3d: "Vortices", block5d: "Grips" }[route];
const add = { block2d: /Add Handle$/u, block3d: /Add Vortex$/u, block5d: /Add Grip$/u }[route];
const browser = await chromium.launch({ channel: "chrome" });
const profile = { locale: "en-US", viewport: { width: 1440, height: 900 }, acceptDownloads: true } as const;
const open = async (): Promise<Page> => {
  const page = await (await browser.newContext(profile)).newPage();
  page.on("console", message => { if (message.type() === "error" || /refused|import-failed|load\./u.test(message.text())) console.log(`   console ${message.type()}: ${message.text().slice(0, 200)}`); });
  await page.goto(new URL(`/${route}/`, base).href);
  await ready(page);
  return page;
};
const quiet = async (page: Page) => { await panel(page, "Artifact", false); await panel(page, "Inspection", false); };
const content = async (page: Page) => {
  const { name } = await values(page);
  const points_ = (await points(page, group)).map(row => row.text);
  const meshes = route === "block2d" ? [] : (await points(page, "Representations")).map(row => row.text.slice(0, 24));
  await quiet(page);
  return { name, points: points_, meshes };
};
const brief = (state: { name: string; points: string[]; meshes: string[] }) => `"${state.name}" ${state.points.length} ${group}, meshes ${JSON.stringify(state.meshes)}`;
const added = async (page: Page, count_: number) => {
  for (let round = 0; round < count_; round++) {
    await menu(page, "Actions", add);
    await page.waitForTimeout(2500);
  }
};
const scratch = await mkdtemp(join(tmpdir(), "semio-replace-"));
try {
  console.log(`== ${route} ${way}`);
  const other = await open();
  await rename(other, "Name", "Incoming block", "Tab");
  await other.waitForTimeout(1500);
  await added(other, 4);
  const format = way === "drop" ? "json" : way;
  await menu(other, "File", /^\d?Export( Mesh or Block File)?…/u);
  await other.getByRole("combobox", { name: /format/iu }).first().click();
  await other.getByRole("option", { name: new RegExp(`^${format === "txt" ? "Text" : format}\\b`, "iu") }).first().click();
  const [download] = await Promise.all([other.waitForEvent("download", { timeout: 30_000 }), other.getByRole("button", { name: /^(Export|Run|Apply|Execute)/u }).last().click()]);
  const file = `${out}/incoming-${route}.${format}`;
  await download.saveAs(file);
  await other.context().close();
  const page = await open();
  const states: { label: string; state: Awaited<ReturnType<typeof content>> }[] = [{ label: "opened", state: await content(page) }];
  if (route !== "block2d") {
    const obj = join(scratch, "wavy.obj");
    await writeFile(obj, wavyObj(130));
    const before = await count(page, "Representations");
    await pickMesh(page, obj);
    await until(() => count(page, "Representations"), before + 1, "the mesh was not imported", 60_000);
    await page.waitForTimeout(3000);
    states.push({ label: "mesh imported", state: await content(page) });
  }
  await rename(page, "Name", "Previous block", "Tab");
  await page.waitForTimeout(2500);
  states.push({ label: "renamed", state: await content(page) });
  await added(page, 1);
  states.push({ label: "one point added", state: await content(page) });
  await added(page, 1);
  states.push({ label: "second point added", state: await content(page) });
  const previous = states.at(-1)!.state;
  console.log(`   previous: ${brief(previous)}`);
  if (way === "drop") {
    const text = (await readFile(file)).toString("base64");
    await page.locator("[data-surface-id] canvas").first().evaluate((canvas, data) => {
      const bytes = Uint8Array.from(atob(data.text), character => character.charCodeAt(0));
      const transfer = new DataTransfer();
      transfer.items.add(new File([bytes], "incoming.json", { type: "application/json" }));
      const box = canvas.getBoundingClientRect();
      for (const type of ["dragenter", "dragover", "drop"]) canvas.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer: transfer, clientX: box.x + box.width / 2, clientY: box.y + box.height / 2 }));
    }, { text });
  } else {
    const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 15_000 }), menu(page, "File", /Import (Block )?File…/iu)]);
    await chooser.setFiles(file);
  }
  await page.waitForTimeout(1500);
  await discard(page);
  await page.waitForTimeout(5000);
  console.log(`   told: ${JSON.stringify((await page.locator('[role="dialog"],[role="status"],[role="alert"]').allTextContents()).filter(Boolean).map(entry => entry.slice(0, 120)))}`);
  const replaced = await content(page);
  console.log(`   after the import: ${brief(replaced)}`);
  if (replaced.name !== "Incoming block") console.log("   NOTE: the file did not replace the content");
  else {
    const undo = async (): Promise<void> => {
      await menu(page, "Edit", /^Undo/u);
      await page.waitForTimeout(4000);
    };
    await undo();
    const back = await content(page);
    console.log(`   undo 1: ${isDeepStrictEqual(back, previous) ? "EXACTLY the edited state" : `DIFFERENT ${brief(back)}`}`);
    await page.reload();
    await ready(page);
    await page.waitForTimeout(3000);
    const reloaded = await content(page);
    console.log(`   reload: ${isDeepStrictEqual(reloaded, previous) ? "still exactly the edited state" : `DIFFERENT ${brief(reloaded)}`}`);
    for (let step = states.length - 2; step >= 0; step--) {
      await undo();
      const now = await content(page);
      console.log(`   undo ${states.length - step} (expect "${states[step]!.label}"): ${isDeepStrictEqual(now, states[step]!.state) ? "exact" : `DIFFERENT ${brief(now)}`}`);
    }
  }
} catch (error) {
  console.log(`ERROR ${(error as Error).message.split("\n").slice(0, 4).join(" ").slice(0, 400)}`);
} finally {
  await browser.close();
  await rm(scratch, { recursive: true, force: true });
}
