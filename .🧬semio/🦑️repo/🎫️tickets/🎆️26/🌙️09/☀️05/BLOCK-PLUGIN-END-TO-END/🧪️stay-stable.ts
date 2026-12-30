/** 🧪️ A block editor stays stable for 130 s after opening, untouched and while it is edited: no reload, no
 * "start.reloaded" or "start.stuck", no loading cover, the header never stuck on "Saving", and the edits survive a reload.
 *
 * Run: `node 🧪️stay-stable.ts <base URL> <screenshot folder> block2d block3d block5d`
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
    for (const mode of ["untouched", "editing"] as const) {
      const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
      try {
        const page = await context.newPage();
        const problems: string[] = [];
        let navigations = 0;
        const started = Date.now();
        const at = () => Math.round((Date.now() - started) / 1000);
        page.on("framenavigated", frame => { if (frame === page.mainFrame() && ++navigations > 1) problems.push(`page reloaded at ${at()} s`); });
        page.on("console", message => { if (message.type() === "error" || /start\.(reloaded|stuck)|refused|undeclared-action/u.test(message.text())) problems.push(`${at()} s ${message.text().slice(0, 160)}`); });
        await page.goto(new URL(`/${route}/`, base).href);
        await ready(page);
        const uncovered = at();
        const status = async (): Promise<{ cover: string; header: string }> => page.evaluate(() => ({
          cover: document.body.innerText.split("\n").filter(line => /still loading|unusually long|stopped loading|Opening|could not start|Not saved/iu.test(line)).join(" / ").slice(0, 160),
          header: document.body.innerText.split("\n").find(line => /^(Saved|Saving|Not saved|Unsaved)/u.test(line.trim())) ?? "",
        }));
        const points_ = async (): Promise<number> => {
          const found = (await points(page, group)).filter(row => !row.text.startsWith("(")).length;
          await panel(page, "Artifact", false);
          return found;
        };
        const before = await points_();
        let edits = 0, savingSince = 0;
        const headers = new Set<string>();
        for (let tick = 0; at() < 135; tick++) {
          const now = await status();
          headers.add(now.header);
          if (now.cover) problems.push(`${at()} s ${now.cover}`);
          savingSince = now.header.startsWith("Saving") ? savingSince || at() : 0;
          if (savingSince && at() - savingSince > 10) { problems.push(`header stuck on "${now.header}" since ${savingSince} s`); savingSince = 0; }
          if (mode === "editing" && tick % 25 === 1 && edits < 5) {
            await menu(page, "Actions", add);
            edits++;
            await until(points_, before + edits, `edit ${edits} at ${at()} s had no effect`, 10_000).catch(error => problems.push((error as Error).message.split("\n")[0]!));
          }
          await page.waitForTimeout(1000);
        }
        await page.screenshot({ path: `${out}/stable-${route}-${mode}.png` });
        const kept = await points_();
        await page.reload();
        await ready(page);
        const reloaded = await points_();
        if (reloaded !== before + edits) problems.push(`after the reload ${reloaded} ${group}, expected ${before + edits}`);
        const unique = [...new Set(problems.filter((problem, index) => problem.startsWith("page reloaded at") ? false : problems.indexOf(problem) === index))];
        if (navigations > 2) unique.unshift(`the page reloaded by itself ${navigations - 2} time(s)`);
        console.log(`${unique.length ? "FAIL" : "PASS"} ${route} ${mode}: uncovered after ${uncovered} s, watched 135 s, ${edits} edits (${kept} ${group} before reload, ${reloaded} after), header ${JSON.stringify([...headers])}${unique.length ? `\n     ${unique.slice(0, 6).join("\n     ")}` : ""}`);
      } catch (error) {
        console.log(`FAIL ${route} ${mode}: ${(error as Error).message.split("\n").slice(0, 3).join(" ").slice(0, 300)}`);
        await context.pages()[0]?.screenshot({ path: `${out}/stable-${route}-${mode}-failed.png` }).catch(() => {});
      } finally {
        await context.close().catch(() => {});
      }
    }
  }
} finally {
  await browser.close();
}
