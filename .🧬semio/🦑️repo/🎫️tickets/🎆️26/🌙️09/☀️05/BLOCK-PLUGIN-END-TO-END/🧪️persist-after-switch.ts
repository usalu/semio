/** 🧪️ Do edits made after an example switch or after a version checkpoint survive a reload? Baseline (rename, reload), then
 * rename, switch the example, rename again, reload; and in 3D rename, commit a checkpoint, rename again, reload. Reports
 * every `archive-byte-references` console line, the header's save state and the stored revisions.
 *
 * Run: `node 🧪️persist-after-switch.ts <base URL> block3d|block2d baseline|switch|checkpoint …`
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

const [route, ...cases] = process.argv.slice(3) as [string, ...string[]];
const other = route === "block2d" ? "Hexagonal Cut Concrete Forest Right" : "Nakagin Capsule";
const browser = await chromium.launch({ channel: "chrome" });
try {
  for (const name of cases) {
    const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
    const lines: string[] = [];
    try {
      const page = await context.newPage();
      const started = Date.now();
      page.on("console", message => { if (/archive-byte-references|history-unavailable|members-unavailable/u.test(message.text()) || message.type() === "error") lines.push(`${Date.now() - started}ms ${message.type()} ${message.text().replace(/\s+/gu, " ").slice(0, 260)}`); });
      await page.goto(new URL(`/${route}/`, base).href);
      await ready(page);
      const report = async (when: string): Promise<void> => {
        const shown = (await values(page)).name;
        await panel(page, "Inspection", false);
        const state = await page.evaluate(async () => {
          const all = <T,>(request: IDBRequest<T>) => new Promise<T>(done => { request.onsuccess = () => done(request.result); });
          const db = await all(indexedDB.open("semio-local-documents"));
          const transaction = db.transaction(["heads"]);
          const [keys, heads] = await Promise.all([all(transaction.objectStore("heads").getAllKeys()), all(transaction.objectStore("heads").getAll())]);
          db.close();
          const last = localStorage.getItem("semio-local-documents:last");
          const event = new Event("beforeunload", { cancelable: true });
          window.dispatchEvent(event);
          return { asks: event.defaultPrevented, header: document.body.innerText.split("\n").find(line => /^(●\s*)?(Saved|Saving|Not saved|Unsaved)/u.test(line.trim()))?.trim() ?? "", stored: (keys as string[][]).map((key, index) => `${key[0]!.slice(-4)} r${(heads as { revision: number }[])[index]!.revision} ${(heads as { sha256: string }[])[index]!.sha256.slice(0, 6)}${key[0] === last ? " (open)" : ""}`).join(", ") };
        });
        console.log(`   ${when}: screen "${shown}"; header "${state.header}"; leaving ${state.asks ? "asks" : "does not ask"}; store ${state.stored}`);
      };
      const renameTo = async (value: string): Promise<void> => {
        await rename(page, "Name", value, "Tab");
        await page.waitForTimeout(15_000);
        await report(`renamed ${value}, 15 s later`);
      };
      console.log(`== ${route} ${name}`);
      if (name === "baseline") await renameTo("Rename A");
      if (name === "switch") {
        await renameTo("Rename B");
        await page.getByRole("combobox", { name: "Example" }).click();
        await page.getByRole("option", { name: other, exact: true }).click();
        await discard(page);
        const switched = Date.now();
        while (Date.now() - switched < 20_000 && !(await page.locator("[data-semio-document-switch]").isHidden().catch(() => false))) await page.waitForTimeout(500);
        const hung = !(await page.locator("[data-semio-document-switch]").isHidden().catch(() => false));
        await page.screenshot({ path: `${process.env.SEMIO_JOURNEY_SHOTS}/persist-${route}-switched.png` });
        console.log(`   switch ${hung ? "DID NOT END within 20 s" : `ended after ${Date.now() - switched} ms`}; on screen: ${(await page.locator('[role="dialog"],[role="alertdialog"],[role="alert"]').allTextContents()).join(" | ").slice(0, 300)}; ${(await page.locator("body").innerText()).split("\n").filter(line => /unusually|stopped loading|still loading|Not saved|Unsaved/u.test(line)).join(" / ").slice(0, 300)}`);
        const keep = page.getByRole("button", { name: "Keep editing" });
        if (await keep.count()) await keep.click();
        await page.waitForTimeout(2000);
        await renameTo("Rename C").catch(async error => {
          console.log(`   the edit after the switch could not be made: ${(error as Error).message.split("\n")[0]!.slice(0, 160)}`);
          await report("after the failed edit");
        });
      }
      if (name === "history") {
        await renameTo("Before revision");
        await page.getByText("History", { exact: true }).first().click({ timeout: 8000 });
        await page.waitForTimeout(1500);
        console.log(`   history panel: ${(await page.locator("body").innerText()).split("ACTIONS")[1]?.replace(/\s+/gu, " ").slice(0, 500)}`);
        await page.screenshot({ path: `${process.env.SEMIO_JOURNEY_SHOTS}/persist-${route}-history.png` });
      }
      if (name === "checkin" || name === "alternative") {
        await renameTo("Before revision");
        await page.getByText("History", { exact: true }).first().click({ timeout: 8000 });
        await page.getByText(name === "checkin" ? /^Check In/u : "Create Alternative", { exact: name !== "checkin" }).first().click({ timeout: 8000 });
        await page.waitForTimeout(3000);
        await report(`after ${name}`);
        await page.getByText("History", { exact: true }).first().click({ timeout: 8000 });
        await renameTo("After revision");
      }
      if (name === "checkpoint") {
        await renameTo("Before checkpoint");
        await page.getByText("History", { exact: true }).first().click({ timeout: 8000 });
        await page.getByText("Commit Checkpoint", { exact: true }).first().click({ timeout: 8000 });
        await page.waitForTimeout(3000);
        await page.getByText("History", { exact: true }).first().click({ timeout: 8000 });
        await renameTo("After checkpoint");
      }
      await page.reload();
      await ready(page);
      await page.waitForTimeout(3000);
      await report("after reload");
      console.log(lines.length ? `   console: ${lines.slice(0, 6).join("\n   console: ")}` : "   console: no archive-byte-references line, no error");
    } catch (error) {
      console.log(`ERROR ${name} ${(error as Error).message.split("\n").slice(0, 3).join(" ").slice(0, 300)}\n   console: ${lines.slice(0, 4).join(" | ")}`);
    } finally {
      await context.close().catch(() => {});
    }
  }
} finally {
  await browser.close();
}
