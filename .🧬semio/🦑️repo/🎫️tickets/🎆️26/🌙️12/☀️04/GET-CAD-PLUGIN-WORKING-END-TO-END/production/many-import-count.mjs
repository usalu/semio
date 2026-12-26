/** 📏️ OBJ box imports counted on the real guest: arrival, undo, redo, reload, stored bytes, and the busy time and turns of the workers.
 * usage: many-import-count.mjs <url> [counts=25,50,100,200] */
import { execSync } from "node:child_process";
import { close, session, sleep } from "./checks-lib.mjs";

const [url, counts = "25,50,100,200"] = process.argv.slice(2);
const boxes = n => {
  const lines = [];
  for (let i = 0; i < n; i++) {
    const x = (i % 25) * 2, y = -8 - Math.floor(i / 25) * 2, b = i * 8;
    lines.push(`o box_${i + 1}`);
    for (const [dx, dy, dz] of [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0], [0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]]) lines.push(`v ${x + dx} ${y + dy} ${dz}`);
    for (const face of [[1, 4, 3, 2], [5, 6, 7, 8], [1, 2, 6, 5], [2, 3, 7, 6], [3, 4, 8, 7], [4, 1, 5, 8]]) lines.push(`f ${face.map(v => v + b).join(" ")}`);
  }
  return Buffer.from(lines.join("\n") + "\n");
};
/** Every value the page stored, by database and store: rows and bytes. */
const stored = page => page.evaluate(async () => {
  const size = v => v == null ? 0 : ArrayBuffer.isView(v) || v instanceof ArrayBuffer ? v.byteLength : v instanceof Blob ? v.size : typeof v === "string" ? v.length : typeof v === "object" ? Object.values(v).reduce((sum, x) => sum + size(x), 0) : 8;
  const out = {};
  for (const { name } of await indexedDB.databases()) {
    const db = await new Promise((ok, no) => { const r = indexedDB.open(name); r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); });
    for (const store of db.objectStoreNames) {
      const rows = await new Promise((ok, no) => { const r = db.transaction(store).objectStore(store).getAll(); r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); });
      if (rows.length) out[`${name}/${store}`] = [rows.length, rows.reduce((sum, row) => sum + size(row), 0)];
    }
    db.close();
  }
  return out;
});
const load = () => execSync("sysctl -n vm.loadavg").toString().trim();
for (const n of counts.split(",").map(Number)) {
  const s = await session(url), { page } = s;
  try {
    await s.open();
    const before = await s.count(), buffer = boxes(n), bare = await stored(page);
    const search = page.locator("#cad-play-shape").getByPlaceholder("Search entries");
    if (!await search.isVisible().catch(() => false)) await page.locator("#cad-play-shape").getByText("Actions", { exact: true }).first().click();
    await search.fill("port"); await sleep(600);
    const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 20000 }), page.getByRole("button", { name: "Import CAD File" }).click()]);
    const at = load(), t0 = Date.now(); await chooser.setFiles({ name: `boxes-${n}.obj`, mimeType: "model/obj", buffer });
    const whole = await s.until(l => l.length === before + n, 400000);
    const arrive = (Date.now() - t0) / 1000;
    console.log(`${n}: arrive ${whole ? arrive.toFixed(1) : "never"} s (load ${at})`);
    if (whole) {
      await sleep(8000);
      console.log(`${n}: stored before ${JSON.stringify(bare)}`);
      console.log(`${n}: stored after ${JSON.stringify(await stored(page))}`);
      await s.settle(); await page.mouse.click(680, 250);
      let t = Date.now(); await page.keyboard.press("Meta+z"); const undone = await s.until(l => l.length === before, 120000); console.log(`${n}: undo ${undone ? ((Date.now() - t) / 1000).toFixed(1) : "never"} s`);
      await sleep(3000); t = Date.now(); await page.keyboard.press("Meta+Shift+z"); const redone = await s.until(l => l.length === before + n, 120000); console.log(`${n}: redo ${redone ? ((Date.now() - t) / 1000).toFixed(1) : "never"} s`);
      await sleep(8000); const t1 = Date.now(); await page.reload(); await page.waitForSelector("#cad-play-shape .semio-world-3d-host[data-instances-json]", { timeout: 300000 });
      const again = await s.until(l => l.length === before + n, 300000);
      console.log(`${n}: reload ${again ? ((Date.now() - t1) / 1000).toFixed(1) : "never"} s (load ${load()})`);
    }
  } catch (error) { console.log(`${n}: ${String(error).slice(0, 200)}`); }
  await s.close();
}
await close();
