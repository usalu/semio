/** 🧪️ The mesh half of the release gate on a host short of memory: a small window (1100x700, still the desktop layout), one browser per stage and a kept profile,
 * with the same 20 MB source as `🧪️edit-journey.ts`. `import` brings the mesh in and pictures it; `reload` reopens the kept
 * profile, pictures the mesh again, exports it as GLB and counts its triangles with three.js.
 *
 * Run: `node 🧪️mesh-journey.ts <base URL> import|reload <profile folder> <screenshot folder>`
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

const [stage, profile, shots] = process.argv.slice(3) as ["import" | "reload", string, string];
const scratch = await mkdtemp(join(tmpdir(), "semio-mesh-journey-"));
const context = await chromium.launchPersistentContext(profile, { channel: process.env.SEMIO_JOURNEY_CHANNEL ?? "chrome", locale: "en-US", viewport: { width: 1100, height: 700 }, acceptDownloads: true });
const faults: string[] = [];
try {
  const page = context.pages()[0] ?? await context.newPage();
  page.on("pageerror", error => faults.push(`page error: ${error.message}`));
  page.on("console", message => {
    if (message.type() === "error" || /\brefused\b|undeclared-action|dropped action|start\.(reloaded|stuck)/u.test(message.text())) faults.push(`${message.type()}: ${message.text().slice(0, 300)}`);
  });
  await page.goto(new URL("/block3d/", base).href);
  await ready(page);
  const picture = async (name: string): Promise<string> => {
    const shot = await viewport(page);
    await writeFile(join(shots, `mesh-${name}.png`), Buffer.from(shot, "base64"));
    return shot;
  };
  const expected = 2 * meshGrid * meshGrid;
  if (stage === "import") {
    const representations = await count(page, "Representations");
    const empty = await picture("before-import");
    const obj = join(scratch, "wavy.obj");
    await writeFile(obj, wavyObj(meshGrid));
    assert.ok((await stat(obj)).size > 15_000_000);
    await pickMesh(page, obj);
    await until(() => count(page, "Representations"), representations + 1, "no representation was added", 180_000);
    assert.ok(await changed(page, empty, await picture("after-import")) > 0.03, "the viewport looks as before the import");
    await page.waitForTimeout(3000);
  } else {
    await page.waitForTimeout(8000);
    assert.equal(await count(page, "Representations"), 2, "the representation did not survive the reload");
    await picture("after-reload");
    await panel(page, "Artifact", true);
    await page.getByRole("treeitem", { name: /wavy/iu }).first().click();
    await panel(page, "Artifact", false);
    await menu(page, "File", /Export Mesh or Block File…/u);
    await page.getByRole("combobox", { name: /format/iu }).first().click({ timeout: 8000 });
    await page.getByRole("option", { name: /^glb/iu }).first().click();
    const [download] = await Promise.all([page.waitForEvent("download", { timeout: 120_000 }), page.getByRole("button", { name: /^(Export|Run|Apply|Execute)/u }).last().click()]);
    const file = join(scratch, "export.glb");
    await download.saveAs(file);
    const bytes = await readFile(file);
    const glb = await new GLTFLoader().parseAsync(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength), "");
    assert.equal(triangles(glb.scene), expected, "the exported GLB has other triangles than the source");
  }
  assert.deepEqual(faults, [], "console faults");
  console.log(`PASS mesh ${stage}${stage === "reload" ? ` (GLB has ${expected} triangles)` : " (look at mesh-after-import.png)"}`);
} catch (error) {
  console.log(`FAIL mesh ${stage}\n     ${(error as Error).message.split("\n").slice(0, 8).join(" ").slice(0, 600)}${faults.length ? `\n     ${faults[0]}` : ""}`);
  process.exitCode = 1;
} finally {
  await context.close();
  await rm(scratch, { recursive: true, force: true });
}
