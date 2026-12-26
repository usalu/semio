/** 🐌️ Imports boxes, then opens the document three times with the whole browser on the efficiency cores (a slow computer): every object must be back.
 * usage: slow-reopen-run.mjs <url> [boxes=100] */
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
const { execSync } = await import("node:child_process");
const mine = () => execSync("ps -axo pid,ppid,command", { maxBuffer: 1 << 26 }).toString().split("\n").map(l => l.trim().split(/\s+/)).filter(p => p.length > 2);
const tree = () => { const rows = mine(), found = new Set([String(process.pid)]); for (let grew = true; grew;) { grew = false; for (const [pid, parent] of rows) if (found.has(parent) && !found.has(pid)) { found.add(pid); grew = true; } } found.delete(String(process.pid)); return [...found]; };
const slow = on => { for (const pid of tree()) { try { execSync(`taskpolicy ${on ? "-b" : "-B"} -p ${pid}`, { stdio: "ignore" }); } catch {} } };
const spin = async s => s.page.evaluate(() => { const t = performance.now(); let x = 0; for (let i = 0; i < 3e8; i += 1) x += i % 7; return Math.round(performance.now() - t) + (x < 0 ? 1 : 0); });
const s = await session(url), faults = [];
const seen = () => s.page.evaluate(sel => JSON.parse(document.querySelector(sel)?.dataset.instancesJson ?? "[]").length, "#cad-play-shape .semio-world-3d-host").catch(() => 0);
const refused = () => s.page.evaluate(() => /could not be opened completely|was not opened/i.test(document.body?.innerText ?? "")).catch(() => false);
const reach = async (n, ms) => { for (const t = Date.now(); Date.now() - t < ms; await sleep(500)) { if (await seen() >= n) return true; if (await refused()) return false; } return false; };
s.page.on("console", m => { if (/document-load|not opened|stood still|ceiling|no progress/i.test(m.text())) faults.push(m.text().slice(0, 600)); });
try {
  await s.open(); await pick(s, Number(process.argv[3] ?? 100)); await sleep(6000);
  const want = await s.count(); console.log("normal speed, loop:", await spin(s), "ms");
  for (let k = 1; k <= 3; k += 1) {
    faults.length = 0; slow(true); const t1 = Date.now(); await s.page.reload({ waitUntil: "commit", timeout: 120000 }); const timer = setInterval(() => slow(true), 3000);
    const ok = await reach(want, 480000); console.log(`slow ${k}: wanted ${want}, there ${await seen()}, ${ok ? "whole" : "NOT WHOLE"} after ${((Date.now() - t1) / 1000).toFixed(0)} s, loop ${await spin(s)} ms; faults: ${faults[0] ?? "none"}`); clearInterval(timer);
    if (!ok) break;
  }
  slow(false); await s.page.reload({ waitUntil: "commit", timeout: 120000 }); console.log("normal speed again:", await reach(want, 200000), await seen(), "of", want);
} catch (error) { console.log(String(error).slice(0, 300)); }
slow(false); setTimeout(() => process.exit(0), 20000).unref(); await s.close(); await close();
