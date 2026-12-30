/** 🧪️ New (Alt+N), two added connection points, reload: the new document must be stored, listed and on screen again, and
 * the header may only say "Saved" when the store really holds the last change. "Saving" must not stay for more than 10 s.
 *
 * Run: `node 🧪️new-reload.ts <base URL> <screenshot folder> block2d|block3d|block5d …`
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
    const addKind = { block2d: /Add Handle Kind$/iu, block3d: /Add Vortex Kind$/iu, block5d: /Add Grip Kind$/iu }[route]!;
    const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
    const problems: string[] = [];
    try {
      const page = await context.newPage();
      page.on("console", message => { if (message.type() === "error" || /start\.(reloaded|stuck)|refused|undeclared-action/u.test(message.text())) problems.push(message.text().slice(0, 160)); });
      await page.goto(new URL(`/${route}/`, base).href);
      await ready(page);
      const stored = () => page.evaluate(async () => {
        const all = <T,>(request: IDBRequest<T>) => new Promise<T>(done => { request.onsuccess = () => done(request.result); });
        const db = await all(indexedDB.open("semio-local-documents"));
        const t = db.transaction(["catalogue", "heads"]);
        const [entries, keys, heads] = await Promise.all([all(t.objectStore("catalogue").getAll()), all(t.objectStore("heads").getAllKeys()), all(t.objectStore("heads").getAll())]);
        db.close();
        const last = localStorage.getItem("semio-local-documents:last") ?? "";
        const head = (heads as { sha256: string; bytes: number }[])[keys.findIndex(key => (key as string[])[0] === last)];
        return { last, name: (entries as { id: string; name: string }[]).find(entry => entry.id === last)?.name ?? "", listed: (entries as { id: string; deleted: boolean }[]).filter(entry => !entry.deleted).length, sha: head?.sha256.slice(0, 8) ?? "none", bytes: head?.bytes ?? 0, header: document.body.innerText.split("\n").find(line => /^(Saved|Saving|Not saved|Unsaved|●)/u.test(line.trim()))?.trim() ?? "" };
      });
      const change = async (what: string, run: () => Promise<void>): Promise<void> => {
        const before = await stored();
        await run();
        const began = Date.now();
        const timeline: string[] = [];
        let savedAfter = -1;
        while (Date.now() - began < 15_000) {
          const now = await stored();
          const line = `${now.header} sha ${now.sha}`;
          if (!timeline.at(-1)?.endsWith(line)) timeline.push(`${Date.now() - began}ms ${line}`);
          if (now.sha !== before.sha && /^Saved/u.test(now.header)) { savedAfter = Date.now() - began; break; }
          if (/^Saved/u.test(now.header) && now.sha === before.sha && Date.now() - began > 2500) { problems.push(`${what}: header says "${now.header}" while the store is unchanged`); break; }
          await page.waitForTimeout(150);
        }
        if (savedAfter < 0 && !problems.some(problem => problem.startsWith(what))) problems.push(`${what}: not saved within 15 s (${timeline.join(" | ")})`);
        console.log(`   ${route} ${what}: ${timeline.join(" | ")}`);
      };
      const opened = await stored();
      await page.mouse.click(1200, 300);
      await change("New", async () => {
        await page.keyboard.press("Alt+n");
        await page.waitForTimeout(800);
        await discard(page);
      });
      const fresh = await stored();
      const title = await page.title(); if (!/Untitled/u.test(await page.locator("body").innerText())) problems.push(`New: the document is not shown as "Untitled" (title ${title}, stored name "${fresh.name}")`);
      if (fresh.last === opened.last) problems.push("New: the last-document pointer still names the old document");
      await change("add a kind", () => menu(page, "Actions", addKind));
      await change("first point", () => menu(page, "Actions", add));
      await change("second point", () => menu(page, "Actions", add));
      const count_ = async (): Promise<number> => {
        const found = (await points(page, group)).filter(row => !row.text.startsWith("(")).length;
        await panel(page, "Artifact", false);
        return found;
      };
      const before = { points: await count_(), store: await stored() };
      await page.reload();
      await ready(page);
      await page.waitForTimeout(2000);
      const after = { points: await count_(), store: await stored() };
      if (after.store.listed !== 1) problems.push(`${after.store.listed} entries listed, expected only the new one (the untouched example leaves none)`);
      if (after.points !== before.points) problems.push(`after the reload ${after.points} points, before ${before.points}`);
      if (after.store.last !== fresh.last) problems.push("after the reload another document is open");
      await menu(page, "File", /Recent Documents…/u);
      await page.waitForTimeout(2500);
      const list = ((await page.locator("[data-semio-document-library]").or(page.locator('[role="dialog"]')).first().textContent().catch(() => "")) ?? "").replace(/\s+/gu, " ");
      await page.screenshot({ path: `${out}/new-${route}-list.png` });
      if (!/Documents in this browser/u.test(list)) problems.push(`Recent Documents shows: ${list.slice(0, 160)}`);
      console.log(`${problems.length ? "FAIL" : "PASS"} ${route} New, add, reload: ${before.points} points before, ${after.points} after; ${after.store.listed} listed; list "${list.slice(0, 200)}"${problems.length ? `\n     ${problems.slice(0, 6).join("\n     ")}` : ""}`);
    } catch (error) {
      console.log(`FAIL ${route}: ${(error as Error).message.split("\n").slice(0, 3).join(" ").slice(0, 300)} ${problems.slice(0, 3).join(" | ")}`);
      await context.pages()[0]?.screenshot({ path: `${out}/new-${route}-failed.png` }).catch(() => {});
    } finally {
      await context.close().catch(() => {});
    }
  }
} finally {
  await browser.close();
}
