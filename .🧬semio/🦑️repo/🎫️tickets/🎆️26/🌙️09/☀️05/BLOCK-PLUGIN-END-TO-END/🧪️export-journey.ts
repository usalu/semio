/** 🧪️ Mesh export gate for site C: the shipped example and an imported 20 MB mesh, 3D and 5D, as GLB, glTF, OBJ, STL, PLY and
 * PNG. Every mesh file is read back with three.js and its triangle count and box extents are compared with the shown geometry:
 * the packaged example file the page serves, the imported source, or both together. STL is in millimetres and Z-up, so
 * extents are compared sorted. Also checks a non-empty PNG and cancelling an export.
 *
 * Run: `node 🧪️export-journey.ts <base URL> block3d|block5d <screenshot folder>`
 */
import assert from "node:assert/strict";
import { mkdtemp, readFile, rm, stat, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { chromium, type Page } from "playwright";
import { Box3, Vector3, type BufferGeometry, type Object3D } from "three";
import { PLYLoader } from "three/examples/jsm/loaders/PLYLoader.js";
import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";
import { Mesh, MeshBasicMaterial } from "three";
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

const route = process.argv[3] as "block3d" | "block5d";
globalThis.ProgressEvent ??= class extends Event {} as typeof ProgressEvent;
const shots = process.argv[4]!;
const part = process.env.SEMIO_EXPORT_PART;
const formats = ["glb", "gltf", "obj", "stl", "ply"] as const;
type Format = (typeof formats)[number];
type Shape = { triangles: number; extents: number[] | null };
const exportCommand = /^\d?Export( Mesh or Block File)?…/u;

const exactBytes = (bytes: Uint8Array): ArrayBuffer => bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) as ArrayBuffer;

function shape(root: Object3D): Shape {
  root.updateMatrixWorld(true);
  const size = new Box3().setFromObject(root).getSize(new Vector3());
  return { triangles: triangles(root), extents: [size.x, size.y, size.z].sort((a, b) => a - b) };
}

/** 📖️ One downloaded mesh file as three.js reads it. */
async function read(format: Format, bytes: Uint8Array): Promise<Shape> {
  const solid = (geometry: BufferGeometry) => shape(new Mesh(geometry, new MeshBasicMaterial()));
  if (format === "glb" || format === "gltf") return shape((await new GLTFLoader().parseAsync(format === "glb" ? exactBytes(bytes) : new TextDecoder().decode(bytes), "")).scene);
  if (format === "obj") return shape(new OBJLoader().parse(new TextDecoder().decode(bytes)));
  return solid(format === "stl" ? new STLLoader().parse(exactBytes(bytes)) : new PLYLoader().parse(exactBytes(bytes)));
}

function matches(actual: Shape, expected: Shape, format: Format): void {
  const scale = format === "stl" ? 1000 : 1;
  assert.equal(actual.triangles, expected.triangles, `${format}: triangle count`);
  for (const [axis, value] of (expected.extents ?? []).entries()) assert.ok(Math.abs(actual.extents![axis]! - value * scale) <= value * scale * 0.01 + 1e-3, `${format}: extents ${actual.extents} instead of ${expected.extents!.map(extent => extent * scale)}`);
}

async function exportAs(page: Page, format: Format | "png"): Promise<Uint8Array> {
  await menu(page, "File", exportCommand);
  await page.getByRole("combobox", { name: /format/iu }).first().click({ timeout: 8000 });
  await page.getByRole("option", { name: new RegExp(`^${format}\\b`, "iu") }).first().click();
  const [download] = await Promise.all([page.waitForEvent("download", { timeout: 180_000 }), page.getByRole("button", { name: /^(Export|Run|Apply|Execute)/u }).last().click()]);
  const file = join(scratch, `export.${format}`);
  await download.saveAs(file);
  return new Uint8Array(await readFile(file));
}

const scratch = await mkdtemp(join(tmpdir(), "semio-export-journey-"));
const browser = await chromium.launch({ channel: process.env.SEMIO_JOURNEY_CHANNEL ?? "chrome" });
const faults: string[] = [];
let failed = 0;
try {
  const page = await (await browser.newContext({ locale: "en-US", viewport: { width: 1100, height: 700 }, acceptDownloads: true })).newPage();
  page.on("pageerror", error => faults.push(`page error: ${error.message}`));
  page.on("console", message => {
    if (message.type() === "error" || /\brefused\b|undeclared-action|dropped action|start\.(reloaded|stuck)/u.test(message.text())) faults.push(`${message.type()}: ${message.text().slice(0, 300)}`);
  });
  const step = async (name: string, run: () => Promise<void>): Promise<void> => {
    const errors: string[] = [];
    try { await run(); } catch (error) {
      errors.push((error as Error).message.split("\n").slice(0, 8).join(" ").slice(0, 600));
      await page.screenshot({ path: join(shots, `export-${route}-${name.replace(/[^a-z0-9]+/giu, "-")}.png`) }).catch(() => {});
    }
    await closeMenus(page).catch(() => {});
    if (faults.length) errors.push(`${faults.length} console fault(s), first: ${faults[0]}`);
    faults.length = 0;
    failed += errors.length ? 1 : 0;
    console.log(`${errors.length ? "FAIL" : "PASS"} ${route} ${name}${errors.length ? `\n     ${errors.join("\n     ")}` : ""}`);
  };
  const round = async (label: string, expected: Shape): Promise<void> => {
    for (const format of formats) await step(`export ${label} as ${format}`, async () => matches(await read(format, await exportAs(page, format)), expected, format));
    await step(`export ${label} as png`, async () => {
      const bytes = await exportAs(page, "png");
      await writeFile(join(shots, `export-${route}-${label.replace(/[^a-z0-9]+/giu, "-")}.png`), bytes);
      assert.deepEqual([...bytes.slice(1, 4)], [80, 78, 71], "not a PNG");
      const colours = await page.evaluate(async data => {
        const bitmap = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob());
        const context = new OffscreenCanvas(bitmap.width, bitmap.height).getContext("2d")!;
        context.drawImage(bitmap, 0, 0);
        return new Set(new Uint32Array(context.getImageData(0, 0, bitmap.width, bitmap.height).data.buffer)).size;
      }, Buffer.from(bytes).toString("base64"));
      assert.ok(colours > 4, `the PNG shows ${colours} colour(s)`);
    });
  };
  await page.goto(new URL(`/${route}/`, base).href);
  await ready(page);
  const url = await page.evaluate(() => performance.getEntriesByType("resource").map(entry => entry.name).find(name => /\.glb(\?|$)/u.test(name)));
  assert.ok(url, "the page loaded no packaged mesh");
  const answer = await fetch(url);
  assert.ok(answer.ok, `the packaged mesh ${url} answers ${answer.status}`);
  const packaged = new Uint8Array(await answer.arrayBuffer());
  const example = await read("glb", packaged);
  assert.ok(example.triangles > 12, `the packaged example has ${example.triangles} triangles`);
  if (part !== "mesh" && part !== "cancel") await round("the shipped example", example);
  if (route === "block3d" && part !== "mesh" && part !== "cancel") await step("the context menu on empty space offers a format for every export and saves nothing by itself", async () => {
    await panel(page, "Artifact", false);
    await panel(page, "Inspection", false);
    let downloads = 0;
    const counted = () => downloads++;
    page.on("download", counted);
    await page.mouse.click(950, 160, { button: "right" });
    const parent = page.getByRole("menuitem", { name: /Export mesh or block file/iu }).first();
    await parent.waitFor({ timeout: 8000 });
    const before = await page.getByRole("menuitem").allTextContents();
    await parent.click();
    await page.waitForTimeout(2000);
    const added = async (): Promise<string[]> => (await page.getByRole("menuitem").allTextContents()).filter(item => !before.includes(item));
    let items = await added();
    const more = page.getByRole("menuitem", { name: /^\d?Actions/u }).last();
    if (items.some(item => /^\d?Actions/u.test(item))) {
      await more.click();
      await page.waitForTimeout(1500);
      items = (await added()).filter(item => !/^\d?Actions/u.test(item));
    }
    await page.screenshot({ path: join(shots, `export-${route}-context-menu.png`) });
    console.log(`     submenu ${JSON.stringify(items)}`);
    page.off("download", counted);
    assert.equal(downloads, 0, "the menu entry saved a file without a choice of format");
    assert.ok(items.length >= 6, "no submenu with the formats");
    for (const item of items) assert.match(item, /JSON|ZIP|Text|GLB|glTF|OBJ|STL|PLY|PNG|BRep/u, "an export entry names no format");
  });

  if (part !== "example") {
  const obj = join(scratch, "wavy.obj");
  const source = wavyObj(meshGrid);
  await writeFile(obj, source);
  const imported = shape(new OBJLoader().parse(source));
  await step("import the 20 MB mesh", async () => {
    const before = await count(page, "Representations");
    await pickMesh(page, obj);
    await until(() => count(page, "Representations"), before + 1, "no representation was added", 180_000);
    await page.waitForTimeout(3000);
  });
  const both: Shape = { triangles: example.triangles + imported.triangles, extents: null };
  const rows = page.getByRole("treeitem", { name: /default|wavy/iu });
  const choose = async (names: "imported" | "both"): Promise<void> => {
    await panel(page, "Artifact", true);
    if (names === "imported") return void (await page.getByRole("treeitem", { name: /wavy/iu }).first().click());
    await rows.first().click();
    for (let index = 1; index < (await rows.count()); index++) await rows.nth(index).click({ modifiers: ["ControlOrMeta"] });
  };
  const merged = async (): Promise<void> => {
    await step("export both merged as glb", async () => {
      const file = await read("glb", await exportAs(page, "glb"));
      assert.equal(file.triangles, both.triangles, "the merged file does not hold both");
      assert.ok(file.extents!.some((extent, axis) => extent > Math.max(example.extents![axis]!, imported.extents![axis]!) * 0.99), "the merged box is smaller than its parts");
    });
  };
  if (part !== "cancel") {
  if (route === "block3d") {
    await step("select the imported representation", () => choose("imported"));
    await round("the imported mesh", imported);
    await step("select both representations", () => choose("both"));
    await merged();
  } else {
    await round("both representations", both);
    await merged();
  }
  }
  await step("cancel an export halfway", async () => {
    if (route === "block3d") await choose("imported");
    let downloads = 0;
    page.on("download", () => downloads++);
    await panel(page, "Artifact", false);
    await panel(page, "Inspection", false);
    await menu(page, "File", exportCommand);
    await page.getByRole("combobox", { name: /format/iu }).first().click({ timeout: 8000 });
    await page.getByRole("option", { name: /^gltf\b/iu }).first().click();
    await page.evaluate(() => {
      const log: string[] = [];
      (window as unknown as { cancelLog: string[] }).cancelLog = log;
      let started = performance.now(), frame = started;
      const at = () => `${Math.round(performance.now() - started)}ms`;
      document.addEventListener("click", event => {
        const text = (event.target as Element).closest("button")?.textContent?.trim() ?? "";
        if (/^(Execute|Run|Apply|Export)/u.test(text)) started = performance.now();
        if (/^(Cancel|Stop)/u.test(text)) log.push(`${at()} Cancel reached the page`);
      }, true);
      const click = HTMLAnchorElement.prototype.click;
      HTMLAnchorElement.prototype.click = function () { if (this.download) log.push(`${at()} file handed to the browser`); click.call(this); };
      document.addEventListener("click", event => { if ((event.target as Element).closest("a[download]")) log.push(`${at()} download link clicked`); }, true);
      const tick = () => { const now = performance.now(); if (now - frame > 300) log.push(`${at()} page blocked for ${Math.round(now - frame)}ms`); frame = now; requestAnimationFrame(tick); };
      requestAnimationFrame(tick);
    });
    await page.getByRole("button", { name: /^(Export|Run|Apply|Execute)/u }).last().click();
    await page.getByText("Tasks", { exact: true }).first().click({ timeout: 5000 });
    const cancel = page.getByRole("button", { name: /^(Cancel|Stop)\b/u }).first();
    await cancel.waitFor({ state: "visible", timeout: 10_000 }).catch(async error => {
      await page.screenshot({ path: join(shots, `export-${route}-no-cancel.png`) });
      throw error;
    });
    await cancel.click();
    const downloadedAtCancel = downloads;
    await page.waitForTimeout(250);
    await page.screenshot({ path: join(shots, `export-${route}-cancel-pressed.png`) });
    console.log(`     after Cancel: ${JSON.stringify((await page.locator("body").innerText()).split("\n").filter(line => /cancel|abgebrochen|running task/iu.test(line)))}`);
    await page.waitForTimeout(8000);
    await page.screenshot({ path: join(shots, `export-${route}-after-cancel.png`) });
    console.log(`     ${JSON.stringify(await page.evaluate(() => (window as unknown as { cancelLog: string[] }).cancelLog))}`);
    console.log(`     downloads when Cancel was pressed ${downloadedAtCancel}, eight seconds later ${downloads}`);
    assert.equal(downloads, 0, "the cancelled export still downloaded a file");
    const next = await exportAs(page, "obj");
    assert.equal((await read("obj", next)).triangles, imported.triangles, "the export after the cancelled one is wrong");
    console.log("     a following OBJ export works");
  });
  }
} finally {
  await browser.close();
  await rm(scratch, { recursive: true, force: true });
}
console.log(failed ? `\n${failed} step(s) failed` : "\nall steps passed");
process.exitCode = failed ? 1 : 0;
