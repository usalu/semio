/** 🧪️ Press-and-release sweep: what a touch long press or a held right button runs when it is let go, and what a right-click
 * on one of several selected markers leaves to be deleted. Each case runs in a fresh profile and reports the menu while
 * held, after release, and the document's counts before and after.
 *
 * Run: `node 🧪️press-release-sweep.ts <base URL> <screenshot folder> <case;case;…>`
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
import { mkdir, mkdtemp, readFile, rm, stat, writeFile } from "node:fs/promises";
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

const out = process.argv[3]!;
const cases = process.argv[4]!.split(";");
const failures: string[] = [];
await mkdir(out, { recursive: true });
const groups = { block2d: "Handles", block3d: "Vortices", block5d: "Grips" } as const;
type Route = keyof typeof groups;
const browser = await chromium.launch({ channel: process.env.SEMIO_BROWSER_CHANNEL || "chrome" });
try {
  for (const name of cases) {
    const [kind, route, where] = name.split(":") as [string, Route, string];
    const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, hasTouch: kind === "long" });
    try {
      const page = await context.newPage();
      const faults: string[] = [];
      page.on("console", message => {
        if (message.type() === "error" || /openVortexSuggestions|undeclared-action/u.test(message.text())) faults.push(message.text().slice(0, 240));
      });
      await page.goto(new URL(`/${route}/`, base).href);
      await ready(page);
      const counts = async () => {
        const points_ = (await points(page, groups[route])).filter(row => !row.text.startsWith("(")).length;
        const parts = route === "block2d" ? 0 : await count(page, "Representations");
        await panel(page, "Artifact", false);
        await panel(page, "Inspection", false);
        return { points: points_, parts };
      };
      const before = await counts();
      const world = page.locator(`[data-surface-id="window:${route}-world"]`).first();
      const at = async (): Promise<{ x: number; y: number; markerId?: string }> => {
        if (where === "marker" || where === "selected-marker") {
          if (route === "block2d") return { x: 720, y: 147 };
          const box = (await world.boundingBox())!;
          const hit = (JSON.parse((await world.getAttribute("data-vortex-hits")) ?? "[]") as { fullId: string; sx: number; sy: number }[]).at(-1)!;
          return { x: box.x + hit.sx, y: box.y + hit.sy, markerId: hit.fullId };
        }
        if (where === "empty") return route === "block2d" ? { x: 1300, y: 780 } : { x: route === "block5d" ? 1380 : 1300, y: 200 };
        if (where === "plan") return { x: 90, y: 780 };
        if (where === "row" || where === "part-row") {
          await panel(page, "Artifact", true);
          const row = page.locator('[role="treeitem"][aria-level="2"]').filter({ hasText: where === "row" ? /(-?\d+\.\d+|· v\d+|g\d+.*°)$/u : /default/u }).first();
          const box = (await row.boundingBox())!;
          return { x: box.x + 40, y: box.y + box.height / 2 };
        }
        const box = (await page.getByRole("menuitem", { name: "Actions", exact: true }).boundingBox())!;
        return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
      };
      const spot = await at();
      if (route !== "block2d" && spot.markerId !== undefined) {
        const surface = await page.evaluate(({ x, y }) => document.elementFromPoint(x, y)?.closest("[data-surface-id]")?.getAttribute("data-surface-id"), spot);
        assert.equal(surface, `window:${route}-world`, "The marker must be on the World input surface");
      }
      const items = async (): Promise<string[]> => (await page.getByRole("menuitem").allTextContents()).filter(item => !/^(File|Edit|View|Actions|Window|Help)$/u.test(item));
      let held: string[] = [];
      let ran = "";
      if (kind === "long") {
        const session = await context.newCDPSession(page);
        await session.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x: spot.x, y: spot.y }] });
        await page.waitForTimeout(1200);
        held = await items();
        await session.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
      } else if (kind === "right") {
        await page.mouse.move(spot.x, spot.y, { steps: 4 });
        await page.waitForTimeout(500);
        await page.mouse.down({ button: "right" });
        await page.waitForTimeout(900);
        held = await items();
        const entry = page.getByRole("menuitem", { name: /^\d?\s*(Add|Duplicate|Delete)/u }).first();
        const box = (await entry.count()) ? await entry.boundingBox() : null;
        if (box) {
          ran = (await entry.textContent()) ?? "";
          await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2, { steps: 8 });
          await page.waitForTimeout(300);
        }
        await page.mouse.up({ button: "right" });
      } else if (kind === "keyboard") {
        const surface = `[data-surface-id="window:${route}-world"]`;
        const keyTarget = '[aria-keyshortcuts*="Shift+F10"]';
        const viewport = page.locator(`${surface}${keyTarget}, ${surface} ${keyTarget}`);
        assert.equal(await viewport.count(), 1, "The World must expose one keyboard context-menu target");
        if (where === "selected-marker") {
          const markers = JSON.parse((await world.getAttribute("data-vortices-json")) ?? "[]") as { fullId: string; interactionId?: string }[];
          assert.ok(markers.find(marker => marker.fullId === spot.markerId)?.interactionId, "The World marker must publish its selection binding");
          await page.mouse.click(spot.x, spot.y);
          await page.waitForFunction(({ surface, markerId }) => {
            const json = document.querySelector(surface)?.getAttribute("data-vortices-json");
            return (JSON.parse(json ?? "[]") as { fullId: string; selected?: boolean }[])
              .some(marker => marker.fullId === markerId && marker.selected === true);
          }, { surface, markerId: spot.markerId }, { timeout: 8000 });
        } else {
          await page.mouse.move(spot.x, spot.y, { steps: 4 });
        }
        await viewport.focus();
        assert.equal(await viewport.evaluate(node => node.ownerDocument.activeElement === node), true, "The World keyboard target must have focus");
        await page.keyboard.press("Shift+F10");
        const shown = await page.waitForFunction(() => Array.from(document.querySelectorAll('[role="menuitem"]')).some(node =>
          (node.textContent?.trim().length ?? 0) > 0 && !/^(File|Edit|View|Actions|Window|Help)$/u.test(node.textContent?.trim() ?? "")), undefined, { timeout: 5000 }).then(() => true, () => false);
        assert.ok(shown, `Keyboard context menu was absent. ${faults.join(" | ")}`);
        if (where === "selected-marker") {
          const selectedAction = route === "block3d" ? "Delete vortex" : "Delete grip";
          await page.getByRole("menuitem", { name: new RegExp(selectedAction, "u") }).waitFor({ timeout: 5000 });
        }
        held = await items();
        await page.keyboard.press("Escape");
      } else {
        await panel(page, "Artifact", true);
        const leaves = page.locator('[role="treeitem"][aria-level="2"]').filter({ hasText: route === "block3d" ? /· v\d+$/u : /g\d+.*°$/u });
        await leaves.nth((await leaves.count()) - 1).click();
        await leaves.nth((await leaves.count()) - 2).click({ modifiers: ["ControlOrMeta"] });
        await panel(page, "Artifact", false);
        await panel(page, "Inspection", false);
        const box = (await world.boundingBox())!;
        const hit = (JSON.parse((await world.getAttribute("data-vortex-hits")) ?? "[]") as { sx: number; sy: number }[]).at(-1)!;
        await page.mouse.click(box.x + hit.sx, box.y + hit.sy, { button: "right" });
        await page.waitForTimeout(2500);
        held = await items();
        const entry = page.getByRole("menuitem", { name: /Delete/u }).first();
        if (await entry.count()) {
          ran = (await entry.textContent()) ?? "";
          await entry.click();
        }
      }
      await page.waitForTimeout(2500);
      const left = await items();
      await page.screenshot({ path: `${out}/sweep-${name.replace(/:/gu, "-")}.png` });
      for (let press = 0; press < 2; press++) await page.keyboard.press("Escape");
      const after = await counts();
      const changed = before.points !== after.points || before.parts !== after.parts;
      if (changed || held.length === 0 || faults.length > 0) failures.push(name);
      console.log(`${changed ? "CHANGED" : "same   "} ${name} ${JSON.stringify(before)} -> ${JSON.stringify(after)} held=${JSON.stringify(held.slice(0, 3))} open-after=${left.length}${ran ? ` released-on=${ran}` : ""}${faults.length ? ` errors=${faults.length}: ${faults[0]}` : ""}`);
    } catch (error) {
      failures.push(name);
      console.log(`ERROR   ${name} ${(error as Error).message.split("\n")[0]!.slice(0, 200)}`);
    } finally {
      await context.close();
    }
  }
} finally {
  await browser.close();
}

if (process.env.SEMIO_ENFORCE_WORLD_MENUS === "1") assert.deepEqual(failures, [], "World context menu scenarios");
