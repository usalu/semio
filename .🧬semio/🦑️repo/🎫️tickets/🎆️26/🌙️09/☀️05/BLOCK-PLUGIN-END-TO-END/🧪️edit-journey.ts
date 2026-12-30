/** 🧪️ Release gate for the block editors: open, rename, undo, redo, add a connection point, pick it in the canvas or viewport,
 * delete it, undo, reload, switch example, undo a switch over an edit, export and re-import. The 3D editor additionally imports a generated mesh of about
 * 20 MB with progress, sees it in the viewport before and after a reload, exports it as GLB (triangle count checked with
 * three.js), cancels an import and imports a damaged file. Every step also fails on a console error or a refused action.
 *
 * Run: `node 🧪️edit-journey.ts <base URL> [block2d|block3d|block5d]`. On a host short of memory, `SEMIO_JOURNEY_STEPS`
 * (step names joined by `;`, `open` always runs) splits one editor into short runs, each with a fresh browser; keep the
 * steps that build on each other (rename, undo, redo; add, select, delete) in the same run.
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
const only = process.argv[3];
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

const wanted = process.env.SEMIO_JOURNEY_STEPS?.split(";");
const scratch = await mkdtemp(join(tmpdir(), "semio-edit-journey-"));
const failures: string[] = [];
try {
  for (const editor of editors) {
    const browser = await chromium.launch({ channel: process.env.SEMIO_JOURNEY_CHANNEL ?? "chrome" });
    const [width, height] = (process.env.SEMIO_JOURNEY_VIEWPORT ?? "1440x900").split("x").map(Number) as [number, number];
    const profile = { locale: "en-US", viewport: { width, height }, acceptDownloads: true } as const;
    const faults: string[] = [];
    const watch = (page: Page): void => {
      page.on("crash", () => faults.push("page crashed"));
      page.on("pageerror", error => faults.push(`page error: ${error.message}`));
      page.on("console", message => {
        const text = message.text();
        if (message.type() === "error" || /\brefused\b|undeclared-action|dropped action|import-failed|import-unreadable|start\.(reloaded|stuck)/u.test(text)) faults.push(`${message.type()}: ${text.slice(0, 300)}`);
      });
    };
    const page = await (await browser.newContext(profile)).newPage();
    watch(page);
    browser.on("disconnected", () => faults.push("the browser process ended"));
    /** 🆕️ The editor in a browser profile that has never seen it. */
    const stranger = async (): Promise<Page> => {
      const other = await (await browser.newContext(profile)).newPage();
      watch(other);
      await other.goto(new URL(`/${editor.route}/`, base).href);
      await ready(other);
      return other;
    };
    const step = async (name: string, run: () => Promise<void>): Promise<void> => {
      if (name !== "open" && wanted !== undefined && !wanted.includes(name)) return;
      const failed: string[] = [];
      try { await run(); }
      catch (error) { failed.push((error as Error).message.split("\n").slice(0, 8).join(" ").slice(0, 600)); }
      await closeMenus(page).catch(() => {});
      await new Promise(resolve => setTimeout(resolve, 300));
      if (page.isClosed()) failed.push("the page was closed under the journey");
      if (faults.length) failed.push(`${faults.length} console fault(s), first: ${faults[0]}`);
      if (failed.length && process.env.SEMIO_JOURNEY_SHOTS && !page.isClosed()) await page.screenshot({ path: join(process.env.SEMIO_JOURNEY_SHOTS, `${editor.route}-${name.replace(/[^a-z0-9]+/giu, "-")}.png`) }).catch(() => {});
      if (failed.length && faults.length > 1) for (const fault of faults.slice(1, 4)) failed.push(fault);
      faults.length = 0;
      console.log(`${failed.length ? "FAIL" : "PASS"} ${editor.route} ${name}${failed.length ? `\n     ${failed.join("\n     ")}` : ""}`);
      if (failed.length) failures.push(`${editor.route} ${name}`);
    };
    let original = { name: "", label: "" };
    let initial = 0;
    let opened = 0;
    try {
      await step("open", async () => {
        const response = await page.goto(new URL(`/${editor.route}/`, base).href);
        assert.ok(response?.ok());
        await ready(page);
        original = await values(page);
        assert.ok(original.name, "the opened document has no name");
        opened = initial = await count(page, editor.group);
        assert.ok(initial > 0, `the opened document has no ${editor.group}`);
      });
      let before = "";
      await step("rename, shown in inspector", async () => {
        before = await drawn(page, editor.route, editor.world);
        await rename(page, "Name", "Renamed name", "Tab");
        await page.waitForTimeout(3000);
        await rename(page, "Label", "Renamed label", "Enter");
        await page.waitForTimeout(3000);
        await panel(page, "Inspection", false);
        await until(() => values(page), { name: "Renamed name", label: "Renamed label" }, "the rename did not stick");
      });
      await step("rename, shown in canvas or viewport", async () => {
        const after = await drawn(page, editor.route, editor.world);
        if (editor.world) assert.match(after, /Renamed label/u);
        else assert.notEqual(after, before, "the board looks the same after the rename");
      });
      await step("undo rename", async () => {
        await menu(page, "Edit", /^Undo/u);
        await page.waitForTimeout(1500);
        await menu(page, "Edit", /^Undo/u);
        await until(() => values(page), original, "undo did not restore the names");
      });
      await step("redo rename", async () => {
        await menu(page, "Edit", /^Redo/u);
        await page.waitForTimeout(1500);
        await menu(page, "Edit", /^Redo/u);
        await until(() => values(page), { name: "Renamed name", label: "Renamed label" }, "redo did not reapply the names");
      });
      let added = "";
      await step("add connection point", async () => {
        initial = await count(page, editor.group);
        await menu(page, "Actions", new RegExp(`${editor.add}$`, "u"));
        await until(() => count(page, editor.group), initial + 1, "no connection point was added");
        added = (await points(page, editor.group)).at(-1)!.text;
      });
      await step("select it in the canvas or viewport", async () => {
        await panel(page, "Artifact", false);
        await panel(page, "Inspection", false);
        const at = await target(page, editor.route, editor.world, added);
        await page.mouse.click(at.x, at.y);
        await page.waitForTimeout(1000);
        await until(async () => (await points(page, editor.group)).flatMap((row, index) => (row.selected ? [index] : [])), [initial], "the added point is not the selection");
      });
      await step("delete it", async () => {
        await panel(page, "Artifact", false);
        await page.keyboard.press("Delete");
        await until(() => count(page, editor.group), initial, "the point was not deleted");
      });
      await step("undo delete", async () => {
        await menu(page, "Edit", /^Undo/u);
        await until(() => count(page, editor.group), initial + 1, "undo did not restore the point");
      });
      await step("reload keeps the document", async () => {
        const state = { values: await values(page), points: await count(page, editor.group) };
        assert.notDeepEqual(state, { values: original, points: opened }, "nothing was changed, so persistence is not shown");
        await page.waitForTimeout(3000);
        await page.reload();
        await ready(page);
        await until(async () => ({ values: await values(page), points: await count(page, editor.group) }), state, "the document did not survive the reload", 15_000);
      });
      await step("switch example", async () => {
        await page.getByRole("combobox", { name: "Example" }).click();
        await page.getByRole("option", { name: editor.other.option, exact: true }).click();
        await discard(page);
        await page.waitForTimeout(2000);
        await until(async () => (await values(page)).name, editor.other.name, "the other example is not shown", 30_000);
      });
      await step("edit, switch example, undo brings the edited document back", async () => {
        await rename(page, "Name", "Kept through a switch", "Tab");
        await until(async () => (await values(page)).name, "Kept through a switch", "the edit before the switch did not stick");
        const edited = { values: await values(page), points: await count(page, editor.group) };
        const current = await page.getByRole("combobox", { name: "Example" }).textContent();
        await page.getByRole("combobox", { name: "Example" }).click();
        await page.getByRole("option", { name: current?.includes(editor.other.option) ? editor.first : editor.other.option, exact: true }).click();
        await discard(page);
        await until(async () => (await values(page)).name === edited.values.name, false, "the other example is not shown", 30_000);
        await menu(page, "Edit", /^Undo/u);
        await until(async () => ({ values: await values(page), points: await count(page, editor.group) }), edited, "undo did not bring the edited document back", 30_000);
      });
      await step("export and re-import", async () => {
        const exported = { values: await values(page), points: await count(page, editor.group) };
        const [download] = await Promise.all([page.waitForEvent("download", { timeout: 30_000 }), menu(page, "File", /^Export Document$/u)]);
        const file = join(scratch, download.suggestedFilename());
        await download.saveAs(file);
        await menu(page, "Actions", new RegExp(`${editor.add}$`, "u"));
        await until(() => count(page, editor.group), exported.points + 1, "the document could not be changed after the export");
        const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 15_000 }), menu(page, "File", /^Import Document/u)]);
        await chooser.setFiles(file);
        await discard(page);
        await page.waitForTimeout(3000);
        await ready(page);
        await until(async () => ({ values: await values(page), points: await count(page, editor.group) }), exported, "the imported document differs from the export", 30_000);
      });
      await step("a fresh profile opens an unedited and an edited export", async () => {
        const source = await stranger();
        const hand = async (name: string): Promise<{ file: string; state: { values: { name: string; label: string }; points: number } }> => {
          const state = { values: await values(source), points: await count(source, editor.group) };
          const [download] = await Promise.all([source.waitForEvent("download", { timeout: 30_000 }), menu(source, "File", /^Export Document$/u)]);
          const file = join(scratch, `${name}-${download.suggestedFilename()}`);
          await download.saveAs(file);
          return { file, state };
        };
        const unedited = await hand("unedited");
        await rename(source, "Name", "Handed on", "Tab");
        await until(async () => (await values(source)).name, "Handed on", "the edit before the export did not stick");
        await menu(source, "Actions", new RegExp(`${editor.add}$`, "u"));
        await until(() => count(source, editor.group), unedited.state.points + 1, "no connection point was added before the export");
        const edited = await hand("edited");
        await source.context().close();
        for (const [kind, sent] of [["unedited", unedited], ["edited", edited]] as const) {
          const receiver = await stranger();
          const own = await count(receiver, editor.group);
          await menu(receiver, "Actions", new RegExp(`${editor.add}$`, "u"));
          await menu(receiver, "Actions", new RegExp(`${editor.add}$`, "u"));
          await until(() => count(receiver, editor.group), own + 2, "the receiving profile could not be changed before the import");
          const [chooser] = await Promise.all([receiver.waitForEvent("filechooser", { timeout: 15_000 }), menu(receiver, "File", /^Import Document/u)]);
          await chooser.setFiles(sent.file);
          await discard(receiver);
          await receiver.waitForTimeout(3000);
          await ready(receiver);
          await until(async () => ({ values: await values(receiver), points: await count(receiver, editor.group) }), sent.state, `the fresh profile does not show the ${kind} export`, 30_000);
          await receiver.context().close();
        }
      });
      if (editor.route !== "block3d") continue;
      const obj = join(scratch, "wavy.obj");
      const source = wavyObj(meshGrid);
      await writeFile(obj, source);
      const expected = triangles(new OBJLoader().parse(source));
      assert.equal(expected, 2 * meshGrid * meshGrid);
      assert.ok((await stat(obj)).size > 15_000_000);
      let representations = 0;
      let empty = "";
      let shown = "";
      await step("import a 20 MB mesh with progress", async () => {
        await page.goto(new URL(`/${editor.route}/`, base).href);
        await ready(page);
        representations = await count(page, "Representations");
        empty = await viewport(page);
        await pickMesh(page, obj);
        await progress(page).waitFor({ state: "visible", timeout: 10_000 });
        await progress(page).waitFor({ state: "hidden", timeout: 180_000 });
        await until(() => count(page, "Representations"), representations + 1, "no representation was added", 30_000);
      });
      await step("see the imported mesh in the viewport", async () => {
        shown = await viewport(page);
        if (process.env.SEMIO_JOURNEY_SHOTS) await writeFile(join(process.env.SEMIO_JOURNEY_SHOTS, "block3d-mesh-after-import.png"), Buffer.from(shown, "base64"));
        assert.ok(await changed(page, empty, shown) > 0.03, "the viewport looks as before the import");
      });
      await step("reload shows the imported mesh again", async () => {
        await page.waitForTimeout(3000);
        await page.reload();
        await ready(page);
        await until(() => count(page, "Representations"), representations + 1, "the representation did not survive the reload", 30_000);
        await page.waitForTimeout(8000);
        const again = await viewport(page);
        if (process.env.SEMIO_JOURNEY_SHOTS) await writeFile(join(process.env.SEMIO_JOURNEY_SHOTS, "block3d-mesh-after-reload.png"), Buffer.from(again, "base64"));
        assert.ok(await changed(page, shown, again) < await changed(page, empty, again), "the viewport does not show the imported mesh after the reload");
      });
      await step("export the mesh as GLB with the source's triangles", async () => {
        await menu(page, "File", /Export Mesh or Block File…/u);
        const format = page.getByRole("combobox", { name: /format/iu }).first();
        await format.click({ timeout: 8000 });
        await page.getByRole("option", { name: /^glb/iu }).first().click();
        const [download] = await Promise.all([page.waitForEvent("download", { timeout: 120_000 }), page.getByRole("button", { name: /^(Export|Run|Apply|Execute)/u }).last().click()]);
        const file = join(scratch, "export.glb");
        await download.saveAs(file);
        const bytes = await readFile(file);
        const glb = await new GLTFLoader().parseAsync(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength), "");
        assert.equal(triangles(glb.scene), expected, "the exported GLB has other triangles than the source");
      });
      await step("cancel an import halfway", async () => {
        const before = await count(page, "Representations");
        await panel(page, "Artifact", false);
        await pickMesh(page, obj);
        await progress(page).waitFor({ state: "visible", timeout: 10_000 });
        await page.getByRole("button", { name: /^Cancel/u }).first().click({ timeout: 5000 });
        await progress(page).waitFor({ state: "hidden", timeout: 30_000 });
        await page.waitForTimeout(10_000);
        assert.equal(await count(page, "Representations"), before, "the cancelled import added a representation");
      });
      await step("a damaged file is refused with a visible message", async () => {
        const before = await count(page, "Representations");
        const damaged = join(scratch, "damaged.glb");
        await writeFile(damaged, Buffer.concat([Buffer.from("glTF"), Buffer.alloc(4096, 7)]));
        await panel(page, "Artifact", false);
        await pickMesh(page, damaged);
        await page.locator('[role="alert"], [role="status"]').filter({ hasText: /damaged|invalid|could not|cannot|failed|not a|unsupported/iu }).first().waitFor({ state: "visible", timeout: 30_000 });
        assert.equal(await count(page, "Representations"), before, "the damaged file added a representation");
      });
    } finally {
      await browser.close();
    }
  }
} finally {
  await rm(scratch, { recursive: true, force: true });
}
console.log(failures.length ? `\n${failures.length} step(s) failed: ${failures.join(", ")}` : "\nall steps passed");
process.exitCode = failures.length ? 1 : 0;
