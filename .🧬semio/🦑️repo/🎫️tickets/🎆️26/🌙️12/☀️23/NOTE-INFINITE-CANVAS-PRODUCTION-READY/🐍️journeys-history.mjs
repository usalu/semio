/** 📜️ Long histories: many edits with undos and redos, one edit that deletes 200 blocks, and more than 1 MiB of small edits,
 * each saved, reloaded and compared block by block; then one more edit must still be saved. */
import { blocks, canonical, clearNote, deliver, focusCanvas, insert, mod, persisted, ready, select, settled, spot, until } from "./🐍️journey-lib.mjs";

/** 📏️ Content and history bytes and the history records of every stored document. */
const stored = (page) => page.evaluate(async () => {
  const database = await new Promise((resolve) => { const request = indexedDB.open("semio.backbone"); request.onsuccess = () => resolve(request.result); });
  const store = database.transaction("documents").objectStore("documents");
  const ask = (request) => new Promise((resolve) => (request.onsuccess = () => resolve(request.result)));
  const [keys, values] = await Promise.all([ask(store.getAllKeys()), ask(store.getAll())]);
  database.close();
  return keys.flatMap((key, index) => {
    const bytes = values[index].archive;
    if (!bytes || String(key).startsWith("blob")) return [];
    let at = 1;
    const varint = () => { let value = 0, scale = 1; for (;;) { const byte = bytes[at++]; value += (byte & 127) * scale; if (byte < 128) return value; scale *= 128; } };
    const pack = varint();
    at += pack;
    const spr = varint();
    let records = 0;
    for (const end = at + spr, start = (at += 32); at < end && start <= end; records += 1) at += varint() + 8;
    return spr === 0 ? [] : [{ key: String(key).split("\u0000")[1], pack, spr, records }];
  });
});
const largest = async (page) => (await stored(page)).sort((left, right) => right.spr - left.spr)[0];

async function reloads(page, { check, shot }, label) {
  await settled(page, 1500, 120000);
  await persisted(page, "", 120000);
  const before = await canonical(page);
  const count = (await blocks(page)).length;
  const record = await largest(page);
  const started = Date.now();
  await page.reload({ waitUntil: "domcontentloaded" });
  await ready(page, 300000);
  await until(page, (all) => all.length === count, 300000);
  await settled(page, 1500, 120000);
  const after = await canonical(page);
  check(`${label}: the document is the same after a reload`, after === before, { blocks: [count, (await blocks(page)).length], ms: Date.now() - started, record });
  await shot(page, label);
  const more = await insert(page, "note.sticky", await spot(page, 0.9, 0.85)).catch(() => null);
  check(`${label}: an edit after the reload works`, Boolean(more));
}

const press = async (page, key, times) => {
  for (let index = 0; index < times; index += 1) {
    await page.keyboard.press(key);
    await page.waitForTimeout(40);
  }
  await settled(page, 1500, 120000);
};

const one = async (page) => {
  await clearNote(page);
  const block = await insert(page, "note.sticky", await spot(page, 0.4, 0.4));
  await select(page, block.id);
  await focusCanvas(page);
  return block.id;
};

export const history = {
  "history-undos": {
    async run(page, tools) {
      await one(page);
      await press(page, "ArrowRight", 150);
      await press(page, `${mod}+z`, 60);
      await press(page, `${mod}+Shift+z`, 30);
      await press(page, `${mod}+z`, 20);
      await press(page, "ArrowDown", 40);
      await reloads(page, tools, "300 edits with undos and redos");
    },
  },
  "history-bulk-delete": {
    async run(page, tools) {
      await clearNote(page);
      const many = Array.from({ length: 200 }, (_, index) => ({ kind: "text", id: `bulk-${index}`, name: `Block ${index}`, x: (index % 20) * 200, y: Math.floor(index / 20) * 140, width: 180, height: 60, rotation: 0, visible: true, locked: false, paragraphs: [{ runs: [{ text: `Block ${index}` }] }], fontSize: 16, fontWeight: "normal", align: "left" }));
      await deliver(page, "paste", { strings: { "application/x-semio-ink+json": JSON.stringify({ schema: "ink.clipboard", blocks: many }) } });
      tools.check("200 blocks are there", (await until(page, (all) => all.length >= 200, 120000)).length >= 200, (await blocks(page)).length);
      await settled(page, 1500, 120000);
      await focusCanvas(page);
      await page.keyboard.press(`${mod}+a`);
      await page.keyboard.press("Delete");
      tools.check("one edit deletes them", (await until(page, (all) => all.length === 0, 120000)).length === 0, (await blocks(page)).length);
      await settled(page, 1500, 120000);
      await page.keyboard.press(`${mod}+z`);
      tools.check("undo brings them back", (await until(page, (all) => all.length >= 200, 120000)).length >= 200, (await blocks(page)).length);
      await reloads(page, tools, "200 blocks deleted and restored");
    },
  },
  "history-long": {
    async run(page, tools) {
      await one(page);
      await press(page, "ArrowRight", 600);
      await press(page, "ArrowDown", 600);
      await persisted(page, "", 120000);
      const record = await largest(page);
      tools.check("1,200 small edits are more than 1 MiB of history", record.spr > 1024 * 1024, record);
      await reloads(page, tools, "1,200 small edits");
    },
  },
};
