/** 🧪️ Everything that shows a stored document with a child member, for 3D and 5D: open from the list, "Back" after an
 * example switch, duplicate and open, import of the own and of another profile's export, and a second tab. Each case must
 * show the expected content, raise no "could not be matched" notice or console error and leave no "Recovered" entry.
 *
 * Run: `node 🧪️member-neighbours.ts <base URL> <screenshot folder> block3d|block5d list|back|duplicate|import|foreign|tabs …`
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

const [out, route, ...cases] = process.argv.slice(3) as string[];
const group = route === "block5d" ? "Grips" : "Vortices";
const add = route === "block5d" ? /Add Grip$/u : /Add Vortex$/u;
const browser = await chromium.launch({ channel: "chrome" });
const profile = { locale: "en-US", viewport: { width: 1440, height: 900 }, acceptDownloads: true } as const;
try {
  for (const name of cases) {
    const problems: string[] = [];
    const context = await browser.newContext(profile);
    const watch = (page: Page) => {
      page.on("console", message => { if (message.type() === "error" || /members-differ|refused|start\.(reloaded|stuck)/u.test(message.text())) problems.push(message.text().replace(/\s+/gu, " ").slice(0, 220)); });
    };
    const tab = async (within = context): Promise<Page> => {
      const page = await within.newPage();
      watch(page);
      await page.goto(new URL(`/${route}/`, base).href);
      await ready(page);
      await page.waitForTimeout(2000);
      return page;
    };
    const shown = async (page: Page) => {
      const title = (await values(page)).name;
      const count_ = (await points(page, group)).filter(row => !row.text.startsWith("(")).length;
      await panel(page, "Artifact", false);
      await panel(page, "Inspection", false);
      const notices = (await page.locator('[role="alert"],[role="status"],[role="dialog"]').allTextContents()).filter(text => /could not|Recovered|cannot|failed/iu.test(text));
      if (notices.length) problems.push(`notice: ${notices[0]!.slice(0, 160)}`);
      return { name: title, points: count_ };
    };
    const expect = async (page: Page, expected: { name: string; points: number }, what: string) => {
      await page.waitForTimeout(3000);
      await ready(page);
      const actual = await shown(page);
      if (!isDeepStrictEqual(actual, expected)) problems.push(`${what}: shows ${JSON.stringify(actual)}, expected ${JSON.stringify(expected)}`);
    };
    const entries = (page: Page) => page.evaluate(async () => {
      const all = <T,>(request: IDBRequest<T>) => new Promise<T>(done => { request.onsuccess = () => done(request.result); });
      const db = await all(indexedDB.open("semio-local-documents"));
      const found = await all(db.transaction("catalogue").objectStore("catalogue").getAll());
      db.close();
      return { last: localStorage.getItem("semio-local-documents:last") ?? "", all: (found as { id: string; name: string; deleted: boolean }[]).filter(entry => !entry.deleted) };
    });
    const edit = async (page: Page, title: string) => {
      await menu(page, "Actions", add);
      await page.waitForTimeout(2000);
      await rename(page, "Name", title, "Tab");
      await page.waitForTimeout(3000);
      return shown(page);
    };
    const exportFile = async (page: Page, file: string) => {
      const [download] = await Promise.all([page.waitForEvent("download", { timeout: 30_000 }), menu(page, "File", /^Export Document$/u)]);
      await download.saveAs(file);
    };
    const importFile = async (page: Page, file: string) => {
      const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 15_000 }), menu(page, "File", /^Import Document/u)]);
      await chooser.setFiles(file);
      await discard(page);
    };
    const library = async (page: Page) => {
      await menu(page, "File", /Recent Documents…/u);
      await page.locator("[data-semio-document-library]").waitFor({ timeout: 30_000 });
    };
    const openRow = async (page: Page, id: string) => {
      await library(page);
      await page.locator(`[data-semio-document-id="${id}"]`).first().getByRole("button", { name: /^Open “/u }).click();
      await discard(page);
    };
    const switchExample = async (page: Page) => {
      await page.getByRole("combobox", { name: "Example" }).click();
      await page.getByRole("option", { name: "Nakagin Capsule", exact: true }).click();
      await page.waitForTimeout(1000);
      await discard(page);
      await page.waitForTimeout(5000);
      await ready(page);
    };
    try {
      let page = await tab();
      const kept = await edit(page, "Alpha");
      const a = (await entries(page)).last;
      if (name === "list") {
        await switchExample(page);
        const other = await shown(page);
        if (other.name !== "Capsule J") problems.push(`example switch shows ${JSON.stringify(other)}`);
        await openRow(page, a);
        await expect(page, kept, "open from the list");
        await page.reload();
        await expect(page, kept, "after a reload");
      } else if (name === "back") {
        await switchExample(page);
        await page.getByRole("button", { name: /^Back/u }).first().click({ timeout: 8000 });
        await discard(page);
        await expect(page, kept, "Back");
        await page.reload();
        await expect(page, kept, "after a reload");
      } else if (name === "duplicate") {
        await library(page);
        const before = (await entries(page)).all.map(entry => entry.id);
        await page.locator(`[data-semio-document-id="${a}"]`).first().getByRole("button", { name: /^Duplicate/u }).click();
        await page.waitForTimeout(3000);
        const copy = (await entries(page)).all.find(entry => !before.includes(entry.id));
        assert.ok(copy, "no copy was listed");
        await page.locator(`[data-semio-document-id="${copy.id}"]`).first().getByRole("button", { name: /^Open “/u }).click();
        await discard(page);
        await expect(page, kept, "the opened copy");
        const changed_ = await edit(page, "Copy edited");
        await page.reload();
        await expect(page, changed_, "the edited copy after a reload");
        await openRow(page, a);
        await expect(page, kept, "the original");
      } else if (name === "import" || name === "foreign") {
        let sent = kept;
        const file = `${out}/members-${route}-${name}.semio-archive`;
        if (name === "foreign") {
          const elsewhere = await browser.newContext(profile);
          const other = await tab(elsewhere);
          await menu(other, "Actions", add);
          await other.waitForTimeout(1500);
          sent = await edit(other, "Foreign");
          await exportFile(other, file);
          await elsewhere.close();
        } else await exportFile(page, file);
        if (name === "import") await edit(page, "Alpha more");
        await importFile(page, file);
        await expect(page, sent, "the imported document");
        const changed_ = await edit(page, "Imported edited");
        await page.reload();
        await expect(page, changed_, "the imported document after a reload");
        await openRow(page, a);
        const original = await shown(page);
        if (original.name !== (name === "import" ? "Alpha more" : "Alpha")) problems.push(`the original opens as ${JSON.stringify(original)}`);
      } else {
        const second = await tab();
        await second.screenshot({ path: `${out}/members-${route}-second-tab.png` });
        await second.getByRole("button", { name: /Edit here/u }).click({ timeout: 8000 });
        await expect(second, kept, "the second tab after taking over");
        const changed_ = await edit(second, "Taken over");
        await page.reload();
        await expect(page, changed_, "the first tab after a reload");
      }
      const listed = await entries(page.isClosed() ? context.pages()[0]! : page);
      if (listed.all.some(entry => /Recovered/u.test(entry.name))) problems.push(`a Recovered entry is listed (${listed.all.length} entries)`);
      console.log(`${problems.length ? "FAIL" : "PASS"} ${route} ${name}: ${listed.all.length} entries${problems.length ? `\n     ${[...new Set(problems)].slice(0, 5).join("\n     ")}` : ""}`);
    } catch (error) {
      console.log(`FAIL ${route} ${name}: ${(error as Error).message.split("\n").slice(0, 3).join(" ").slice(0, 300)}\n     ${[...new Set(problems)].slice(0, 4).join("\n     ")}`);
      await context.pages().at(-1)?.screenshot({ path: `${out}/members-${route}-${name}-failed.png` }).catch(() => {});
    } finally {
      await context.close().catch(() => {});
    }
  }
} finally {
  await browser.close();
}
