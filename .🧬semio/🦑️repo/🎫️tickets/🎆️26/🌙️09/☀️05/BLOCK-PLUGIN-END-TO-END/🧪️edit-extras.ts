/** 🧪️ Release extras beside `🧪️edit-journey.ts`: the 3D surface brush (hover, place, leave), a 2D marquee over an existing
 * selection (none, one, several selected before), the camera across edits and a reload in 3D, the view memory of 2D and 5D,
 * and one German round per editor. Screenshots go to `SEMIO_JOURNEY_SHOTS`.
 *
 * Run: `node 🧪️edit-extras.ts <base URL> brush|marquee|camera|picker-block2d|picker-block3d|checkpoint-opened|checkpoint-new|ctrlclick-<route>|clipboard-<route>|views-imported-<route>|views-two-<route>|marker-block3d[-de]|marker-block5d|empty-<route>|empty-block3d-bare|names-<route>|own-<route>|menus|memory-edited-<route>|tabs-<w>x<h>-mouse|touch|keys-<w>x<h>|memory-block2d|memory-block5d|german-block2d|german-block3d|german-block5d`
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


const mode = process.argv[3]!;
const shots = process.env.SEMIO_JOURNEY_SHOTS!;
const browser = await chromium.launch({ channel: "chrome" });
const faults: string[] = [];
let failed = 0;
const page = await (await browser.newContext({ locale: mode.startsWith("german") ? "de-DE" : "en-US", viewport: mode === "brush" ? { width: 1100, height: 700 } : { width: 1440, height: 900 } })).newPage();
page.on("pageerror", error => faults.push(`page error: ${error.message}`));
page.on("console", message => {
  if (message.type() === "error" || /\brefused\b|undeclared-action|dropped action|start\.(reloaded|stuck)/u.test(message.text())) faults.push(`${message.type()}: ${message.text().slice(0, 300)}`);
});
const shot = async (name: string): Promise<string> => (await page.screenshot({ path: join(shots, `${mode}-${name}.png`) })).toString("base64");
const step = async (name: string, run: () => Promise<void>): Promise<void> => {
  const errors: string[] = [];
  try { await run(); } catch (error) { errors.push((error as Error).message.split("\n").slice(0, 8).join(" ").slice(0, 600)); await (browser.contexts().at(-1)?.pages()[0] ?? page).screenshot({ path: join(shots, `${mode}-${name.replace(/[^a-z0-9]+/giu, "-")}-failed.png`) }).catch(() => {}); }
  if (faults.length) errors.push(`${faults.length} console fault(s), first: ${faults[0]}`);
  faults.length = 0;
  failed += errors.length ? 1 : 0;
  console.log(`${errors.length ? "FAIL" : "PASS"} ${mode} ${name}${errors.length ? `\n     ${errors.join("\n     ")}` : ""}`);
};
const open = async (route: string): Promise<void> => {
  await page.goto(new URL(`/${route}/`, base).href);
  await ready(page);
};
const selectedRows = async (group: string): Promise<number[]> => (await points(page, group)).flatMap((row, index) => (row.selected ? [index] : []));
try {
  if (mode === "brush") {
    const at = { x: Number(process.env.SEMIO_BRUSH_X ?? 570), y: Number(process.env.SEMIO_BRUSH_Y ?? 306) };
    const surface = page.locator('[data-surface-id="window:block3d-world"]').first();
    const hits = async (): Promise<{ fullId: string; sx: number; sy: number }[]> => JSON.parse((await surface.getAttribute("data-vortex-hits")) ?? "[]");
    let initial = 0, clean = "";
    let before: string[] = [];
    const settle = async (): Promise<void> => {
      await panel(page, "Artifact", false);
      await panel(page, "Inspection", false);
      await page.waitForTimeout(1500);
    };
    await step("open and arm the surface brush", async () => {
      await open("block3d");
      initial = await count(page, "Vortices");
      await settle();
      await page.getByRole("button", { name: /^Surface brush/u }).first().click();
      await page.mouse.move(1050, 560);
      await page.waitForTimeout(1500);
      before = (await hits()).map(hit => hit.fullId);
      clean = await shot("before");
    });
    await step("moving over the slab shows a preview", async () => {
      await page.mouse.move(at.x - 30, at.y, { steps: 5 });
      await page.mouse.move(at.x, at.y, { steps: 8 });
      await page.waitForTimeout(1500);
      assert.ok(await changed(page, clean, await shot("hover")) > 0.00002, "nothing appears under the brush");
    });
    await step("one click places exactly one vortex under the pointer", async () => {
      await page.mouse.down();
      await page.waitForTimeout(60);
      await page.mouse.up();
      await page.waitForTimeout(2500);
      await shot("after");
      const box = (await surface.boundingBox())!;
      const placed = (await hits()).filter(hit => !before.includes(hit.fullId));
      console.log(`     pointer ${JSON.stringify(at)}, new ${JSON.stringify(placed.map(hit => ({ id: hit.fullId, x: box.x + hit.sx, y: box.y + hit.sy })))}`);
      assert.equal(placed.length, 1, "not exactly one new vortex");
      assert.ok(Math.hypot(box.x + placed[0]!.sx - at.x, box.y + placed[0]!.sy - at.y) < 25, "the new vortex is not under the pointer");
      await until(() => count(page, "Vortices"), initial + 1, "the artifact tree does not show one more vortex");
      await shot("tree");
    });
    await step("undo removes it", async () => {
      await settle();
      await menu(page, "Edit", /^Undo/u);
      await until(() => count(page, "Vortices"), initial, "undo did not remove the placed vortex");
    });
  } else if (mode === "marquee") {
    const clip = { x: 140, y: 90, width: 1160, height: 750 };
    const quiet = async (): Promise<string> => {
      await panel(page, "Artifact", false);
      await panel(page, "Inspection", false);
      await page.mouse.move(1300, 800);
      await page.waitForTimeout(800);
      return (await page.screenshot({ clip })).toString("base64");
    };
    const pick = async (x: number, y: number, add = false): Promise<void> => {
      await quiet();
      if (add) await page.keyboard.down("Shift");
      await page.mouse.click(x, y);
      if (add) await page.keyboard.up("Shift");
      await page.waitForTimeout(1200);
    };
    let inside: number[] = [];
    await step("open and learn which handle lies in the rectangle", async () => {
      await open("block2d");
      await pick(478, 312);
      inside = await selectedRows("Handles");
      assert.equal(inside.length, 1, "one click did not select one handle");
    });
    for (const [name, before] of [["none", []], ["one", [[720, 157]]], ["several", [[720, 157], [863, 199]]]] as const) {
      await step(`marquee with ${name} selected before selects the rectangle and does not pan`, async () => {
        await open("block2d");
        for (const [index, [x, y]] of before.entries()) await pick(x, y, index > 0);
        assert.equal((await selectedRows("Handles")).length, before.length, `${name}: the selection before the drag is not what was clicked`);
        const still = await quiet();
        await page.mouse.move(340, 80);
        await page.mouse.down();
        await page.mouse.move(450, 200, { steps: 8 });
        await page.mouse.move(560, 330, { steps: 8 });
        await shot(`${name}-dragging`);
        await page.mouse.up();
        const after = await quiet();
        await shot(`${name}-after`);
        const moved = await changed(page, still, after);
        const selected = await selectedRows("Handles");
        console.log(`     ${name}: changed pixels ${moved.toFixed(3)}, selected rows ${JSON.stringify(selected)}, expected ${JSON.stringify(inside)}`);
        assert.ok(moved < 0.05, "the view moved");
        assert.deepEqual(selected, inside, "the marquee did not select what the rectangle covers");
      });
    }
    await step("a Shift marquee adds to the selection and does not pan", async () => {
      await open("block2d");
      await pick(720, 157);
      const clicked = await selectedRows("Handles");
      const still = await quiet();
      await page.keyboard.down("Shift");
      await page.mouse.move(340, 80);
      await page.mouse.down();
      await page.mouse.move(560, 330, { steps: 12 });
      await page.mouse.up();
      await page.keyboard.up("Shift");
      const after = await quiet();
      await shot("shift-after");
      assert.ok(await changed(page, still, after) < 0.05, "the view moved");
      assert.deepEqual(await selectedRows("Handles"), [...clicked, ...inside].sort((x, y) => x - y), "Shift did not add the rectangle to the selection");
    });
    await step("dragging a selected handle moves it", async () => {
      await open("block2d");
      await pick(720, 157);
      const [index] = await selectedRows("Handles");
      const before = (await points(page, "Handles"))[index!]!.text;
      await quiet();
      await shot("drag-handle-before");
      await page.mouse.move(720, 157);
      await page.mouse.down();
      await page.mouse.move(800, 170, { steps: 12 });
      await page.mouse.up();
      await quiet();
      await shot("drag-handle-after");
      await until(async () => (await points(page, "Handles"))[index!]!.text !== before, true, "the handle did not move");
      console.log(`     handle row ${before} -> ${(await points(page, "Handles"))[index!]!.text}`);
    });
  } else if (mode.startsWith("picker-")) {
    const route = mode.slice("picker-".length);
    const picker = async (): Promise<string> => (await page.getByRole("combobox", { name: "Example" }).textContent())?.trim() ?? "";
    const other = route === "block2d" ? "Hexagonal Cut Concrete Forest Right" : "Nakagin Capsule";
    await step("the picker names the example right after switching", async () => {
      await open(route);
      console.log(`     opened: ${await picker()}`);
      await page.getByRole("combobox", { name: "Example" }).click();
      await page.getByRole("option", { name: other, exact: true }).click();
      await discard(page);
      await page.waitForTimeout(3000);
      await shot("switched");
      console.log(`     after switch: ${await picker()}`);
      assert.ok((await picker()).includes(other), `the picker says ${await picker()} instead of ${other}`);
    });
    await step("the picker names it after a reload", async () => {
      await page.reload();
      await ready(page);
      await shot("reloaded");
      console.log(`     after reload: ${await picker()}, document ${(await values(page)).name}`);
      assert.ok((await picker()).includes(other), `the picker says ${await picker()} instead of ${other}`);
    });
  } else if (mode === "checkpoint-opened" || mode === "checkpoint-new") {
    await step("edit, commit a checkpoint, switch to the viewer and back keeps the edit", async () => {
      await open("block2d");
      if (mode === "checkpoint-new") {
        await menu(page, "File", /^\d?New(?!\p{L})/u);
        await discard(page);
        await page.waitForTimeout(4000);
      }
      const handles = async (): Promise<number> => (await points(page, "Handles")).filter(row => !row.text.startsWith("(")).length;
      const initial = await handles();
      await menu(page, "Actions", /Add Handle$/u);
      await until(() => handles(), initial + 1, "no handle was added");
      await panel(page, "Artifact", false);
      await page.getByText("History", { exact: true }).first().click({ timeout: 8000 });
      await page.getByText("Commit Checkpoint", { exact: true }).first().click({ timeout: 8000 });
      await page.waitForTimeout(2500);
      await shot("committed");
      await page.getByText("Viewer", { exact: true }).first().click({ timeout: 8000 });
      await discard(page);
      await page.waitForTimeout(5000);
      await shot("viewer");
      await page.getByText("Editor", { exact: true }).first().click({ timeout: 8000 });
      await discard(page);
      await page.waitForTimeout(5000);
      await shot("back");
      await until(() => handles(), initial + 1, "the edit is gone after switching the editor");
    });
  } else if (mode.startsWith("tabs-")) {
    const [size, input] = mode.slice("tabs-".length).split("-") as [string, "mouse" | "touch"];
    const [width, height] = size.split("x").map(Number) as [number, number];
    const context = await browser.newContext({ locale: "en-US", viewport: { width, height }, hasTouch: input === "touch", isMobile: input === "touch" && width < 500 });
    const small = await context.newPage();
    small.on("pageerror", error => faults.push(`page error: ${error.message}`));
    small.on("console", message => {
      if (message.type() === "error" || /\brefused\b|undeclared-action|dropped action|start\.(reloaded|stuck)/u.test(message.text())) faults.push(`${message.type()}: ${message.text().slice(0, 300)}`);
    });
    for (const route of ["block2d", "block3d", "block5d"]) {
      for (const name of ["Artifact", "Inspection"] as const) {
        await step(`${route}: ${name} tab pressed in its middle opens and closes`, async () => {
          await small.goto(new URL(`/${route}/`, base).href);
          await ready(small);
          const content = name === "Inspection" ? small.getByRole("textbox", { name: "Name", exact: true }) : small.locator('[role="treeitem"][aria-level="1"]').filter({ hasText: /^(Handles|Vortices|Grips)$/u });
          const phone = width < 500;
          const press = async (label: string = phone ? "Panel" : name): Promise<void> => {
            const box = await small.getByRole("button", { name: label, exact: true }).first().boundingBox();
            assert.ok(box, `no ${label} button`);
            const [x, y] = [box.x + box.width / 2, box.y + box.height / 2];
            if (input === "touch") await small.touchscreen.tap(x, y);
            else await small.mouse.click(x, y);
            await small.waitForTimeout(1500);
          };
          assert.equal(await content.count(), 0, `the ${name} panel was already open`);
          await press();
          if (phone && (await content.count()) === 0) await press(name);
          await small.screenshot({ path: join(shots, `${mode}-${route}-${name}-open.png`) });
          assert.ok((await content.count()) > 0, `one press did not open the ${name} panel`);
          if (phone) {
            await press(name);
            await small.screenshot({ path: join(shots, `${mode}-${route}-${name}-tab-again.png`) });
            assert.equal(await content.count(), 0, `pressing the open ${name} drawer tab did not fold the drawer`);
          } else await press();
          await small.screenshot({ path: join(shots, `${mode}-${route}-${name}-closed.png`) });
          assert.equal(await content.count(), 0, `a second press did not close the ${name} panel`);
        });
      }
    }
  } else if (mode.startsWith("keys-")) {
    const [width, height] = mode.slice("keys-".length).split("x").map(Number) as [number, number];
    const small = await (await browser.newContext({ locale: "en-US", viewport: { width, height } })).newPage();
    small.on("pageerror", error => faults.push(`page error: ${error.message}`));
    small.on("console", message => {
      if (message.type() === "error" || /\brefused\b|undeclared-action|dropped action|start\.(reloaded|stuck)/u.test(message.text())) faults.push(`${message.type()}: ${message.text().slice(0, 300)}`);
    });
    const focus = () => small.evaluate(() => {
      const active = document.activeElement as HTMLElement | null;
      return { inPanel: Boolean(active?.closest('[data-slot="panel"]') ?? (active?.hasAttribute("data-tab-id") && window.innerWidth < 500 ? active : null)), tab: active?.getAttribute("data-tab-id") ?? null, field: Boolean(active?.matches("input,textarea,select")), what: `${active?.tagName} ${active?.getAttribute("role") ?? ""} ${(active?.getAttribute("aria-label") ?? active?.textContent ?? "").trim().slice(0, 30)}` };
    });
    for (const route of ["block2d", "block3d", "block5d"]) {
      for (const name of ["Artifact", "Inspection"] as const) {
        await step(`${route}: ${name} by keyboard`, async () => {
          await small.goto(new URL(`/${route}/`, base).href);
          await ready(small);
          const content = name === "Inspection" ? small.getByRole("textbox", { name: "Name", exact: true }) : small.locator('[role="treeitem"][aria-level="1"]').filter({ hasText: /^(Handles|Vortices|Grips)$/u });
          const phone = width < 500;
          const selection = async (): Promise<string> => (await small.locator(`[data-surface-id^="window:${route}-"]`).first().evaluate(surface => surface.getAttribute("data-guest-selection-json") ?? surface.getAttribute("data-selection-json") ?? "")) ?? "";
          if (!phone) {
            await small.getByRole("button", { name: "Artifact", exact: true }).first().click();
            await small.locator('[role="treeitem"][aria-level="2"]').first().click();
            await small.waitForTimeout(800);
            await small.getByRole("button", { name: "Artifact", exact: true }).first().click();
            await small.waitForTimeout(800);
          }
          if (!phone && (await content.count()) > 0) {
            console.log(`     the ${name} panel was already open after the selection; closed it first`);
            await small.getByRole("button", { name, exact: true }).first().click();
            await small.waitForTimeout(1200);
          }
          const selected = await selection();
          const tab = small.getByRole("button", { name: phone ? "Panel" : name, exact: true }).first();
          await tab.focus();
          const id = (await focus()).tab;
          await small.keyboard.press("Enter");
          await small.waitForTimeout(1500);
          await small.screenshot({ path: join(shots, `${mode}-${route}-${name}-open.png`) });
          if (phone && name === "Inspection") {
            console.log(`     after Enter on Panel the focus is on ${(await focus()).what}`);
            await small.getByRole("button", { name, exact: true }).first().focus();
            await small.keyboard.press("Enter");
            await small.waitForTimeout(1200);
          }
          assert.ok((await content.count()) > 0, "Enter did not open the panel");
          const opened = await focus();
          assert.ok(opened.inPanel, `focus is not in the panel after Enter: ${opened.what}`);
          const visited = [opened.what];
          for (let press = 0; press < 3; press++) {
            await small.keyboard.press("Tab");
            await small.waitForTimeout(300);
            const at = await focus();
            visited.push(at.what);
            assert.ok(at.inPanel, `Tab ${press + 1} left the panel: ${at.what}`);
          }
          assert.ok(new Set(visited).size > 1, `Tab does not move: ${visited.join(" / ")}`);
          const before = await focus();
          await small.keyboard.press("Escape");
          await small.waitForTimeout(1200);
          assert.equal(await content.count(), 0, `one Escape on ${before.what} did not close the panel`);
          const after = await focus();
          assert.ok(phone ? after.what.includes("Panel") : after.tab === id, `focus is not back on the tab: ${after.what}`);
          assert.equal(await selection(), selected, "the selection changed");
          console.log(`     visited ${JSON.stringify(visited)}`);
        });
      }
    }
  } else if (mode.startsWith("own-")) {
    const route = mode.slice("own-".length);
    const picker = async (): Promise<string> => (await page.getByRole("combobox", { name: "Example" }).textContent())?.trim() ?? "";
    await step("an imported document of one's own is named by the picker after a reload", async () => {
      await open(route);
      await rename(page, "Name", "My own block", "Tab");
      await page.waitForTimeout(2000);
      const [download] = await Promise.all([page.waitForEvent("download", { timeout: 30_000 }), menu(page, "File", /^Export Document$/u)]);
      const file = join(shots, `${mode}.semio-archive`);
      await download.saveAs(file);
      await open(route);
      const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 15_000 }), menu(page, "File", /^Import Document/u)]);
      await chooser.setFiles(file);
      await discard(page);
      await page.waitForTimeout(3000);
      await ready(page);
      await page.reload();
      await ready(page);
      await shot("own-reloaded");
      const name = (await values(page)).name;
      console.log(`     after reload: document ${name}, picker ${await picker()}`);
      assert.equal(name, "My own block", "the imported document is not on screen after the reload");
      assert.ok((await picker()).includes("My own"), `the picker says ${await picker()}`);
    });
    await step("after No example and a reload the picker names the document on screen", async () => {
      await open(route);
      await page.getByRole("combobox", { name: "Example" }).click();
      await page.getByRole("option", { name: "No example", exact: true }).click();
      await discard(page);
      await page.waitForTimeout(3000);
      const chosen = { name: (await values(page)).name, picker: await picker() };
      await shot("none-chosen");
      await page.reload();
      await ready(page);
      const reloaded = { name: (await values(page)).name, picker: await picker() };
      await shot("none-reloaded");
      console.log(`     chosen ${JSON.stringify(chosen)}, after reload ${JSON.stringify(reloaded)}`);
      assert.ok(reloaded.name ? reloaded.picker.includes(reloaded.name.slice(0, 12)) : /No example/u.test(reloaded.picker), "the picker does not name what is on screen");
    });
  } else if (mode === "menus" || mode === "menus-de") {
    const german = mode === "menus-de";
    const words = german
      ? { export: /(Netz|Gitter).*(exportieren)/iu, more: /Weitere Formate/u, kind: /^\d?Art/u, actions: /^\d?(Aktionen|Actions)/u, extra: ["JSON", "ZIP", "Text", "BRep"] }
      : { export: /Export mesh or block file/iu, more: /More formats/u, kind: /^\d?Kind/u, actions: /^\d?Actions/u, extra: ["JSON", "ZIP", "Text", "BRep"] };
    const openWorld = async (): Promise<void> => {
      await open("block3d");
      if (!german) return;
      await page.getByRole("button", { name: /^(DE|Deutsch \(DE\))$/u }).or(page.getByText("DE", { exact: true })).first().click();
      await page.waitForTimeout(3000);
    };
    const surface = page.locator('[data-surface-id="window:block3d-world"]').first();
    const added = async (before: string[]): Promise<string[]> => (await page.getByRole("menuitem").allTextContents()).filter(item => !before.includes(item));
    await step("empty space lists the six mesh formats and More formats", async () => {
      await openWorld();
      await page.mouse.click(1300, 200, { button: "right" });
      const parent = page.getByRole("menuitem", { name: words.export }).first();
      await parent.waitFor({ timeout: 8000 });
      let before = await page.getByRole("menuitem").allTextContents();
      await parent.click();
      await page.waitForTimeout(1500);
      const direct = await added(before);
      await shot("export-submenu");
      console.log(`     ${JSON.stringify(direct)}`);
      for (const [index, format] of ["GLB", "glTF", "OBJ", "STL", "PLY", "PNG"].entries()) assert.match(direct[index] ?? "", new RegExp(`^\\d?${format}`, "u"), `entry ${index + 1} is not ${format}`);
      assert.match(direct[6] ?? "", words.more, "no More formats group");
      before = await page.getByRole("menuitem").allTextContents();
      await page.getByRole("menuitem", { name: words.more }).last().click();
      await page.waitForTimeout(1500);
      const more = await added(before);
      await shot("more-formats");
      console.log(`     more ${JSON.stringify(more)}`);
      for (const format of words.extra) assert.ok(more.some(item => item.includes(format)), `More formats lacks ${format}`);
      assert.ok(![...direct, ...more].some(item => words.actions.test(item)), "a group is still called Actions");
    });
    await step("a vortex offers its kinds in Kind, and choosing one can be undone", async () => {
      await openWorld();
      const rows = async (): Promise<string[]> => (await points(page, "Vortices")).map(row => row.text);
      const original = await rows();
      await panel(page, "Artifact", false);
      await panel(page, "Inspection", false);
      const box = (await surface.boundingBox())!;
      const hit = (JSON.parse((await surface.getAttribute("data-vortex-hits")) ?? "[]") as { fullId: string; sx: number; sy: number }[]).at(-1)!;
      await page.mouse.click(box.x + hit.sx, box.y + hit.sy, { button: "right" });
      const kind = page.getByRole("menuitem", { name: words.kind }).first();
      await kind.waitFor({ timeout: 8000 });
      const before = await page.getByRole("menuitem").allTextContents();
      assert.ok(!before.some(item => words.actions.test(item)), "a group is still called Actions");
      await kind.click();
      await page.waitForTimeout(1500);
      const kinds = await added(before);
      await shot("kinds");
      console.log(`     ${hit.fullId} kinds ${JSON.stringify(kinds)}`);
      const current = original.at(-1)!;
      const other = page.getByRole("menuitem", { name: /c-t/u }).last();
      await other.click();
      await until(async () => (await rows()).at(-1) !== current, true, "choosing a kind did not change the vortex");
      console.log(`     ${current} -> ${(await rows()).at(-1)}`);
      await panel(page, "Artifact", false);
      await menu(page, german ? "Bearbeiten" : "Edit", german ? /^Rückgängig/u : /^Undo/u);
      await until(() => rows(), original, "undo did not restore the kind");
    });
  } else if (mode.startsWith("views-imported-") || mode.startsWith("views-two-")) {
    const two = mode.startsWith("views-two-");
    const route = mode.slice(two ? "views-two-".length : "views-imported-".length);
    const boards = page.locator(`[data-surface-id="window:${route}-board"], [data-surface-id^="window:${route}-board"]`);
    const settle = async (): Promise<void> => {
      await panel(page, "Artifact", false);
      await panel(page, "Inspection", false);
      await page.mouse.move(2, 450);
      await page.waitForTimeout(2500);
    };
    const pictures = async (): Promise<string[]> => {
      await settle();
      const shown: string[] = [];
      for (let index = 0; index < (await boards.count()); index++) shown.push((await boards.nth(index).screenshot()).toString("base64"));
      return shown;
    };
    const zoom = async (index: number, amount: number): Promise<void> => {
      const box = (await boards.nth(index).boundingBox())!;
      await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      await page.mouse.wheel(0, amount);
      await page.waitForTimeout(1500);
    };
    let kept: string[] = [];
    await step(two ? "two windows are zoomed differently" : "an imported document is zoomed", async () => {
      await open(route);
      if (two) {
        await menu(page, "Window", route === "block2d" ? /Node Kind$/u : /Plan$/u);
        await page.waitForTimeout(3000);
        assert.equal(await boards.count(), 2, `no second board window: ${await boards.count()}`);
      } else {
        await rename(page, "Name", "Imported view", "Tab");
        await page.waitForTimeout(2000);
        const [download] = await Promise.all([page.waitForEvent("download", { timeout: 30_000 }), menu(page, "File", /^Export Document$/u)]);
        const file = join(shots, `${mode}.semio-archive`);
        await download.saveAs(file);
        await open(route);
        const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 15_000 }), menu(page, "File", /^Import Document/u)]);
        await chooser.setFiles(file);
        await discard(page);
        await page.waitForTimeout(3000);
        await ready(page);
      }
      const before = await pictures();
      await zoom(0, -500);
      if (two) await zoom(1, 300);
      kept = await pictures();
      await shot("zoomed");
      for (let index = 0; index < kept.length; index++) assert.ok((await changed(page, before[index]!, kept[index]!)) > 0.02, `window ${index + 1} did not zoom`);
      if (two) assert.ok((await changed(page, kept[0]!, kept[1]!)) > 0.02, "both windows show the same view");
    });
    await step("a reload keeps each view", async () => {
      await page.reload();
      await ready(page);
      await page.waitForTimeout(3000);
      const again = await pictures();
      await shot("reloaded");
      assert.equal(again.length, kept.length, "another number of board windows after the reload");
      for (let index = 0; index < kept.length; index++) assert.ok((await changed(page, kept[index]!, again[index]!)) < 0.02, `window ${index + 1} is not where the person left it`);
    });
  } else if (mode === "marker-block3d" || mode === "marker-block5d" || mode === "marker-block3d-de") {
    const german = mode.endsWith("-de");
    const route = mode.split("-")[1]!;
    const [group, part] = route === "block3d" ? ["Vortices", "Representations"] : ["Grips", "Representations"];
    const groupName = german ? (route === "block3d" ? "Wirbel" : "Griffe") : group;
    const kindName = german ? /^\d?Art/u : /^\d?Kind/u;
    const surface = page.locator(`[data-surface-id="window:${route}-world"]`).first();
    const items = async (): Promise<string[]> => (await page.getByRole("menuitem").allTextContents()).filter(item => !/^(File|Edit|View|Actions|Window|Help|Datei|Bearbeiten|Ansicht|Aktionen|Fenster|Hilfe)$/u.test(item));
    const quiet = async (): Promise<void> => {
      await panel(page, "Artifact", false);
      await panel(page, "Inspection", false);
      await page.waitForTimeout(800);
    };
    const marker = async (from: number): Promise<{ x: number; y: number; id: string }> => {
      const box = (await surface.boundingBox())!;
      const hits = JSON.parse((await surface.getAttribute("data-vortex-hits")) ?? "[]") as { fullId: string; sx: number; sy: number }[];
      const hit = hits.at(from)!;
      return { x: box.x + hit.sx, y: box.y + hit.sy, id: hit.fullId };
    };
    const rows = async (): Promise<{ text: string; selected: boolean }[]> => points(page, groupName);
    const start = async (): Promise<void> => {
      await open(route);
      if (german) {
        await page.getByText("DE", { exact: true }).first().click();
        await page.waitForTimeout(3000);
      }
      await quiet();
    };
    await step("right-click on a marker opens its own menu; Kind changes it and undo restores it", async () => {
      await start();
      const original = (await rows()).map(row => row.text);
      await quiet();
      const at = await marker(-1);
      await page.mouse.click(at.x, at.y, { button: "right" });
      await page.waitForTimeout(1500);
      await shot("marker-menu");
      console.log(`     ${at.id} ${JSON.stringify(await items())}`);
      const kind = page.getByRole("menuitem", { name: kindName }).first();
      await kind.click({ timeout: 8000 });
      await page.waitForTimeout(1500);
      console.log(`     kinds ${JSON.stringify(await items())}`);
      const options = (await items()).filter(item => /^\d[a-z](-[a-z])+$/u.test(item)).map(item => item.slice(1));
      const chosen = options.find(option => !original.at(-1)!.includes(option))!;
      console.log(`     row "${original.at(-1)}" choosing ${chosen}`);
      await page.getByRole("menuitem", { name: new RegExp(`^\\d?${chosen}$`, "u") }).last().click();
      await until(async () => (await rows()).at(-1)!.text !== original.at(-1), true, "choosing a kind did not change the marker");
      await quiet();
      await menu(page, german ? "Bearbeiten" : "Edit", german ? /^Rückgängig/u : /^Undo/u);
      await until(async () => (await rows()).map(row => row.text), original, "undo did not restore the kind");
    });
    await step("Delete in the marker menu removes the marker and not the part", async () => {
      await start();
      const before = (await rows()).length;
      const parts = await count(page, part);
      await quiet();
      const at = await marker(-1);
      await page.mouse.click(at.x, at.y, { button: "right" });
      await page.getByRole("menuitem", { name: german ? /^\d?(Löschen|Entfernen)/u : /^\d?Delete/u }).first().click({ timeout: 8000 });
      await page.waitForTimeout(2000);
      assert.equal((await rows()).length, before - 1, "the marker was not deleted");
      assert.equal(await count(page, part), parts, "the part was deleted");
    });
    await step("right-click on one of several selected keeps all of them", async () => {
      await start();
      await panel(page, "Artifact", true);
      const leaves = page.locator('[role="treeitem"][aria-level="2"]').filter({ hasText: route === "block3d" ? /· v\d/u : /g\d/u });
      await leaves.nth((await leaves.count()) - 1).click();
      await leaves.nth((await leaves.count()) - 2).click({ modifiers: ["ControlOrMeta"] });
      await page.waitForTimeout(1000);
      const selected = (await rows()).filter(row => row.selected).map(row => row.text);
      assert.equal(selected.length, 2, "two markers could not be selected");
      await quiet();
      const at = await marker(-1);
      await page.mouse.click(at.x, at.y, { button: "right" });
      await page.waitForTimeout(1500);
      await shot("several-menu");
      console.log(`     ${JSON.stringify(await items())}`);
      await page.keyboard.press("Escape");
      assert.deepEqual((await rows()).filter(row => row.selected).map(row => row.text), selected, "the right-click changed the selection");
    });
    await step("the menu key opens the menu of the selected marker", async () => {
      await start();
      const at = await marker(-1);
      await page.mouse.click(at.x, at.y);
      await page.waitForTimeout(1000);
      await surface.locator("xpath=ancestor-or-self::*[@tabindex='0'][1]").first().focus();
      await page.keyboard.press("Shift+F10");
      await page.waitForTimeout(1500);
      await shot("menu-key");
      console.log(`     ${JSON.stringify(await items())}`);
      assert.ok(await page.getByRole("menuitem", { name: kindName }).count(), "no Kind entry from the keyboard");
    });
    await step("a touch long press opens the marker menu", async () => {
      const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, hasTouch: true });
      const touch = await context.newPage();
      await touch.goto(new URL(`/${route}/`, base).href);
      await ready(touch);
      const world = touch.locator(`[data-surface-id="window:${route}-world"]`).first();
      const box = (await world.boundingBox())!;
      const hit = (JSON.parse((await world.getAttribute("data-vortex-hits")) ?? "[]") as { sx: number; sy: number }[]).at(-1)!;
      const session = await context.newCDPSession(touch);
      await session.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x: box.x + hit.sx, y: box.y + hit.sy }] });
      await touch.waitForTimeout(900);
      await session.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
      await touch.waitForTimeout(1500);
      await touch.screenshot({ path: join(shots, `${mode}-long-press.png`) });
      assert.ok(await touch.getByRole("menuitem", { name: /^\d?Kind/u }).count(), "the long press opened no marker menu");
      await context.close();
    });
  } else if (mode.startsWith("empty-")) {
    const variant = mode.slice("empty-".length);
    const route = variant === "block3d-bare" ? "block3d" : variant;
    await step("a right-click on empty space clears the selection and opens the empty-space menu", async () => {
      await open(route);
      if (variant === "block3d-bare") {
        await page.getByRole("combobox", { name: "Example" }).click();
        await page.getByRole("option", { name: "No example", exact: true }).click();
        await discard(page);
        await page.waitForTimeout(3000);
      }
      const group = route === "block2d" ? "Handles" : route === "block3d" ? "Vortices" : "Grips";
      if (variant !== "block3d-bare") {
        await panel(page, "Artifact", true);
        await page.locator('[role="treeitem"][aria-level="2"]').filter({ hasText: route === "block2d" ? /-?\d+\.\d+$/u : route === "block3d" ? /· v\d/u : /g\d/u }).last().click();
        await page.waitForTimeout(800);
      }
      await panel(page, "Artifact", false);
      await panel(page, "Inspection", false);
      await page.mouse.click(route === "block5d" ? 1380 : 1300, route === "block2d" ? 780 : 200, { button: "right" });
      await page.waitForTimeout(2000);
      await shot("menu");
      const items = await page.getByRole("menuitem").allTextContents();
      console.log(`     ${JSON.stringify(items.slice(6))}`);
      assert.ok(items.some(item => route === "block2d" ? /Add handle/iu.test(item) : route === "block3d" ? /Add vortex/iu.test(item) : /Add grip/iu.test(item)), "not the empty-space menu");
      assert.ok(!items.some(item => /^\d?Duplicate/u.test(item)), "an object menu opened");
      await page.keyboard.press("Escape");
      assert.deepEqual((await points(page, group)).filter(row => row.selected), [], "the selection was not cleared");
    });
  } else if (mode.startsWith("names-")) {
    const route = mode.slice("names-".length);
    const picker = async (): Promise<string> => (await page.getByRole("combobox", { name: "Example" }).textContent())?.trim() ?? "";
    const says = async (name: string, when: string): Promise<void> => {
      await until(async () => (await picker()).includes(name), true, `${when}: the picker does not say ${name}`);
      console.log(`     ${when}: ${await picker()}`);
    };
    const renameDocument = async (to: string): Promise<void> => {
      await menu(page, "File", /Rename Document…/u);
      const input = page.getByRole("textbox").last();
      await input.fill(to);
      await input.press("Enter");
      await page.waitForTimeout(2000);
      await page.keyboard.press("Escape");
    };
    await step("an imported own document is named before and after a reload", async () => {
      await open(route);
      const [download] = await Promise.all([page.waitForEvent("download", { timeout: 30_000 }), menu(page, "File", /^Export Document$/u)]);
      const file = join(shots, "Own drawing.semio-archive");
      await download.saveAs(file);
      const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 15_000 }), menu(page, "File", /^Import Document/u)]);
      await chooser.setFiles(file);
      await discard(page);
      await page.waitForTimeout(3000);
      await ready(page);
      await says("Own drawing", "after the import");
      await page.reload();
      await ready(page);
      await says("Own drawing", "after the reload");
      await shot("imported");
    });
    await step("a rename in the documents list reaches the picker, and back", async () => {
      await renameDocument("Renamed once");
      await says("Renamed once", "after the rename");
      await renameDocument("Own drawing");
      await says("Own drawing", "after renaming back");
    });
    await step("a rename in the library reaches the picker", async () => {
      await menu(page, "File", /Recent Documents…/u);
      await page.waitForTimeout(1500);
      await shot("library");
      await page.getByRole("button", { name: /Rename/u }).first().click({ timeout: 8000 });
      const input = page.getByRole("textbox").last();
      await input.fill("Renamed in library");
      await input.press("Enter");
      await page.waitForTimeout(2000);
      await page.keyboard.press("Escape");
      await says("Renamed in library", "after the library rename");
    });
    await step("a language change keeps the name, and an empty document reads Untitled", async () => {
      await page.getByText("DE", { exact: true }).first().click();
      await page.waitForTimeout(3000);
      await shot("german-named");
      assert.ok(((await page.locator("body").innerText()).includes("Renamed in library")), "the name is gone in German");
      await open(route);
      await menu(page, "Datei", /^\d?Neu(?!\p{L})/u);
      await discard(page);
      await page.waitForTimeout(4000);
      await shot("new-german");
      assert.ok((await page.locator("body").innerText()).includes("Unbenannt"), "a new document does not read Unbenannt");
      await page.getByText("EN", { exact: true }).first().click();
      await page.waitForTimeout(3000);
      await shot("new-english");
      assert.ok((await page.locator("body").innerText()).includes("Untitled"), "a new document does not read Untitled");
    });
  } else if (mode === "gizmo") {
    const surface = page.locator('[data-surface-id="window:block3d-world"]').first();
    const position = async (): Promise<string> => {
      await panel(page, "Inspection", true);
      const values: string[] = [];
      for (const axis of ["X", "Y", "Z"]) values.push(await page.getByRole("textbox", { name: `Position ${axis}` }).or(page.getByRole("spinbutton", { name: `Position ${axis}` })).first().inputValue());
      return values.join(", ");
    };
    await step("dragging a gizmo arrow moves the selected vortex, and undo restores it", async () => {
      await open("block3d");
      await panel(page, "Artifact", false);
      await panel(page, "Inspection", false);
      const box = (await surface.boundingBox())!;
      const hit = (JSON.parse((await surface.getAttribute("data-vortex-hits")) ?? "[]") as { sx: number; sy: number }[]).at(-1)!;
      const at = { x: box.x + hit.sx, y: box.y + hit.sy };
      await page.mouse.click(at.x, at.y);
      await page.waitForTimeout(2000);
      const original = await position();
      await panel(page, "Inspection", false);
      await shot("selected");
      await page.mouse.move(at.x, at.y - 35, { steps: 6 });
      await page.waitForTimeout(600);
      await page.mouse.down();
      await page.mouse.move(at.x, at.y - 100, { steps: 15 });
      await shot("dragging");
      await page.mouse.up();
      await page.waitForTimeout(2500);
      const moved = await position();
      console.log(`     ${original} -> ${moved}`);
      assert.notEqual(moved, original, "the drag did not move the vortex");
      await panel(page, "Inspection", false);
      await menu(page, "Edit", /^Undo/u);
      await until(() => position(), original, "undo did not restore the position");
    });
  } else if (mode.startsWith("clipboard-")) {
    const route = mode.slice("clipboard-".length);
    const group = route === "block2d" ? "Handles" : route === "block3d" ? "Vortices" : "Grips";
    await step("copy, paste, cut and paste a connection point, each undoable", async () => {
      await open(route);
      const rows = async (): Promise<number> => (await points(page, group)).length;
      const initial = await rows();
      const press = async (keys: string, expected: number, what: string): Promise<void> => {
        await panel(page, "Artifact", false);
        await panel(page, "Inspection", false);
        await page.keyboard.press(keys);
        await until(rows, expected, what);
      };
      const select = async (): Promise<void> => {
        await panel(page, "Artifact", true);
        await page.locator('[role="treeitem"][aria-level="2"]').filter({ hasText: route === "block2d" ? /-?\d+\.\d+$/u : route === "block3d" ? /· v\d+|vortex-\d+/u : /g\d+.*°$|grip-\d+/u }).last().click();
        await page.waitForTimeout(800);
      };
      await select();
      await press("ControlOrMeta+c", initial, "copy changed the document");
      await press("ControlOrMeta+v", initial + 1, "paste added nothing");
      await select();
      await press("ControlOrMeta+x", initial, "cut removed nothing");
      await press("ControlOrMeta+v", initial + 1, "paste after cut added nothing");
      await menu(page, "Edit", /^Undo/u);
      await until(rows, initial, "undo did not revert the paste");
    });
  } else if (mode.startsWith("ctrlclick-")) {
    const route = mode.slice("ctrlclick-".length);
    await step("Ctrl-click on macOS opens the menu and keeps the selection", async () => {
      await open(route);
      assert.equal(await page.evaluate(() => navigator.platform), "MacIntel", "not the macOS platform");
      const group = route === "block2d" ? "Handles" : route === "block3d" ? "Vortices" : "Grips";
      await panel(page, "Artifact", true);
      await page.locator('[role="treeitem"][aria-level="2"]').filter({ hasText: route === "block2d" ? /-?\d+\.\d+$/u : route === "block3d" ? /· v\d+/u : /g\d+.*°$/u }).first().click();
      await page.waitForTimeout(800);
      const selected = (await points(page, group)).filter(row => row.selected).map(row => row.text);
      await panel(page, "Artifact", false);
      await panel(page, "Inspection", false);
      let at = { x: 720, y: 157 };
      if (route !== "block2d") {
        const surface = page.locator(`[data-surface-id="window:${route}-world"]`).first();
        const box = (await surface.boundingBox())!;
        const hit = (JSON.parse((await surface.getAttribute("data-vortex-hits")) ?? "[]") as { sx: number; sy: number }[]).at(-1)!;
        at = { x: box.x + hit.sx, y: box.y + hit.sy };
      }
      await page.keyboard.down("Control");
      await page.mouse.click(at.x, at.y);
      await page.keyboard.up("Control");
      await page.waitForTimeout(1500);
      await shot("menu");
      assert.ok((await page.getByRole("menu").count()) > 0, "no context menu opened");
      await page.keyboard.press("Escape");
      assert.equal((await points(page, group)).filter(row => row.selected).length >= selected.length, true, "the selection was lost");
    });
  } else if (mode === "look") {
    await step("menus of the editor", async () => {
      await open("block2d");
      for (const top of ["File", "Edit", "View", "Window"]) {
        await page.getByRole("menuitem", { name: top, exact: true }).click();
        await page.waitForTimeout(500);
        console.log(`     ${top} ${JSON.stringify(await page.getByRole("menuitem").allTextContents())}`);
        await closeMenus(page);
      }
      await page.getByText("History", { exact: true }).first().click({ timeout: 8000 });
      await page.waitForTimeout(1500);
      await shot("history");
      console.log(`     buttons ${JSON.stringify((await page.getByRole("button").allTextContents()).filter(Boolean))}`);
      console.log(`     text ${JSON.stringify((await page.locator("body").innerText()).slice(0, 700))}`);
    });
  } else if (mode === "camera") {
    const pose = async (): Promise<number[]> => {
      await page.waitForTimeout(2500);
      const json = await page.locator('[data-surface-id="window:block3d-world"]').first().getAttribute("data-viewport-camera-json");
      assert.ok(json, "the viewport publishes no camera");
      return (json.match(/-?\d+(\.\d+)?(e-?\d+)?/gu) ?? []).map(value => Math.round(Number(value) * 1000) / 1000);
    };
    let chosen: number[] = [];
    await step("move the camera", async () => {
      await open("block3d");
      const initial = await pose();
      await page.mouse.move(720, 450);
      await page.mouse.wheel(0, -500);
      chosen = await pose();
      assert.notDeepEqual(chosen, initial, "the wheel did not move the camera");
      await shot("moved");
    });
    await step("adding a connection point keeps the camera", async () => {
      await menu(page, "Actions", /Add Vortex$/u);
      assert.deepEqual(await pose(), chosen, "the camera moved after adding a vortex");
    });
    await step("a rename keeps the camera", async () => {
      await rename(page, "Label", "Camera stays", "Enter");
      await panel(page, "Inspection", false);
      assert.deepEqual(await pose(), chosen, "the camera moved after a rename");
    });
    await step("undo keeps the camera", async () => {
      await menu(page, "Edit", /^Undo/u);
      assert.deepEqual(await pose(), chosen, "the camera moved after undo");
    });
    await step("a reload keeps the camera", async () => {
      await page.reload();
      await ready(page);
      await shot("reloaded");
      assert.deepEqual(await pose(), chosen, "the camera is not where the person left it");
    });
  } else if (mode.startsWith("memory-")) {
    const edited = mode.startsWith("memory-edited-");
    const route = mode.slice(edited ? "memory-edited-".length : "memory-".length);
    const clip = { x: 20, y: 90, width: route === "block5d" ? 680 : 1400, height: 750 };
    const worldPose = async (): Promise<string | null> => (route === "block5d" ? page.locator('[data-surface-id="window:block5d-world"]').first().getAttribute("data-viewport-camera-json") : null);
    const view = async (): Promise<string> => {
      await page.mouse.move(2, 450);
      await page.waitForTimeout(2500);
      return (await page.screenshot({ clip })).toString("base64");
    };
    let initial = "", chosen = "";
    let world: string | null = null;
    await step("zoom the plan and the world", async () => {
      await open(route);
      if (edited) {
        await menu(page, "Actions", route === "block2d" ? /Add Handle$/u : /Add Grip$/u);
        await page.waitForTimeout(3000);
        await panel(page, "Artifact", false);
        await panel(page, "Inspection", false);
      }
      initial = await view();
      await page.mouse.move(route === "block5d" ? 360 : 720, 450);
      await page.mouse.wheel(0, -500);
      if (route === "block5d") {
        await page.waitForTimeout(500);
        await page.mouse.move(1080, 450);
        await page.mouse.wheel(0, -500);
      }
      chosen = await view();
      world = await worldPose();
      await shot("zoomed");
      assert.ok(await changed(page, initial, chosen) > 0.02, "the wheel did not zoom the plan");
    });
    await step("a reload keeps the view", async () => {
      await page.reload();
      await ready(page);
      const again = await view();
      await shot("reloaded");
      assert.ok(await changed(page, chosen, again) < 0.02, "the plan is not where the person left it");
      assert.equal(await worldPose(), world, "the world camera is not where the person left it");
    });
    await step("another example does not inherit the view", async () => {
      const other = route === "block2d" ? "Hexagonal Cut Concrete Forest Right" : "Nakagin Capsule";
      const switched = async (on: Page): Promise<string> => {
        await on.getByRole("combobox", { name: "Example" }).click();
        await on.getByRole("option", { name: other, exact: true }).click();
        await discard(on);
        await on.mouse.move(2, 450);
        await on.waitForTimeout(5000);
        return (await on.screenshot({ clip })).toString("base64");
      };
      const carried = await switched(page);
      await shot("switched");
      const fresh = await (await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } })).newPage();
      await fresh.goto(new URL(`/${route}/`, base).href);
      await ready(fresh);
      const clean = await switched(fresh);
      await fresh.screenshot({ path: join(shots, `${mode}-fresh.png`) });
      await fresh.context().close();
      assert.ok(await changed(page, carried, clean) < 0.02, "the other example is not shown as a fresh browser shows it");
    });
  } else {
    const route = mode.slice("german-".length);
    await step("open and switch to German", async () => {
      await open(route);
      await page.getByRole("button", { name: /^DE$/u }).or(page.getByText("DE", { exact: true })).first().click();
      await page.waitForTimeout(2000);
      console.log(`     buttons ${JSON.stringify((await page.getByRole("button").allTextContents()).filter(Boolean).slice(0, 40))}`);
      console.log(`     menus ${JSON.stringify(await page.getByRole("menuitem").allTextContents())}`);
    });
    await step("German panels", async () => {
      for (const name of [/^(Dokument|Artifact)$/u, /^(Inspektion|Inspector|Inspection)$/u]) await page.getByRole("button", { name }).first().click();
      await page.waitForTimeout(1500);
      await shot("panels");
      console.log(`     tree ${JSON.stringify((await page.getByRole("treeitem").allTextContents()).slice(0, 40))}`);
    });
    await step("rename and undo in German", async () => {
      const name = page.getByRole("textbox", { name: "Name", exact: true }).last();
      const original = await name.inputValue();
      await name.click();
      await page.keyboard.press("ControlOrMeta+a");
      await page.keyboard.type("Umbenannt");
      await page.keyboard.press("Tab");
      await page.waitForTimeout(2500);
      assert.equal(await name.inputValue(), "Umbenannt", "the rename did not stick");
      await menu(page, "Bearbeiten", /^Rückgängig/u);
      await until(() => name.inputValue(), original, "undo did not restore the name");
      await shot("undone");
    });
    await step("German menus", async () => {
      for (const top of await page.getByRole("menuitem").allTextContents()) {
        if (!top.trim()) continue;
        await page.getByRole("menuitem", { name: top.trim(), exact: true }).first().click();
        await page.waitForTimeout(500);
        console.log(`     ${top.trim()} ${JSON.stringify(await page.getByRole("menu").first().allTextContents())}`);
        await shot(`menu-${top.trim()}`);
        await closeMenus(page);
      }
    });
  }
} finally {
  await browser.close();
}
process.exitCode = failed ? 1 : 0;
