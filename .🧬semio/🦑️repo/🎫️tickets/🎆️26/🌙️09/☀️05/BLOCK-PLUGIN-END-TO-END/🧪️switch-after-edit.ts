/** 🧪️ Edit, then switch the example at once, after 1 s and after 5 s, in 2D, 3D and 5D: the switch ends within 10 s without
 * any dialog, with the notice "‹name› is kept" and "Back", the header settles on "Saved", "Back" shows the edited document and so does a reload of it
 * from the list. Fails on every unsaved dialog, slow switch or console error, and reports the stored entries and revisions.
 *
 * Run: `node 🧪️switch-after-edit.ts <base URL> <screenshot folder> block2d block3d block5d`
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

const [out, ...routes] = process.argv.slice(3) as string[];
const browser = await chromium.launch({ channel: "chrome" });
try {
  for (const route of routes) {
    const group = { block2d: "Handles", block3d: "Vortices", block5d: "Grips" }[route]!;
    const add = { block2d: /Add Handle$/u, block3d: /Add Vortex$/u, block5d: /Add Grip$/u }[route]!;
    const other = route === "block2d" ? "Hexagonal Cut Concrete Forest Right" : "Nakagin Capsule";
    for (const delay of [0, 1000, 5000]) {
      const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
      const problems: string[] = [];
      const log: string[] = [];
      const started = Date.now();
      try {
        const page = await context.newPage();
        page.on("console", message => {
          const text = `${Date.now() - started}ms ${message.type()} ${message.text().replace(/\s+/gu, " ").slice(0, 300)}`;
          if (message.type() === "error" || message.type() === "warning") log.push(text);
          if (message.type() === "error") problems.push(text);
        });
        await page.goto(new URL(`/${route}/`, base).href);
        await ready(page);
        const store = () => page.evaluate(async () => {
          const all = <T,>(request: IDBRequest<T>) => new Promise<T>(done => { request.onsuccess = () => done(request.result); });
          const db = await all(indexedDB.open("semio-local-documents"));
          const t = db.transaction(["catalogue", "heads"]);
          const [entries, keys, heads] = await Promise.all([all(t.objectStore("catalogue").getAll()), all(t.objectStore("heads").getAllKeys()), all(t.objectStore("heads").getAll())]);
          db.close();
          const last = localStorage.getItem("semio-local-documents:last");
          return `last ${last?.slice(0, 4)}; ` + (entries as { id: string; name: string }[]).map(entry => { const head = (heads as { bytes: number; revision: number }[])[keys.findIndex(key => (key as string[])[0] === entry.id)]; return `${entry.id.slice(0, 4)} "${entry.name}" r${head?.revision} ${head?.bytes}B`; }).join(" | ");
        });
        const count_ = async (): Promise<number> => {
          const found = (await points(page, group)).filter(row => !row.text.startsWith("(")).length;
          await panel(page, "Artifact", false);
          return found;
        };
        const before = await count_();
        await menu(page, "Actions", add);
        await page.waitForTimeout(delay);
        const stored = await store();
        const switched = Date.now();
        await page.getByRole("combobox", { name: "Example" }).click();
        await page.getByRole("option", { name: other, exact: true }).click();
        const dialog = page.getByRole("button", { name: /^(Continue without saving|Stay here)$/u });
        let kept = false, refused = "";
        let done = 0;
        while (Date.now() - switched < 45_000) {
          if (await dialog.count()) { problems.push(`"Unsaved changes" or "Save first" dialog ${Date.now() - switched} ms after the switch`); break; }
          const body = await page.locator("body").innerText();
          kept ||= /is kept/u.test(body);
          refused ||= body.match(/Not applied[^\n]*/u)?.[0] ?? "";
          const hidden = await page.locator("[data-semio-document-switch]").isHidden().catch(() => false);
          const saved = await page.getByText(/^Saved in this browser/u).count();
          if (hidden && saved && Date.now() - switched > 800) { done = Date.now() - switched; break; }
          await page.waitForTimeout(200);
        }
        if (!done && !problems.some(problem => problem.startsWith('"Unsaved'))) problems.push("the switch did not end within 45 s");
        if (done && !kept) problems.push('no "is kept" notice');
        if (refused) problems.push(`notice "${refused}" although nothing was entered`);
        if (done > 10_000) problems.push(`the switch took ${done} ms`);
        const after = await store();
        if (done) {
          await page.getByRole("button", { name: /^Back/u }).first().click({ timeout: 8000 }).catch(() => problems.push('no "Back" offered'));
          await page.waitForTimeout(4000);
          await ready(page);
          if ((await count_()) !== before + 1) problems.push(`Back shows ${await count_()} ${group}, expected ${before + 1}`);
          await page.reload();
          await ready(page);
          if ((await count_()) !== before + 1) problems.push(`after a reload ${await count_()} ${group}, expected ${before + 1}`);
        }
        console.log(`${problems.length ? "FAIL" : "PASS"} ${route} switch ${delay} ms after an edit: ${done ? `${done} ms` : "no end"}\n     before ${stored}\n     after  ${after}${problems.length ? `\n     ${[...new Set(problems)].slice(0, 4).join("\n     ")}\n     log ${log.slice(0, 6).join("\n     log ")}` : ""}`);
      } catch (error) {
        console.log(`FAIL ${route} switch ${delay} ms: ${(error as Error).message.split("\n").slice(0, 3).join(" ").slice(0, 300)}\n     ${log.slice(0, 6).join("\n     ")}`);
      } finally {
        await context.pages()[0]?.screenshot({ path: `${out}/switch-${route}-${delay}.png` }).catch(() => {});
        await context.close().catch(() => {});
      }
    }
  }
} finally {
  await browser.close();
}
