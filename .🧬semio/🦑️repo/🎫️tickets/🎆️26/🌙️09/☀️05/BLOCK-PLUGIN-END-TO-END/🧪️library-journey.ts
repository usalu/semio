/** 🧪️ The browser document library of the block editors (site F on): no import may lose work, the list opens, renames,
 * duplicates, saves, deletes and restores, two tabs share one document, a reload in the middle of saving, blocked storage,
 * and first start in an empty profile and in one that still holds site E's folder store (seeded here, not copied from E).
 *
 * Run: `node 🧪️library-journey.ts <base URL> <screenshot folder> block2d|block3d|block5d <case>`, case one of
 * `own`, `foreign`, `untouched`, `empty`, `switch`, `library`, `tabs`, `reload`, `blocked`, `first`, `old-profile`.
 * `own` re-imports the document's own export (equal internal id); `foreign` imports another profile's (other id).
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

const [out, route, scenario] = process.argv.slice(3) as [string, "block2d" | "block3d" | "block5d", string];
const group = { block2d: "Handles", block3d: "Vortices", block5d: "Grips" }[route];
const add = { block2d: /Add Handle$/u, block3d: /Add Vortex$/u, block5d: /Add Grip$/u }[route];
const example = "Hexagonal Cut Concrete Forest Left";
const browser = await chromium.launch({ channel: process.env.SEMIO_JOURNEY_CHANNEL ?? "chrome" });
const profile = { locale: "en-US", viewport: { width: 1440, height: 900 }, acceptDownloads: true } as const;
const faults: string[] = [];
let failed = 0;
const watch = (page: Page): void => {
  page.on("pageerror", error => faults.push(`page error: ${error.message.slice(0, 200)}`));
  page.on("console", message => {
    if (message.type() === "error" || /\brefused\b|undeclared-action|dropped action|import-failed|start\.(reloaded|stuck)/u.test(message.text())) faults.push(`${message.type()}: ${message.text().slice(0, 240)}`);
  });
};
const tab = async (context = null as Awaited<ReturnType<typeof browser.newContext>> | null, prepare?: (page: Page) => Promise<void>): Promise<Page> => {
  const page = await (context ?? await browser.newContext(profile)).newPage();
  watch(page);
  await prepare?.(page);
  await page.goto(new URL(`/${route}/`, base).href);
  await ready(page);
  return page;
};
const step = async (page: Page, name: string, run: () => Promise<void>): Promise<void> => {
  const errors: string[] = [];
  try { await run(); } catch (error) {
    errors.push((error as Error).message.split("\n").slice(0, 8).join(" ").slice(0, 600));
    await page.screenshot({ path: `${out}/library-${route}-${scenario}-${name.replace(/[^a-z0-9]+/giu, "-")}.png` }).catch(() => {});
  }
  await closeMenus(page).catch(() => {});
  if (faults.length) errors.push(`${faults.length} console fault(s), first: ${faults[0]}`);
  faults.length = 0;
  failed += errors.length ? 1 : 0;
  console.log(`${errors.length ? "FAIL" : "PASS"} ${route} ${scenario} ${name}${errors.length ? `\n     ${errors.join("\n     ")}` : ""}`);
};
type Entry = { id: string; name: string; changedAt: number; deleted: boolean; bytes: number };
const catalogue = (page: Page): Promise<{ entries: Entry[]; last: string | null }> => page.evaluate(async () => {
  const all = <T,>(request: IDBRequest<T>) => new Promise<T>(done => { request.onsuccess = () => done(request.result); });
  const db = await all(indexedDB.open("semio-local-documents"));
  const transaction = db.transaction(["catalogue", "heads"]);
  const [entries, keys, heads] = await Promise.all([all(transaction.objectStore("catalogue").getAll()), all(transaction.objectStore("heads").getAllKeys()), all(transaction.objectStore("heads").getAll())]);
  db.close();
  return { last: localStorage.getItem("semio-local-documents:last"), entries: (entries as Entry[]).map(entry => ({ ...entry, bytes: (heads as { bytes: number }[])[keys.findIndex(key => (key as string[])[0] === entry.id)]?.bytes ?? 0 })) };
});
const shown = async (page: Page): Promise<{ name: string; points: number }> => {
  const name = (await values(page)).name;
  const count_ = (await points(page, group)).filter(row => !row.text.startsWith("(")).length;
  await panel(page, "Artifact", false);
  await panel(page, "Inspection", false);
  return { name, points: count_ };
};
const edit = async (page: Page, name: string): Promise<{ name: string; points: number }> => {
  await menu(page, "Actions", add);
  await page.waitForTimeout(2000);
  await rename(page, "Name", name, "Tab");
  await page.waitForTimeout(3000);
  return shown(page);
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
  await page.waitForTimeout(5000);
  await ready(page);
};
const library = async (page: Page): Promise<void> => {
  await menu(page, "File", /Recent Documents…/u);
  await page.locator("[data-semio-document-library]").waitFor({ timeout: 10_000 });
};
const row = (page: Page, id: string) => page.locator(`[data-semio-document-id="${id}"]`).first();
const openEntry = async (page: Page, id: string): Promise<{ name: string; points: number }> => {
  await library(page);
  const current = await row(page, id).getByText("Open now").count();
  if (current) await page.getByRole("button", { name: "Back to the document" }).click();
  else await row(page, id).getByRole("button", { name: /^Open “/u }).click();
  await discard(page);
  await page.waitForTimeout(4000);
  await ready(page);
  return shown(page);
};
try {
  if (["own", "foreign", "untouched", "empty", "switch"].includes(scenario)) {
    let foreign = "";
    let sent = { name: "Foreign-F", points: 0 };
    if (scenario !== "own" && scenario !== "switch") {
      const other = await tab();
      sent = await edit(other, "Foreign-F");
      foreign = await exportAs(other, "F");
      await other.context().close();
    }
    const page = await tab();
    let kept = await shown(page);
    let file = foreign;
    await step(page, "prepare document A and the file", async () => {
      if (scenario === "own" || scenario === "switch" || scenario === "foreign") {
        sent = scenario === "foreign" ? sent : await edit(page, "Alpha-1");
        if (scenario === "foreign") await edit(page, "Alpha-1");
        if (scenario !== "foreign") file = await exportAs(page, "X");
        kept = await edit(page, "Alpha-2");
      }
      if (scenario === "empty") {
        await menu(page, "File", /^\d?New(?!\p{L})/u);
        await discard(page);
        await page.waitForTimeout(4000);
        kept = await shown(page);
      }
    });
    const before = await catalogue(page);
    const a = before.last!;
    let x = "";
    await step(page, "import shows the file as its own entry and the pointer names it", async () => {
      await importFile(page, file);
      assert.deepEqual(await shown(page), sent, "the imported document is not on screen");
      const after = await catalogue(page);
      const added = after.entries.filter(entry => !before.entries.some(old => old.id === entry.id));
      console.log(`     before ${JSON.stringify(before)}\n     after ${JSON.stringify(after)}`);
      assert.equal(added.length, 1, "the import did not add one entry");
      x = added[0]!.id;
      assert.equal(after.last, x, "the last-document pointer does not name the imported document");
      assert.ok(after.entries.find(entry => entry.id === a && !entry.deleted), "document A is not listed any more");
    });
    if (scenario === "switch") await step(page, "switching the example keeps A and X complete", async () => {
      await page.getByRole("combobox", { name: "Example" }).click();
      await page.getByRole("option", { name: route === "block2d" ? "Hexagonal Cut Concrete Forest Right" : "Nakagin Capsule", exact: true }).click();
      await discard(page);
      await page.waitForTimeout(4000);
      assert.deepEqual(await openEntry(page, x), sent, "X is not complete after the switch");
      assert.deepEqual(await openEntry(page, a), kept, "A is not complete after the switch");
    });
    else {
      let third = { name: "", points: 0 };
      await step(page, "an edit of the imported document survives a reload", async () => {
        third = await edit(page, "Xray-3");
        await page.reload();
        await ready(page);
        assert.deepEqual(await shown(page), third, "the reload does not show the imported document with its edit");
      });
      await step(page, "document A is complete and X opens again", async () => {
        if (scenario !== "untouched") assert.deepEqual(await openEntry(page, a), kept, "A lost work");
        assert.deepEqual(await openEntry(page, x), third, "X lost work");
      });
    }
    await page.context().close();
  } else if (scenario === "library") {
    const page = await tab();
    const kept = await edit(page, "Kept one");
    const a = (await catalogue(page)).last!;
    await step(page, "the list names documents with times", async () => {
      await library(page);
      const text = (await page.locator("[data-semio-document-library]").textContent()) ?? "";
      console.log(`     ${text.slice(0, 300)}`);
      assert.match(text, /Changed /u);
      await page.screenshot({ path: `${out}/library-${route}-list.png` });
    });
    await step(page, "rename reaches title, picker and reload", async () => {
      await library(page);
      await row(page, a).getByRole("button", { name: "Rename", exact: false }).first().click();
      const input = page.getByRole("textbox", { name: "Name" }).last();
      await input.fill("Renamed in list");
      await page.getByRole("button", { name: "Apply name" }).click();
      await page.getByRole("button", { name: "Back to the document" }).click();
      for (const round of ["before", "after"]) {
        if (round === "after") { await page.reload(); await ready(page); }
        await until(() => page.title().then(title => title.includes("Renamed in list")), true, `the title does not follow ${round} the reload`);
        await until(async () => ((await page.getByRole("combobox", { name: "Example" }).textContent()) ?? "").includes("Renamed in list"), true, `the picker does not follow ${round} the reload`);
      }
    });
    await step(page, "duplicate, open and save as file", async () => {
      await library(page);
      const before = (await catalogue(page)).entries.length;
      await row(page, a).getByRole("button", { name: /^Duplicate/u }).click();
      await page.waitForTimeout(2000);
      const entries = (await catalogue(page)).entries;
      assert.equal(entries.length, before + 1, "no duplicate was listed");
      const copy = entries.find(entry => entry.name.includes("(copy)"))!;
      const [download] = await Promise.all([page.waitForEvent("download", { timeout: 30_000 }), row(page, a).getByRole("button", { name: /^Save/u }).click()]);
      assert.ok((await stat((await download.path())!)).size > 500, "the saved file is empty");
      await page.getByRole("button", { name: "Back to the document" }).click();
      assert.deepEqual(await openEntry(page, copy.id), kept, "the copy differs");
      assert.deepEqual(await openEntry(page, a), kept, "the original differs");
    });
    await step(page, "delete, undo, delete forever asks first", async () => {
      await library(page);
      const copy = (await catalogue(page)).entries.find(entry => entry.name.includes("(copy)") && !entry.deleted)!;
      await row(page, copy.id).getByRole("button", { name: /^Delete/u }).click();
      await page.getByRole("button", { name: "Undo" }).last().click();
      await page.waitForTimeout(1000);
      assert.ok((await catalogue(page)).entries.find(entry => entry.id === copy.id && !entry.deleted), "undo did not restore the document");
      await row(page, copy.id).getByRole("button", { name: /^Delete/u }).click();
      await page.getByRole("button", { name: /Deleted documents/u }).or(page.getByText(/Deleted documents \(/u)).first().click();
      await page.getByRole("button", { name: /forever/u }).first().click();
      assert.ok(await page.getByText(/This cannot be undone/u).count(), "no confirmation before deleting forever");
      await page.getByRole("button", { name: /^Delete.*forever|^Delete forever/u }).last().click();
      await page.waitForTimeout(1500);
      assert.ok(!(await catalogue(page)).entries.some(entry => entry.id === copy.id && !entry.deleted), "the document is still listed");
    });
    await page.context().close();
  } else if (scenario === "tabs") {
    const first = await tab();
    const kept = await edit(first, "Shared");
    const second = await tab(first.context());
    await step(second, "the second tab only shows the document, takes over, and no edit is lost", async () => {
      await until(() => second.getByText(/open for editing in another tab/u).count().then(found => found > 0), true, "the second tab does not say it is read-only");
      await second.screenshot({ path: `${out}/library-${route}-second-tab.png` });
      await second.getByRole("button", { name: /Edit here/u }).click();
      await second.waitForTimeout(4000);
      await ready(second);
      assert.deepEqual(await shown(second), kept, "the second tab does not have the first tab's edit");
      const more = await edit(second, "Taken over");
      await first.reload();
      await ready(first);
      await until(() => shown(second), more, "the takeover lost the second tab's edit");
    });
    await first.context().close();
  } else if (scenario === "reload") {
    const page = await tab();
    await step(page, "a reload shortly after an edit loses nothing", async () => {
      await edit(page, "Settled");
      for (const delay of [300, 1000, 3000]) {
        const before = await shown(page);
        await menu(page, "Actions", add);
        await until(async () => (await shown(page)).points, before.points + 1, "no point was added");
        await panel(page, "Inspection", true);
        await field(page, "Name").click();
        await page.keyboard.press("ControlOrMeta+a");
        await page.keyboard.type(`Edit ${delay}`);
        await page.keyboard.press("Tab");
        await page.waitForTimeout(delay);
        await page.reload();
        await ready(page);
        const after = await shown(page);
        console.log(`     reload ${delay} ms after the last edit: name ${after.name === `Edit ${delay}` ? "kept" : `LOST (${after.name})`}, points ${after.points} of ${before.points + 1}`);
        assert.deepEqual(after, { name: `Edit ${delay}`, points: before.points + 1 }, `${delay} ms: an edit is missing after the reload`);
      }
    });
    await page.context().close();
  } else if (scenario === "blocked") {
    const page = await tab(null, async page_ => page_.addInitScript(() => {
      IDBFactory.prototype.open = () => { throw new DOMException("blocked", "SecurityError"); };
    }));
    faults.length = 0;
    await step(page, "blocked storage says so, editing and export still work", async () => {
      await until(() => page.getByText(/does not allow storage|Not saved/u).count().then(found => found > 0), true, "nothing says the work is not saved");
      await page.screenshot({ path: `${out}/library-${route}-blocked.png` });
      const before = await shown(page);
      assert.equal((await edit(page, "In memory")).points, before.points + 1, "editing does not work");
      assert.ok((await stat(await exportAs(page, "blocked"))).size > 500, "export does not work");
    });
    await page.context().close();
  } else {
    const old = scenario === "old-profile";
    const context = await browser.newContext(profile);
    if (old) {
      const seed = await context.newPage();
      await seed.goto(new URL(`/${route}/missing-page-for-seeding`, base).href);
      await seed.evaluate(async route_ => {
        const request = indexedDB.open("semio-static-store", 1);
        request.onupgradeneeded = () => ["blobs", "documents", "owners"].forEach(name => request.result.createObjectStore(name));
        const db = await new Promise<IDBDatabase>(done => { request.onsuccess = () => done(request.result); });
        const transaction = db.transaction("documents", "readwrite");
        transaction.objectStore("documents").put({ revision: 3, body: new Blob(["old site E record"]) }, `folder:///semio/os/autosave/block-s.block.${route_}_1_editor\n01900000-0000-7000-8000-00000000000e`);
        await new Promise(done => { transaction.oncomplete = done; });
        db.close();
        localStorage.setItem(`semio.lastDocument.block/s.block.${route_}@1/*#editor`, JSON.stringify({ documentId: "01900000-0000-7000-8000-00000000000e", path: `/semio/os/autosave/block-s.block.${route_}_1_editor`, windowId: `${route_}-board` }));
      }, route);
      await seed.close();
    }
    const page = await tab(context);
    await step(page, "first start shows the shipped example as a kept document", async () => {
      const state = await shown(page);
      assert.equal(state.name, example, "the shipped example is not on the canvas");
      assert.ok(state.points > 0);
      assert.ok(((await page.getByRole("combobox", { name: "Example" }).textContent()) ?? "").length > 0);
      await page.screenshot({ path: `${out}/library-${route}-${scenario}.png` });
      const listed = await catalogue(page);
      console.log(`     ${JSON.stringify(listed)}; picker ${await page.getByRole("combobox", { name: "Example" }).textContent()}; title ${await page.title()}`);
      assert.equal(listed.entries.filter(entry => !entry.deleted).length, 1, "not exactly one document");
      if (old) assert.equal(await page.evaluate(async () => (await indexedDB.databases()).some(db => db.name === "semio-static-store")), true, "the old store was removed");
    });
    await context.close();
  }
} finally {
  await browser.close();
}
process.exitCode = failed ? 1 : 0;
