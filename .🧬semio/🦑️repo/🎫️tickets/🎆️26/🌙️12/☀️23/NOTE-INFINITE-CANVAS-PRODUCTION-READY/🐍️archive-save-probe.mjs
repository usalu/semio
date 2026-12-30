/** 🔬️ Adds small pictures one by one and prints what `semio.backbone` holds after each, then reloads:
 * `SEMIO_PROBE_URL=… PICTURES=24 SIDE=105 node 🐍️archive-save-probe.mjs`. */
import { randomFillSync } from "node:crypto";
import { PNG } from "pngjs";
import { journey, deliver, blocks, clearNote, spot, until, settled, ready } from "./🐍️journey-lib.mjs";

const count = Number(process.env.PICTURES ?? 8);
const side = Number(process.env.SIDE ?? 105);
const quiet = Number(process.env.QUIET ?? 500);
const noise = (seed) => {
  const picture = new PNG({ width: side, height: side });
  randomFillSync(picture.data);
  picture.data[0] = seed;
  return PNG.sync.write(picture).toString("base64");
};
const records = (page) => page.evaluate(async () => {
  const database = await new Promise((resolve) => { const request = indexedDB.open("semio.backbone"); request.onsuccess = () => resolve(request.result); });
  const store = database.transaction("documents").objectStore("documents");
  const ask = (request) => new Promise((resolve) => (request.onsuccess = () => resolve(request.result)));
  const [keys, values] = await Promise.all([ask(store.getAllKeys()), ask(store.getAll())]);
  database.close();
  return keys.map((key, index) => {
    const bytes = values[index].archive;
    if (!bytes || String(key).startsWith("blob")) return null;
    let at = 1;
    const varint = () => { let value = 0, scale = 1; for (;;) { const byte = bytes[at++]; value += (byte & 127) * scale; if (byte < 128) return value; scale *= 128; } };
    const pack = varint(); at += pack; const spr = varint(); at += spr;
    return { key: String(key).split("\u0000")[1], total: bytes.length, pack, spr, members: varint() };
  }).filter(Boolean);
});

await journey("archive-save", async (page, { check }) => {
  await clearNote(page);
  console.log("start", JSON.stringify(await records(page)));
  for (let index = 0; index < count; index += 1) {
    const started = Date.now();
    const had = (await blocks(page)).length;
    await deliver(page, "drop", { files: [{ name: `noise-${index}.png`, type: "image/png", base64: noise(index) }] }, await spot(page, 0.1 + (index % 6) * 0.14, 0.15 + (Math.floor(index / 6) % 4) * 0.2));
    const all = await until(page, (now) => now.length > had, 60000);
    const shown = Date.now() - started;
    if (all.length === had) break;
    await settled(page, quiet, 60000);
    console.log(index, "shown", shown, "ms", JSON.stringify(await records(page)));
  }
  for (let step = 0; step < 6; step += 1) { await page.waitForTimeout(5000); console.log("after", (step + 1) * 5, "s", JSON.stringify(await records(page))); }
  const had = (await blocks(page)).length;
  const marks = () => page.evaluate(() => Object.entries(localStorage).filter(([key]) => /autosave|folder|shown/iu.test(key)).map(([key, value]) => `${key}=${value.slice(0, 300)}`));
  console.log("marks before reload", JSON.stringify(await marks()));
  const reload = Date.now();
  await page.reload({ waitUntil: "domcontentloaded" });
  await ready(page, 180000).catch((error) => check("boots after reload", false, String(error.message).slice(0, 300)));
  console.log("reloaded", Date.now() - reload, "ms", JSON.stringify(await records(page)));
  const all = await until(page, (now) => now.length >= had, Number(process.env.REOPEN_MS ?? 60000)).catch(() => []);
  console.log("marks after reload", JSON.stringify(await marks()), JSON.stringify(await records(page)));
  check("pictures are there after reload", all.length >= had, { had, now: all.length, ms: Date.now() - reload });
});
