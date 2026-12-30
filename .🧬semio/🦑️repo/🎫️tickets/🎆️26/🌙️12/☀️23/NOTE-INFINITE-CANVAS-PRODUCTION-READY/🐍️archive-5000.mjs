/** 🐘️ Opens the generated 5,000-block archive through the real file picker and checks editing and reload. */
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { document5000 } from "./🐍️journeys-large.mjs";
import { fileURLToPath } from "node:url";
import { canvasSelector, clearNote, focusCanvas, insert, mod, newDocument, openFile, palette, persisted, ready, source, spot, stored, until } from "./🐍️journey-lib.mjs";

export const scaleArchiveFile = fileURLToPath(new URL("./🗑️generated/note-5000.semio-archive", import.meta.url));
export const scaleArchiveRecipe = source("✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/📸️snapshot/🧪️tests/🧫️scale-5000.json");


/** 🧬️ The canonical text document of the shared five-thousand-block recipe. */
export function scaleNoteSnapshot() {
  const snapshot = JSON.parse(document5000(scaleArchiveRecipe.count));
  snapshot.blocks = snapshot.blocks.map((block) => {
    if (block.kind !== "text") return block;
    const { paragraphs, ...fields } = block;
    return {
      ...fields,
      content: {
        handle: {
          childId: block.id + "-child",
          target: { artifactId: block.id + "-text", dialect: { artifactKind: "s.stdio.semio", standard: "v1", subset: "text" } },
        },
        paragraphs,
      },
    };
  });
  return snapshot;
}

/** 📂️ Builds the same archive with the live editor when a native fixture has not been produced. */
async function produceScaleArchive(page, check, hasOriginalIds) {
  const snapshot = scaleNoteSnapshot();
  const baseline = await stored(page);
  await openFile(page, { name: "scale-5000.note.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(snapshot)) });
  const loaded = await until(page, rows => rows.length === scaleArchiveRecipe.count, 180000);
  const matching = hasOriginalIds(loaded);
  check("the fixture loads every source block before archive export", matching, { blocks: loaded.length });
  if (!matching) return false;
  const checkpoint = await persisted(page, baseline.digest, 120000);
  if (!checkpoint.digest || checkpoint.digest === baseline.digest) {
    check("the archive source reaches device storage", false);
    return false;
  }
  const downloading = page.waitForEvent("download", { timeout: 180000 });
  await palette(page, "Export Document", /^Export Document/);
  const download = await downloading;
  const bytes = readFileSync(await download.path());
  const valid = download.suggestedFilename().endsWith(".semio-archive") && bytes.length > 1000;
  check("the editor exports the scale archive", valid, { filename: download.suggestedFilename(), bytes: bytes.length });
  if (!valid) return false;
  writeFileSync(scaleArchiveFile, bytes, { flag: "wx" });
  return true;
}

export async function archive5000(page, { check }) {
  const { count, expectedKindCounts } = scaleArchiveRecipe;
  const [sticky, math, text] = expectedKindCounts;
  const expectedIds = new Set(Array.from({ length: count }, (_, index) => "big-" + index));
  const hasOriginalIds = items => {
    const ids = new Set(items.map(item => item.id));
    return items.length === count && ids.size === count && [...ids].every(id => expectedIds.has(id));
  };
  await clearNote(page);
  if (!existsSync(scaleArchiveFile)) {
    if (!await produceScaleArchive(page, check, hasOriginalIds)) return;
    await newDocument(page);
    const blank = await until(page, rows => rows.length === 0, 30000);
    check("an empty note is ready before the archive opens", blank.length === 0, { blocks: blank.length });
    if (blank.length !== 0) return;
  }
  const before = await stored(page);
  const started = Date.now();
  await openFile(page, scaleArchiveFile);
  const all = await until(page, items => items.length === count, 180_000);
  const counts = { sticky: all.filter(item => item.kind === "widget" && item.widget === "note.sticky").length, math: all.filter(item => item.kind === "math").length, text: all.filter(item => item.kind === "text").length };
  check("5,000 mixed blocks open", hasOriginalIds(all) && counts.sticky === sticky && counts.math === math && counts.text === text, { blocks: all.length, counts, ms: Date.now() - started });
  if (!hasOriginalIds(all)) return;
  const opened = await persisted(page, before.digest, 120_000);
  check("the opened archive reaches device storage", Boolean(opened.digest && opened.digest !== before.digest));
  const selector = canvasSelector + " [data-ink-world]";
  const world = page.locator(selector).first();
  const rendered = world.locator("[data-ink-block-id]");
  await rendered.first().waitFor({ state: "attached" });
  const waitForTransform = (previous) => page.waitForFunction(({ selector, previous }) => {
    const transform = document.querySelector(selector)?.style.transform;
    return Boolean(transform && transform !== previous);
  }, { selector, previous }, { timeout: 5000 }).then(() => true, () => false);
  const point = await spot(page, 0.6, 0.6);
  await page.mouse.move(point.x, point.y);
  const originalTransform = await world.evaluate((node) => node.style.transform);
  await page.keyboard.down(mod);
  try { await page.mouse.wheel(0, -600); }
  finally { await page.keyboard.up(mod); }
  check("the canvas zooms after opening 5,000 blocks", await waitForTransform(originalTransform));
  const mounted = await rendered.count();
  check("the zoomed viewport mounts only nearby blocks", mounted > 0 && mounted < all.length / 2, { mounted });
  const previousTransform = await world.evaluate((node) => node.style.transform);
  const panStarted = Date.now();
  await page.mouse.wheel(250, 220);
  const panned = await waitForTransform(previousTransform);
  check("the canvas pans after opening 5,000 blocks", panned, { milliseconds: Date.now() - panStarted, mounted: await rendered.count() });
  const added = await insert(page, "math", await spot(page, 0.93, 0.9)).catch(() => null);
  check("an edit works after opening", Boolean(added));
  if (!added) return;
  const edited = await persisted(page, opened.digest, 120_000);
  check("the edit reaches device storage", Boolean(edited.digest && edited.digest !== opened.digest));
  await focusCanvas(page);
  await page.keyboard.press(mod + "+z");
  const undone = await until(page, items => items.length === count, 60_000);
  check("undo removes the edit", hasOriginalIds(undone));
  const undoCheckpoint = await persisted(page, edited.digest, 120_000);
  check("undo reaches device storage before reload", Boolean(undoCheckpoint.digest && undoCheckpoint.digest !== edited.digest));
  await page.reload({ waitUntil: "domcontentloaded" });
  await ready(page, 180_000);
  const restored = await until(page, items => items.length === count, 180_000);
  check("all 5,000 original block IDs survive reload", hasOriginalIds(restored), { blocks: restored.length });
  await clearNote(page);
  check("select all and delete removes the 5,000 blocks", (await until(page, items => items.length === 0, 120_000)).length === 0);
  await page.keyboard.press(mod + "+z");
  const restoredByUndo = await until(page, items => items.length === count, 120_000);
  check("one undo recovers the original 5,000 block IDs", hasOriginalIds(restoredByUndo));
}
