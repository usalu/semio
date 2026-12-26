/** 🗝️ Opens a saved browser profile whose document did not open, on the site served at the origin it was saved on: whole or not, how long, then a new box, undo, redo and a reload.
 * With SERVER=<host:port> the site of another port is opened under the origin the profile was saved on.
 * usage: failing-document-run.mjs <origin> <COPY of the profile> <expected objects> */
import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";
const [url, dir, expected] = process.argv.slice(2), shape = "#cad-play-shape .semio-world-3d-host", sleep = ms => new Promise(r => setTimeout(r, ms));
const context = await chromium.launchPersistentContext(dir, { channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist", ...(process.env.SERVER ? [`--host-resolver-rules=MAP 127.0.0.1:8793 ${process.env.SERVER}`] : [])], viewport: { width: 1400, height: 900 } });
const page = await context.newPage(), said = [];
page.on("console", m => { if (["error", "warning"].includes(m.type())) said.push(m.text().slice(0, 700)); });
const count = () => page.evaluate(sel => JSON.parse(document.querySelector(sel)?.dataset.instancesJson ?? "[]").length, shape).catch(() => 0);
const opens = async n => { const t0 = Date.now(); for (; Date.now() - t0 < 240000; await sleep(250)) { if (await count() >= n) return `whole, ${await count()} objects after ${((Date.now() - t0) / 1000).toFixed(1)} s`; if (/could not be opened completely|nicht vollst/.test(await page.evaluate(() => document.body?.innerText ?? "").catch(() => ""))) return `NOT OPENED after ${((Date.now() - t0) / 1000).toFixed(0)} s: ${said.filter(l => /document-load|stood still/i.test(l)).slice(-1).join("").slice(0, 500)}`; } return "not in 240 s"; };
await page.goto(url); const first = await opens(Number(expected)); console.log("first opening:", first);
if (first.startsWith("whole")) {
  await sleep(4000); const n = await count(); await page.mouse.click(680, 250); await sleep(400);
  const until = async (m, ms = 15000) => { for (const t = Date.now(); Date.now() - t < ms; await sleep(60)) if (await count() === m) return true; return false; };
  await page.keyboard.press("Meta+z"); console.log("undo of an old step:", await until(n - 1)); await page.keyboard.press("Meta+Shift+z"); console.log("redo:", await until(n));
  await page.keyboard.press("Shift+B"); await sleep(500); for (const [x, y] of [[95, 320], [150, 342], [150, 280]]) { await page.mouse.click(x, y); await sleep(500); } console.log("a new box:", await until(n + 1), await count());
  await sleep(6000); const m = await count(); await page.reload(); console.log("after a reload:", await opens(m));
}
await context.close();
