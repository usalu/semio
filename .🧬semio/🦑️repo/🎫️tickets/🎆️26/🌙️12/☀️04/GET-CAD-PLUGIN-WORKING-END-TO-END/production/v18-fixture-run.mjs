/** 🗄️ Saves what a shipped guest stored after importing three separate boxes, as the old-document fixture.
 * usage: v18-fixture-run.mjs <url> <out file> */
import { writeFileSync } from "node:fs";
import { close, session, sleep } from "./checks-lib.mjs";

const [url, out] = process.argv.slice(2);
const lines = [];
for (let i = 0; i < 3; i++) {
  const x = 3 * i, y = -8, b = i * 8;
  lines.push(`o box_${i + 1}`);
  for (const [dx, dy, dz] of [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0], [0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]]) lines.push(`v ${x + dx} ${y + dy} ${dz}`);
  for (const face of [[1, 4, 3, 2], [5, 6, 7, 8], [1, 2, 6, 5], [2, 3, 7, 6], [3, 4, 8, 7], [4, 1, 5, 8]]) lines.push(`f ${face.map(v => v + b).join(" ")}`);
}
const s = await session(url), { page } = s;
await s.open();
const before = await s.count();
const search = page.locator("#cad-play-shape").getByPlaceholder("Search entries");
if (!await search.isVisible().catch(() => false)) await page.locator("#cad-play-shape").getByText("Actions", { exact: true }).first().click();
await search.fill("port"); await sleep(600);
const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 20000 }), page.getByRole("button", { name: "Import CAD File" }).click()]);
await chooser.setFiles({ name: "boxes.obj", mimeType: "model/obj", buffer: Buffer.from(lines.join("\n") + "\n") });
console.log("arrived", !!await s.until(l => l.length === before + 3, 120000), "objects before", before);
await sleep(8000);
const base64 = await page.evaluate(async () => {
  const done = r => new Promise((ok, no) => { r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); });
  const db = await done(indexedDB.open("semio-browser-documents"));
  const [archive] = await done(db.transaction("archives").objectStore("archives").getAll());
  let text = "";
  for (let at = 0; at < archive.length; at += 0x8000) text += String.fromCharCode(...archive.subarray(at, at + 0x8000));
  return btoa(text);
});
writeFileSync(out, Buffer.from(base64, "base64"));
console.log("bytes", Buffer.from(base64, "base64").length);
await s.close();
await close();
