/** 🧪️ Can an import lose work? Document A is edited, exported as X, edited again, and X (or a foreign file) is imported; the
 * run records dialogs, notices, `[os-shell]` lines, the title, the picker, the documents on the device and the stored
 * records, then reloads, edits the imported one and opens every listed document.
 *
 * Run: `node 🧪️import-loss.ts <base URL> <screenshot folder> block2d|block3d own|foreign|untouched|empty|switch`
 */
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

const [out, route, scenario] = process.argv.slice(3) as [string, "block2d" | "block3d", "own" | "foreign" | "untouched" | "empty" | "switch"];
const group = route === "block2d" ? "Handles" : "Vortices";
const add = route === "block2d" ? /Add Handle$/u : /Add Vortex$/u;
const browser = await chromium.launch({ channel: "chrome" });
const profile = { locale: "en-US", viewport: { width: 1440, height: 900 }, acceptDownloads: true } as const;
const open = async (): Promise<Page> => {
  const page = await (await browser.newContext(profile)).newPage();
  await page.addInitScript(() => {
    const seen: string[] = [];
    (window as unknown as { seen: string[] }).seen = seen;
    new MutationObserver(() => {
      for (const element of document.querySelectorAll('[role="status"], [role="alert"]')) {
        const text = element.textContent?.trim().replace(/\s+/gu, " ").slice(0, 160);
        if (text && !seen.includes(text) && !/Unsaved changes|^\u25cf|^Loading|^The editor is loading|^Preparing|^It could not start|^Stored|^Starting/u.test(text)) seen.push(text);
      }
    }).observe(document, { subtree: true, childList: true, characterData: true });
  });
  page.on("console", message => { if (/\[os-shell\]|\[semio|document|import/iu.test(message.text()) && !/original-stock/u.test(message.text())) console.log(`   console ${message.type()}: ${message.text().replace(/\s+/gu, " ").slice(0, 220)}`); });
  await page.goto(new URL(`/${route}/`, base).href);
  await ready(page);
  return page;
};
const stored = (page: Page): Promise<string> => page.evaluate(async () => {
  const all = <T,>(request: IDBRequest<T>) => new Promise<T>(done => { request.onsuccess = () => done(request.result); });
  const db = await new Promise<IDBDatabase>(done => { const request = indexedDB.open("semio-static-store"); request.onsuccess = () => done(request.result); });
  const table = db.transaction("documents").objectStore("documents");
  const [keys, values] = await Promise.all([all(table.getAllKeys()), all(table.getAll())]);
  db.close();
  const records = keys.map((key, index) => `${String(key).split("\n").at(-1)!.slice(-12)}:rev${(values[index] as { revision: number }).revision}:${((values[index] as { body: Blob }).body).size}B`);
  const catalog = Object.entries(localStorage).filter(([key]) => /catalog|document/iu.test(key)).map(([key, value]) => {
    const names = [...value.matchAll(/"documentId":"([^"]+)"[^}]*?(?:"name":"([^"]*)")?/gu)].map(match => `${match[1]!.slice(-12)}${match[2] === undefined ? "" : `=${match[2]}`}`);
    return `${key.slice(0, 40)}[${[...new Set(names)].join(",")}]`;
  });
  return `records ${records.join(" ")} | local ${catalog.join(" ")}`;
});
const state = async (page: Page, when: string): Promise<void> => {
  const shown = await values(page);
  const points_ = (await points(page, group)).filter(row => !row.text.startsWith("(")).length;
  await panel(page, "Artifact", false);
  await panel(page, "Inspection", false);
  const picker = (await page.getByRole("combobox", { name: "Example" }).textContent())?.trim();
  const notices = await page.evaluate(() => (window as unknown as { seen: string[] }).seen.splice(0));
  console.log(` ${when}: on screen "${shown.name}" ${points_} ${group}; title "${await page.title()}"; picker "${picker}"${notices.length ? `; notices ${JSON.stringify(notices)}` : ""}`);
  console.log(`   ${await stored(page)}`);
  await page.screenshot({ path: `${out}/loss-${route}-${scenario}-${when.replace(/[^a-z0-9]+/giu, "-")}.png` });
};
const library = async (page: Page): Promise<string[]> => {
  await menu(page, "File", /Recent Documents…/u);
  await page.waitForTimeout(1500);
  const dialog = page.locator('[role="dialog"]').last();
  const text = ((await dialog.textContent()) ?? "").replace(/\s+/gu, " ");
  const entries = await dialog.getByRole("button").allTextContents();
  console.log(`   library "${text.slice(0, 400)}"`);
  await page.keyboard.press("Escape");
  await page.waitForTimeout(500);
  return entries.filter(entry => /Kept since|Open now/u.test(entry));
};
const everyEntry = async (page: Page, when: string): Promise<void> => {
  const entries = await library(page);
  for (const [index] of entries.entries()) {
    await menu(page, "File", /Recent Documents…/u);
    await page.waitForTimeout(1200);
    await page.locator('[role="dialog"]').last().getByRole("button").filter({ hasText: /Kept since|Open now/u }).nth(index).click();
    await discard(page);
    await page.waitForTimeout(3000);
    await page.keyboard.press("Escape");
    await ready(page);
    await state(page, `${when}, library entry ${index + 1}`);
  }
};
const edit = async (page: Page, name: string, additions = 1): Promise<void> => {
  for (let round = 0; round < additions; round++) {
    await menu(page, "Actions", add);
    await page.waitForTimeout(2000);
  }
  await rename(page, "Name", name, "Tab");
  await page.waitForTimeout(3000);
};
const exportAs = async (page: Page, name: string): Promise<string> => {
  const [download] = await Promise.all([page.waitForEvent("download", { timeout: 30_000 }), menu(page, "File", /^Export Document$/u)]);
  const file = `${out}/${route}-${scenario}-${name}.semio-archive`;
  await download.saveAs(file);
  return file;
};
const importFile = async (page: Page, file: string): Promise<void> => {
  const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 15_000 }), menu(page, "File", /^Import Document/u)]);
  await chooser.setFiles(file);
  await discard(page);
  await page.waitForTimeout(6000);
  await ready(page);
};
try {
  console.log(`== ${route} ${scenario}`);
  let foreign = "";
  if (scenario === "foreign" || scenario === "untouched" || scenario === "empty") {
    const other = await open();
    await edit(other, "Foreign-F", 3);
    await state(other, "other profile F");
    foreign = await exportAs(other, "F");
    await other.context().close();
  }
  const page = await open();
  await state(page, "opened");
  if (scenario === "own" || scenario === "foreign" || scenario === "switch") {
    await edit(page, "Alpha-1");
    await state(page, "A with edit 1");
    const x = await exportAs(page, "X");
    await edit(page, "Alpha-2");
    await state(page, "A with edit 2, before import");
    await importFile(page, scenario === "foreign" ? foreign : x);
  } else {
    if (scenario === "empty") {
      await menu(page, "File", /^\d?New(?!\p{L})/u);
      await discard(page);
      await page.waitForTimeout(4000);
      await state(page, "new empty document");
    }
    await importFile(page, foreign);
  }
  await state(page, "after import");
  if (scenario === "switch") {
    await page.getByRole("combobox", { name: "Example" }).click();
    await page.getByRole("option", { name: route === "block2d" ? "Hexagonal Cut Concrete Forest Right" : "Nakagin Capsule", exact: true }).click();
    await discard(page);
    await page.waitForTimeout(4000);
    await state(page, "after switching the example");
    await menu(page, "Edit", /^Undo/u);
    await page.waitForTimeout(3000);
    await state(page, "after Undo of the switch");
    await everyEntry(page, "after switch");
  } else {
    await edit(page, "Xray-3");
    await state(page, "imported one with edit 3");
    await page.reload();
    await ready(page);
    await state(page, "after reload");
    await page.reload();
    await ready(page);
    await state(page, "after a second reload");
    await everyEntry(page, "end");
  }
} catch (error) {
  console.log(`ERROR ${(error as Error).message.split("\n").slice(0, 3).join(" ").slice(0, 400)}`);
} finally {
  await browser.close();
}
