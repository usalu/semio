/** 📖️ Reopening large histories and large documents: many small edits, one edit that removes 200 blocks, 24 pictures and 104 KB
 * of text. While the note is opening, nothing typed may vanish or overwrite it. Also the export of a large note. */
import { randomFillSync } from "node:crypto";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { PNG } from "pngjs";
import { checkExport, exportFormats } from "./🐍️export-checks.mjs";
import { exportAs } from "./🐍️journeys-shell.mjs";
import { blocks, canonical, clearNote, deliver, focusCanvas, insert, mod, persisted, plain, ready, settled, spot, until } from "./🐍️journey-lib.mjs";

const OPENING = /Opening|Loading|wird geöffnet|Öffne|Lädt/i;

/** 👀️ Records every distinct combination of status text, block count and canvas presence from the first frame. */
const WATCH = () => {
  const timeline = (window.__opening = []);
  let last = "";
  const look = () => {
    const status = [...document.querySelectorAll('[role="status"], [role="alert"], [aria-busy="true"], progress')].map((element) => element.textContent.trim().slice(0, 100)).filter(Boolean).join(" / ");
    const state = JSON.stringify({ status, blocks: document.querySelectorAll("[data-ink-block-id]").length, canvas: Boolean(document.querySelector("[data-ink-insert-button]")) });
    if (state !== last) timeline.push([Math.round(performance.now()), JSON.parse((last = state))]);
    requestAnimationFrame(look);
  };
  requestAnimationFrame(look);
};

const count = async (page) => (await blocks(page)).length;

/** 🔄️ Reloads, pastes one line while the note is still opening, and waits up to four minutes for the whole document. */
export async function reopen(page, { check, shot, out }, label, want, wantCount) {
  await persisted(page, "", 120000);
  await page.addInitScript(WATCH);
  const started = Date.now();
  await page.reload({ waitUntil: "domcontentloaded" });
  const canvas = page.locator("[data-ink-insert-button]").first();
  await canvas.waitFor({ timeout: 240000 }).catch(() => {});
  const early = { canvasAfterMs: Date.now() - started, blocksThen: await count(page), pasted: false, shown: false };
  if (early.blocksThen !== wantCount) {
    await shot(page, `${label}-opening`);
    await deliver(page, "paste", { strings: { "text/plain": "typed while opening" } }).then(() => (early.pasted = true), () => {});
    await page.waitForTimeout(700);
    early.shown = (await blocks(page)).some((block) => plain(block) === "typed while opening");
  }
  await ready(page, 240000).catch((error) => (early.boot = String(error.message).slice(0, 200)));
  const all = await until(page, (now) => now.length >= wantCount, 240000);
  const ms = Date.now() - started;
  const timeline = await page.evaluate(() => window.__opening);
  const statuses = [...new Set(timeline.map(([, state]) => state.status).filter((status) => OPENING.test(status)))];
  const record = { label, ms, wantCount, got: all.length, early, statuses, timeline: timeline.slice(0, 40) };
  writeFileSync(join(out, `${label.replace(/[^a-z0-9]+/gi, "-")}.json`), JSON.stringify(record, null, 2));
  check(`${label}: the whole note opens`, all.length >= wantCount && !early.boot, { got: all.length, want: wantCount, ms, boot: early.boot });
  const kept = await canonical(page);
  const without = JSON.parse(kept);
  without.blocks = without.blocks.filter((block) => plain(block) !== "typed while opening");
  without.findItems = [];
  const expected = { ...JSON.parse(want), findItems: [] };
  const differing = without.blocks.map((block, index) => [block, expected.blocks[index]]).filter(([now, then]) => JSON.stringify(now) !== JSON.stringify(then)).slice(0, 2);
  check(`${label}: it opens exactly as it was left`, JSON.stringify(without.blocks) === JSON.stringify(expected.blocks), { got: without.blocks.length, want: expected.blocks.length, differing: differing.map(([now, then]) => Object.keys({ ...now, ...then }).filter((key) => JSON.stringify(now?.[key]) !== JSON.stringify(then?.[key])).map((key) => [key, then?.[key], now?.[key]])) });
  if (early.shown) check(`${label}: words entered while opening are not lost`, all.some((block) => plain(block) === "typed while opening"), early);
  if (ms > 3000) check(`${label}: a slow opening says that it is opening`, statuses.length > 0, { ms, statuses, timeline: timeline.slice(0, 8) });
  console.log(JSON.stringify({ label, ms, early, statuses: statuses.slice(0, 3) }));
  await shot(page, label);
}

const textBlock = (index, x, y) => ({ kind: "text", id: `bulk-${index}`, name: `Block ${index}`, x, y, width: 180, height: 40, rotation: 0, visible: true, locked: false, paragraphs: [{ runs: [{ text: `Block ${index}` }] }], fontSize: 14, fontWeight: "normal", align: "left" });

export async function pasteBlocks(page, total) {
  for (let start = 0; start < total; start += 100) {
    const had = await count(page);
    const batch = Array.from({ length: Math.min(100, total - start) }, (_, index) => textBlock(start + index, ((start + index) % 20) * 200, Math.floor((start + index) / 20) * 60));
    await deliver(page, "paste", { strings: { "application/x-semio-ink+json": JSON.stringify({ schema: "ink.clipboard", blocks: batch }) } });
    if ((await until(page, (all) => all.length > had, 90000)).length === had) break;
  }
}

const noise = (side, seed) => {
  const picture = new PNG({ width: side, height: side });
  randomFillSync(picture.data);
  picture.data[0] = seed;
  return PNG.sync.write(picture).toString("base64");
};

export async function pictures(page, total) {
  for (let index = 0; index < total; index += 1) {
    const had = await count(page);
    await deliver(page, "drop", { files: [{ name: `noise-${index}.png`, type: "image/png", base64: noise(110, index) }] }, await spot(page, 0.1 + (index % 6) * 0.14, 0.15 + Math.floor(index / 6) * 0.2));
    if ((await until(page, (all) => all.length > had, 60000)).length === had) break;
    await settled(page, 500);
  }
}

export async function longText(page, kilobytes) {
  for (let index = 0; index * 25 < kilobytes; index += 1) {
    const had = await count(page);
    await deliver(page, "paste", { strings: { "text/plain": `${index} ${"word ".repeat(5000)}` } });
    if ((await until(page, (all) => all.length > had, 60000)).length === had) break;
    await settled(page, 500);
  }
}

/** ✏️ `edits` single small edits: nudging one block with the arrow keys, each its own undo step. */
const manyEdits = (edits) => async (page, tools) => {
  await clearNote(page);
  await insert(page, "text", await spot(page, 0.4, 0.4));
  await page.keyboard.type("nudged");
  await page.keyboard.press(`${mod}+Enter`);
  await settled(page);
  await focusCanvas(page);
  await page.keyboard.press(`${mod}+a`);
  await page.waitForTimeout(800);
  const x = (await blocks(page))[0].x;
  for (let index = 0; index < edits; index += 1) {
    await page.keyboard.press("ArrowRight");
    await page.waitForTimeout(150);
  }
  await settled(page, 3000, 120000);
  tools.check(`${edits} small edits are made, one per key press`, Math.round((await blocks(page))[0].x - x) === edits, Math.round((await blocks(page))[0].x - x));
  await reopen(page, tools, `${edits} edits`, await canonical(page), 1);
  await focusCanvas(page);
  const before = await canonical(page);
  await page.keyboard.press(`${mod}+z`);
  tools.check("undo still works after reopening", (await settled(page, 3000)) !== before);
};

export const reopening = {
  "held-arrow-key": {
    async run(page, tools) {
      await clearNote(page);
      await insert(page, "text", await spot(page, 0.4, 0.4));
      await page.keyboard.type("nudged");
      await page.keyboard.press(`${mod}+Enter`);
      await settled(page);
      await focusCanvas(page);
      await page.keyboard.press(`${mod}+a`);
      await page.waitForTimeout(800);
      const x = async () => (await blocks(page))[0].x;
      const start = await x();
      for (let index = 0; index < 300; index += 1) {
        await page.keyboard.press("ArrowRight");
        await page.waitForTimeout(30);
      }
      await settled(page, 6000, 180000);
      const shown = Math.round((await x()) - start);
      tools.check("300 presses 30 ms apart all arrive", shown === 300, shown);
      await reopen(page, tools, "300 fast presses", await canonical(page), 1);
      const reloaded = Math.round((await x()) - start);
      tools.check("the canvas showed what the store holds, without a reload", reloaded === shown, { shown, reloaded });
    },
  },

  "reopen-140-edits": { run: manyEdits(140) },
  "reopen-300-edits": { run: manyEdits(300) },

  "reopen-delete-200": {
    async run(page, tools) {
      await clearNote(page);
      await pasteBlocks(page, 200);
      tools.check("200 blocks are there", (await count(page)) === 200, await count(page));
      const full = await settled(page);
      await focusCanvas(page);
      await page.keyboard.press(`${mod}+a`);
      await page.waitForTimeout(1500);
      await page.keyboard.press("Delete");
      tools.check("one delete removes all 200", (await until(page, (all) => all.length === 0, 60000)).length === 0, await count(page));
      await reopen(page, tools, "200 blocks deleted", await settled(page), 0);
      await focusCanvas(page);
      await page.keyboard.press(`${mod}+z`);
      tools.check("undo after the reload brings the 200 back", (await until(page, (all) => all.length === 200, 90000)).length === 200, await count(page));
      await reopen(page, tools, "200 blocks restored", full, 200);
    },
  },

  "reopen-24-pictures": {
    async run(page, tools) {
      await clearNote(page);
      await pictures(page, 24);
      tools.check("24 pictures are there", (await count(page)) === 24, await count(page));
      await reopen(page, tools, "24 pictures", await settled(page), 24);
    },
  },

  "reopen-104k-text": {
    async run(page, tools) {
      await clearNote(page);
      await longText(page, 100);
      const blocksThere = await count(page);
      tools.check("about 100 KB of text is there", (await blocks(page)).reduce((sum, block) => sum + plain(block).length, 0) > 95000, blocksThere);
      await reopen(page, tools, "100 KB text", await settled(page), blocksThere);
    },
  },

  "export-large-note": {
    async run(page, tools) {
      await clearNote(page);
      await pictures(page, 8);
      await longText(page, 100);
      await settled(page, 3000);
      for (const id of ["pdf", "png", "svg"]) {
        const started = Date.now();
        try {
          const file = await exportAs(page, exportFormats().find((format) => format.id === id), "en", tools.out);
          const result = await checkExport(id, file.bytes);
          tools.check(`${id} of the large note exports`, true, { bytes: file.bytes.length, ms: Date.now() - started, ...result, viewBox: undefined });
          tools.check(`${id} output is over 1 MB`, file.bytes.length > 1048576, file.bytes.length);
        } catch (error) {
          tools.check(`${id} of the large note exports`, false, { error: String(error.message).slice(0, 300), ms: Date.now() - started });
          await page.keyboard.press("Escape");
        }
      }
    },
  },
};
