/** 🏃️ Draws many boxes that stay, with undo and redo mixed in, and times every block and the reopening. usage: long-session-run.mjs <url> <edits> <reopen after,…> */
import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";
const [url, edits = "300", reopen = "50,150,300"] = process.argv.slice(2);
const stops = reopen.split(",").map(Number);
const browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"] });
const page = await browser.newPage({ viewport: { width: 1400, height: 900 } });
const logs = [], sleep = ms => new Promise(done => setTimeout(done, ms));
page.on("console", m => { if (m.type() === "warning" || m.type() === "error") logs.push(m.text().slice(0, 240)); });
page.on("pageerror", e => logs.push("pageerror " + e.message));
const cdp = await page.context().newCDPSession(page);
const count = () => page.evaluate(() => { const host = document.querySelector("#cad-play-shape .semio-world-3d-host"); return host ? JSON.parse(host.dataset.instancesJson ?? "[]").length : -1; });
const until = async (wanted, ms) => { const start = Date.now(); for (;;) { const n = await count(); if (n === wanted) return Date.now() - start; if (Date.now() - start > ms) return -1; await sleep(15); } };
const stop = async (why) => { console.log("STOPPED:", why); await page.screenshot({ path: process.env.SHOT ?? "/tmp/long-session.png" }); console.log([...new Set(logs.filter(line => !line.startsWith("IO ")))].slice(-12).join("\n")); console.log(logs.slice(0, 60).join("\n")); console.log(await page.evaluate(() => { const a = document.activeElement; return "focus " + a?.tagName + " " + (a?.getAttribute("aria-label") ?? a?.id ?? "") + "; notices: " + [...document.querySelectorAll("[role=status],[role=alert]")].map(e => e.textContent).filter(Boolean).join(" | ").slice(0, 400); })); console.log((await page.evaluate(() => document.body.innerText)).replace(/\s+/g, " ").slice(0, 500)); await browser.close(); process.exit(1); };
const open = async (wanted) => {
  const start = Date.now();
  await page.goto(url);
  await page.waitForSelector("#root [data-ui-node-id]", { timeout: 120000 });
  const usable = Date.now() - start;
  if (wanted === undefined) { await sleep(4000); return `usable ${usable} ms`; }
  const all = await until(wanted, 240000);
  if (all < 0) await stop(`reopened with ${await count()} instead of ${wanted} objects`);
  return `usable ${usable} ms, all ${wanted} objects ${Date.now() - start} ms`;
};
const mouse = (type, x, y, buttons) => cdp.send("Input.dispatchMouseEvent", { type, x, y, button: type === "mouseMoved" ? "none" : "left", buttons, clickCount: type === "mouseMoved" ? 0 : 1 });
const press = async (x, y) => { await mouse("mouseMoved", x, y, 0); await sleep(25); await mouse("mousePressed", x, y, 1); await sleep(25); await mouse("mouseReleased", x, y, 0); await sleep(25); };
console.log("first start:", await open());
let expected = await count(), times = [], undos = [], lost = 0;
const middle = list => [...list].sort((a, b) => a - b)[Math.floor(list.length / 2)] ?? 0;
for (let i = 1; i <= Number(edits); i++) {
  if (stops.includes(i - 1)) { logs.length = 0; if (process.env.WAIT) await sleep(Number(process.env.WAIT)); if (process.env.CLICK) { await press(500, 380); await sleep(800); } }
  const x = 60 + (i % 9) * 14, y = 320 + (Math.floor(i / 9) % 6) * 8;
  await page.keyboard.press("Shift+B");
  await sleep(40);
  for (const point of [[x, y], [x + 80, y + 30], [x + 80, y - 40]]) await press(...point);
  const took = await until(expected + 1, 5000);
  if (took < 0) { await page.screenshot({ path: process.env.SHOT }); console.log("PROMPT", await page.evaluate(() => [...document.querySelectorAll("[data-slot=window-tool-prompt],[data-slot^=window-tool]")].map(e => e.textContent).join(" || ").slice(0, 500))); }
  if (took < 0) { lost++; for (let k = 0; k < 3; k++) await page.keyboard.press("Escape"); await sleep(600); const now = await count(); if (now < 0 || lost > 0) await stop(`edit ${i}: ${now} objects, expected ${expected + 1}`); expected = now; continue; }
  expected++; times.push(took);
  if (i % 5 === 0) { await sleep(400); await page.keyboard.press("Meta+z"); const back = await until(expected - 1, 15000); await sleep(400); await page.keyboard.press("Meta+Shift+z"); const again = await until(expected, 15000); if (back < 0 || again < 0) await stop(`edit ${i}: undo ${back}, redo ${again}, objects ${await count()}`); undos.push(back + again); }
  if (i % 50 === 0) { const heap = (await cdp.send("Runtime.getHeapUsage")).usedSize; console.log(`edits ${i}: ${expected} objects, object after release ${middle(times)} ms (worst ${Math.max(...times)}), undo+redo ${middle(undos)} ms, JS heap ${(heap / 1048576).toFixed(0)} MB, lost ${lost}`); times = []; undos = []; }
  if (stops.includes(i) && process.env.UNDO) { for (let k = 0; k < Number(process.env.UNDO); k++) { await sleep(500); await page.keyboard.press("Meta+z"); const back = await until(expected - 1, 8000); if (back < 0) await stop(`undo before the reload ${k}`); expected--; } }
  if (stops.includes(i)) { await sleep(2500); console.log(`reopen after ${i}:`, await open(expected)); await sleep(2000); }
}
if (process.env.AFTER) { await sleep(600); await page.keyboard.press("Meta+z"); console.log("undo after:", await until(expected - 1, 8000)); await sleep(600); await page.keyboard.press("Meta+Shift+z"); console.log("redo after:", await until(expected, 8000)); }
console.log("DONE", expected, "objects; messages:", [...new Set(logs)].slice(0, 8).join(" | ") || "none");
await browser.close();
