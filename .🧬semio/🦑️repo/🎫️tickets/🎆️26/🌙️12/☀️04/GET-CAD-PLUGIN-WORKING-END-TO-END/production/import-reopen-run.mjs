/** 📦️ Imports 100 boxes, opens the document again 2 s later without any undo, imports 100 more and opens it twice: every object must be back.
 * usage: import-reopen-run.mjs <url> */
import { close, session, sleep } from "./checks-lib.mjs";

const [url] = process.argv.slice(2);
const boxes = n => {
  const lines = [];
  for (let i = 0; i < n; i++) {
    const x = (i % 25) * 2, y = -8 - Math.floor(i / 25) * 2, b = i * 8;
    if (!process.env.ONEBODY || !i) lines.push(process.env.ONEBODY ? "o body" : `o box_${i + 1}`);
    for (const [dx, dy, dz] of [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0], [0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]]) lines.push(`v ${x + dx} ${y + dy} ${dz}`);
    for (const face of [[1, 4, 3, 2], [5, 6, 7, 8], [1, 2, 6, 5], [2, 3, 7, 6], [3, 4, 8, 7], [4, 1, 5, 8]]) lines.push(`f ${face.map(v => v + b).join(" ")}`);
  }
  return Buffer.from(lines.join("\n") + "\n");
};
const pick = async (s, n) => {
  const { page } = s, search = page.locator("#cad-play-shape").getByPlaceholder("Search entries");
  if (!await search.isVisible().catch(() => false)) await page.locator("#cad-play-shape").getByText("Actions", { exact: true }).first().click();
  await search.fill("port"); await sleep(600);
  const before = await s.count(), [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 20000 }), page.getByRole("button", { name: "Import CAD File" }).click()]);
  const t0 = Date.now(); await chooser.setFiles({ name: `boxes-${n}.obj`, mimeType: "model/obj", buffer: boxes(n) });
  const ok = !!await s.until(l => l.length === before + n, 240000);
  console.log(`import of ${n}: ${ok ? "all there" : "NOT all: " + (await s.count() - before)} after ${((Date.now() - t0) / 1000).toFixed(0)} s`);
};
const again = async s => { const want = await s.count(), t1 = Date.now(); await s.page.reload(); await s.load(); const ok = !!await s.until(l => l.length >= want, 200000); await sleep(3000); console.log(`reopened: wanted ${want}, there ${await s.count()}, ${ok ? "whole" : "NOT WHOLE"} ${((Date.now() - t1) / 1000).toFixed(0)} s`); };
const s = await session(url);
try { await s.open(); await pick(s, 100); await sleep(2000); await again(s); await pick(s, 100); await sleep(2000); await again(s); await again(s); }
catch (error) { console.log(String(error).slice(0, 300)); }
await s.close(); await close();
