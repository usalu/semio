import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
const check = `
  const inspectKept = async phase => console.log("Kept window packs", phase, JSON.stringify(await page.evaluate(async () => {
    const db = await new Promise((resolve, reject) => {
      const request = indexedDB.open("semio-window-configs");
      request.onerror = () => reject(request.error);
      request.onsuccess = () => resolve(request.result);
    });
    try {
      const transaction = db.transaction("configs", "readonly");
      const records = await new Promise((resolve,reject) => {
        const request = transaction.objectStore("configs").getAll();
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error);
      });
      return records.filter(Array.isArray).flat().filter(record => record.window_id).map(record => {
        const bytes = Array.from(record.envelope_pack);
        const text = String.fromCharCode(...bytes.slice(0,262144));
        return {window:record.window_id, size:bytes.length, tokens:[...text.matchAll(/page-[12]/g)].map(match=>[match.index,match[0]]), header:bytes.slice(0,32)};
      });
    } finally { db.close(); }
  })));
  await inspectKept("before-reload");
`;
Bun.plugin({ name: "Kept Preview config material witness", setup(builder) {
  builder.onLoad({filter: /pages-reload-smoke\.mjs$/}, async ({path}) => {
    const source = await readFile(path, "utf8");
    const reload = '  stage = "reload";';
    const restored = '  stage = "verify restored story";';
    assert.equal(source.split(reload).length,2);
    assert.equal(source.split(restored).length,2);
    return { contents: source.replace(reload, check + reload).replace(restored, '  await inspectKept("after-boot");\n' + restored), loader: "js" };
  });
} });
await import(pathToFileURL(process.argv[2]).href);
