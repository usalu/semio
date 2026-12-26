import {mkdirSync, writeFileSync} from "node:fs";
import {ready, text, type Scenario} from "../lib.ts";

/** 💾️ ENERGY_STORED=<folder>: writes the documents this browser keeps, for a replay outside the page. */
export const scenario: Scenario = {id: "stored", title: "Keep the stored documents and open them again", async run(context) {
  const folder = process.env.ENERGY_STORED;
  if (!folder) return;
  mkdirSync(folder, {recursive: true});
  const rows: [string, string][] = await context.page.evaluate(async () => {
    const database: IDBDatabase = await new Promise(done => {const open = indexedDB.open("semio-site"); open.onsuccess = () => done(open.result);});
    const store = database.transaction("documents").objectStore("documents"), keys = store.getAllKeys(), values = store.getAll();
    await new Promise(done => {values.onsuccess = done;});
    database.close();
    return keys.result.map((key, index) => {const bytes = new Uint8Array(values.result[index].bytes); let text = ""; for (let at = 0; at < bytes.length; at += 32768) text += String.fromCharCode(...bytes.subarray(at, at + 32768)); return [String(key), btoa(text)];});
  });
  rows.forEach(([key, bytes], index) => {const raw = Buffer.from(bytes, "base64"); writeFileSync(`${folder}/${index}.bin`, raw); console.log("[stored]", index, raw.length, key.slice(-120));});
  const model = async () => (await text(context)).match(/Name: [^\n]+|Zones: \d+|Surfaces: \d+|Materials: \d+|Schedules: \d+/gu)?.join(" ") ?? "";
  const before = await model(), errors = context.errors.length;
  await context.page.reload();
  await ready(context);
  await context.page.waitForTimeout(10_000);
  const after = await model();
  context.check("the document is back after a reload", before !== "" && after === before, `${before} | ${after} | ${context.errors.slice(errors).join(" ; ").slice(0, 900)}`);
}};
