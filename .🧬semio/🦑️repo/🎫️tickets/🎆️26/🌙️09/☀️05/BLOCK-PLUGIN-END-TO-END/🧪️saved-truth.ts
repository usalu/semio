/** 🧪️ Is "Saved" ever on screen while the store still holds the older document? The page samples, every 10 ms and on every
 * change of the DOM, the header's save state, whether closing the tab would ask, and the stored revision of the open
 * document. Cases: an edit, its undo, and a block file replacing a large document; with the main thread as it is or throttled.
 *
 * Run: `node 🧪️saved-truth.ts <base URL> <screenshot folder> <cpu rate> [block3d|block5d|block2d]`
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

async function pickMesh(page: Page, file: string): Promise<void> {
  const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 15_000 }), menu(page, "File", /Import Mesh…/u)]);
  await chooser.setFiles(file);
}

const [out, rate, routeArgument] = process.argv.slice(3) as string[];
const route = routeArgument ?? "block3d";
const add = { block2d: /Add Handle$/u, block3d: /Add Vortex$/u, block5d: /Add Grip$/u }[route]!;
type Sample = { t: number; header: string; asks: boolean; revision: string };
const scratch = await mkdtemp(join(tmpdir(), "semio-saved-"));
const browser = await chromium.launch({ channel: "chrome" });
try {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, acceptDownloads: true });
  const page = await context.newPage();
  await page.addInitScript(() => {
    const w = window as unknown as { samples: Sample_[]; mark: number };
    type Sample_ = { t: number; header: string; asks: boolean; revision: string };
    w.samples = [];
    let revision = "?", reading = false, wasSaved = false, database: IDBDatabase | null = null;
    const proofs: string[] = [];
    (window as unknown as { proofs: string[] }).proofs = proofs;
    const read = () => {
      if (reading) return;
      reading = true;
      const done = () => { reading = false; };
      const take = (db: IDBDatabase) => {
        if (!db.objectStoreNames.contains("heads")) return done();
        const id = localStorage.getItem("semio-local-documents:last");
        if (!id) return done();
        const request = db.transaction("heads").objectStore("heads").get([id]);
        request.onsuccess = () => { const head = request.result as { revision: number; sha256: string } | undefined; revision = head ? `${id.slice(0, 4)} r${head.revision} ${head.sha256.slice(0, 6)}` : `${id.slice(0, 4)} none`; done(); note(); };
        request.onerror = done;
      };
      if (database) return take(database);
      indexedDB.databases().then(all => {
        if (!all.some(entry => entry.name === "semio-local-documents")) return done();
        const open = indexedDB.open("semio-local-documents");
        open.onsuccess = () => { database = open.result; take(database); };
        open.onerror = done;
      }, done);
    };
    const note = () => {
      if (!document.body) return;
      const header = [...document.querySelectorAll('[role="status"]')].map(element => element.textContent?.trim() ?? "").find(text => /^(●\s*)?(Saved|Saving|Not saved|Unsaved)/u.test(text)) ?? "";
      const event = new Event("beforeunload", { cancelable: true });
      window.dispatchEvent(event);
      const sample = { t: Math.round(performance.now()), header, asks: event.defaultPrevented, revision };
      const last = w.samples.at(-1);
      if (!last || last.header !== sample.header || last.asks !== sample.asks || last.revision !== sample.revision) w.samples.push(sample);
      const saved = /^Saved/u.test(header);
      const id = localStorage.getItem("semio-local-documents:last");
      if (saved && !wasSaved && database && id) {
        const request = database.transaction("heads").objectStore("heads").get([id]);
        request.onsuccess = () => { const head = request.result as { revision: number; sha256: string }; proofs.push(`at ${sample.t} a read issued the moment "Saved" appeared returned r${head.revision} ${head.sha256.slice(0, 6)}`); };
      }
      wasSaved = saved;
    };
    for (const type of ["pointerdown", "keydown"]) document.addEventListener(type, () => { (window as unknown as { input: number }).input = Math.round(performance.now()); }, true);
    new MutationObserver(note).observe(document, { subtree: true, childList: true, characterData: true, attributes: true });
    setInterval(() => { read(); note(); }, 10);
  });
  const session = await context.newCDPSession(page);
  await page.goto(new URL(`/${route}/`, base).href);
  await ready(page);
  const measure = async (what: string, act: () => Promise<void>, settle: number): Promise<void> => {
    await page.waitForTimeout(3000);
    const start = await page.evaluate(() => { const samples = (window as unknown as { samples: { t: number; header: string; asks: boolean; revision: string }[] }).samples; return { index: samples.length, last: samples.at(-1)!, now: Math.round(performance.now()) }; });
    await session.send("Emulation.setCPUThrottlingRate", { rate: Number(rate) });
    await act();
    const done = await page.evaluate(() => (window as unknown as { input: number }).input);
    await page.waitForTimeout(settle);
    await session.send("Emulation.setCPUThrottlingRate", { rate: 1 });
    const samples = (await page.evaluate(index => (window as unknown as { samples: Sample[] }).samples.slice(index), start.index));
    const timeline = [start.last, ...samples];
    const written = timeline.find(sample => sample.revision !== start.last.revision);
    const left = timeline.find(sample => sample.t > start.now && !/^Saved/u.test(sample.header));
    let falseSaved = 0;
    if (written) for (let index = 0; index < timeline.length; index++) {
      const from = Math.max(timeline[index]!.t, done), to = Math.min(timeline[index + 1]?.t ?? written.t, written.t);
      if (/^Saved/u.test(timeline[index]!.header) && to > from) falseSaved += to - from;
    }
    const unasked = written ? timeline.filter(sample => sample.t >= done && sample.t < written.t && !sample.asks).length : 0;
    console.log(`${route} x${rate} ${what}: last input at +${done - start.now} ms; header left "Saved" ${left ? `at +${left.t - start.now} ms` : "NEVER"}; store written ${written ? `at +${written.t - start.now} ms` : "NEVER"}; "Saved" on screen with the OLD stored document after the input: ${written ? `${falseSaved} ms` : "?"}; closing would ask until written: ${unasked === 0 ? "yes" : `NO (${unasked} samples without)`}`);
    console.log(`   proofs ${JSON.stringify(await page.evaluate(() => (window as unknown as { proofs: string[] }).proofs.splice(0)))}`);
    console.log(`   ${timeline.slice(0, 14).map(sample => `+${sample.t - start.now} "${sample.header.slice(0, 40)}" ${sample.asks ? "asks" : "-"} ${sample.revision}`).join(" | ")}`);
  };
  await measure("add a point", () => menu(page, "Actions", add), 8000);
  await measure("undo", () => page.keyboard.press("ControlOrMeta+z"), 8000);
  if (route !== "block2d") {
    await menu(page, "File", /Export Mesh or Block File…|^\d?Export…/u);
    await page.getByRole("combobox", { name: /format/iu }).first().click();
    await page.getByRole("option", { name: /^json\b/iu }).first().click();
    const [download] = await Promise.all([page.waitForEvent("download", { timeout: 60_000 }), page.getByRole("button", { name: /^(Export|Run|Apply|Execute)/u }).last().click()]);
    const file = join(scratch, "block.json");
    await download.saveAs(file);
    const obj = join(scratch, "wavy.obj");
    await writeFile(obj, wavyObj(meshGrid));
    const before = await count(page, "Representations");
    await panel(page, "Artifact", false);
    await pickMesh(page, obj);
    await until(() => count(page, "Representations"), before + 1, "the 20 MB mesh was not imported", 180_000);
    await panel(page, "Artifact", false);
    await page.waitForTimeout(5000);
    await measure("import a block file into the large document", async () => {
      const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 30_000 }), menu(page, "File", /Import (Block )?File…/iu)]);
      await chooser.setFiles(file);
    }, 12_000);
  }
} catch (error) {
  console.log(`ERROR ${(error as Error).message.split("\n").slice(0, 3).join(" ").slice(0, 300)}`);
} finally {
  await browser.close();
  await rm(scratch, { recursive: true, force: true });
}
