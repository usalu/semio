/** 🧪️ Start time of one block editor: from opening until the drawing is shown and until an edit takes effect, in an empty
 * profile and on the second visit, optionally with the main thread throttled. Reports automatic reloads, loading covers and
 * whether an edit made as soon as the drawing was shown is still there afterwards.
 *
 * Run: `node 🧪️start-time.ts <base URL> block2d|block3d|block5d <cpu rate> <runs> [edit]`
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

const [route, rate, runs, editing] = process.argv.slice(3) as [string, string, string, string | undefined];
const group = { block2d: "Handles", block3d: "Vortices", block5d: "Grips" }[route]!;
const add = { block2d: /Add Handle$/u, block3d: /Add Vortex$/u, block5d: /Add Grip$/u }[route]!;
const load = async (): Promise<string> => (await import("node:os")).loadavg()[0]!.toFixed(1);
const browser = await chromium.launch({ channel: "chrome" });
try {
  for (let run = 1; run <= Number(runs); run++) {
    const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
    for (const visit of ["empty", "second"] as const) {
      const page = await context.newPage();
      const session = await context.newCDPSession(page);
      await session.send("Emulation.setCPUThrottlingRate", { rate: Number(rate) });
      const started = Date.now();
      const at = () => `${((Date.now() - started) / 1000).toFixed(1)}s`;
      const events: string[] = [];
      let navigations = 0;
      page.on("framenavigated", frame => { if (frame === page.mainFrame() && ++navigations > 1) events.push(`PAGE RELOADED ${at()}`); });
      page.on("console", message => { if (/\[os-shell\]|error/iu.test(`${message.type()} ${message.text()}`) && /start|reload|stall|error/iu.test(message.text())) events.push(`${at()} ${message.text().slice(0, 140)}`); });
      await page.goto(new URL(`/${route}/`, base).href);
      const covered = async (): Promise<string> => page.evaluate(() => document.body.innerText.split("\n").filter(line => /still loading|unusually long|stopped loading|Opening|could not start/iu.test(line)).join(" / ").slice(0, 200)).catch(() => "(navigating)");
      let shown = "", first = "";
      const covers = new Set<string>();
      while (Date.now() - started < 120_000) {
        const ready_ = await page.evaluate(() => Boolean(document.querySelector("[data-semio-os-ready]") && document.querySelector("[data-surface-id] canvas"))).catch(() => false);
        const cover = await covered();
        if (cover && cover !== "(navigating)") covers.add(`${at()} ${cover}`.replace(/\d+ s\b/gu, "")), covers.size > 6 && covers.delete([...covers][3]!);
        if (ready_ && !first) first = at();
        if (ready_ && !cover && (await page.locator("[data-semio-document-switch]").isHidden().catch(() => false))) { shown = at(); break; }
        await page.waitForTimeout(250);
      }
      let edit = "";
      if (shown) {
        try {
          const count_ = async (): Promise<number> => (await points(page, group)).filter(row => !row.text.startsWith("(")).length;
          const before = await count_();
          await menu(page, "Actions", add);
          await until(count_, before + 1, "no effect", 15_000);
          edit = `edit took effect at ${at()}`;
          if (editing) {
            const watched = Number(process.env.SEMIO_WATCH_SECONDS ?? 130);
            await page.waitForTimeout(Math.max(0, watched * 1000 - (Date.now() - started)));
            edit += `; ${watched} s after opening ${(await count_()) - before === 1 ? "still there" : `GONE (${await count_()} instead of ${before + 1})`} ${await covered()}`;
          }
        } catch (error) {
          edit = `edit at ${at()} FAILED: ${(error as Error).message.split("\n")[0]!.slice(0, 140)} ${await covered()}`;
        }
      }
      console.log(`${route} x${rate} run ${run} ${visit}: load ${await load()}; first drawing ${first || "none in 120s"}; uncovered ${shown || "never"}; ${edit}${covers.size ? `; covers ${JSON.stringify([...covers])}` : ""}${events.length ? `; ${JSON.stringify(events.slice(0, 5))}` : ""}`);
      await page.close();
    }
    await context.close();
  }
} finally {
  await browser.close();
}
