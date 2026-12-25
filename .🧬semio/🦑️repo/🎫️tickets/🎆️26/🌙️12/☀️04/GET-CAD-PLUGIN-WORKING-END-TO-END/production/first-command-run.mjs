/** ⏱️ How long the first commands take after a large saved document was opened. usage: first-command-run.mjs <origin it was saved on> <COPY of the profile> <objects> */
import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";
const [url, dir, wanted] = process.argv.slice(2), sleep = ms => new Promise(done => setTimeout(done, ms));
const context = await chromium.launchPersistentContext(dir, { channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"], viewport: { width: 1400, height: 900 } });
const page = await context.newPage();
const count = () => page.evaluate(() => { const host = document.querySelector("#cad-play-shape .semio-world-3d-host"); return host ? JSON.parse(host.dataset.instancesJson ?? "[]").length : -1; }).catch(() => -2);
const until = async (n, ms) => { const start = Date.now(); while (Date.now() - start < ms) { if (await count() === n) return Date.now() - start; await sleep(50); } return -1; };
await page.goto(url);
console.log("opened after", await until(Number(wanted), 120000), "ms");
await sleep(1500);
const logs = []; page.on("console", m => { if (!/TRACE/.test(m.text())) logs.push(Math.round(performance.now()) + " " + m.text().slice(0, 220)); });
if (process.env.UNDOFIRST) { const from = await count(); await page.keyboard.press("Meta+z"); console.log("undo of a step before the reload", await until(from - 1, 6000)); console.log("notices:", await page.evaluate(() => [...document.querySelectorAll("[role=status],[role=alert]")].map(e => e.textContent).filter(Boolean).join(" | ").slice(0, 300))); }
if (process.env.DRAW) { const cdp = await context.newCDPSession(page); const press = async (x, y) => { for (const [type, buttons] of [["mouseMoved", 0], ["mousePressed", 1], ["mouseReleased", 0]]) { await cdp.send("Input.dispatchMouseEvent", { type, x, y, button: type === "mouseMoved" ? "none" : "left", buttons, clickCount: type === "mouseMoved" ? 0 : 1 }); await sleep(30); } }; for (let k = 0; k < 2; k++) { const from = await count(); await page.keyboard.press("Shift+B"); await sleep(60); for (const p of [[90, 330], [190, 370], [190, 290]]) await press(...p); console.log("draw", await until(from + 1, Number(process.env.WAIT ?? 90000)), "ms, objects", await count()); await sleep(500); } }
for (const [name, keys, change] of [["undo", "Meta+z", -1], ["redo", "Meta+Shift+z", 1], ["undo", "Meta+z", -1], ["redo", "Meta+Shift+z", 1]]) { const from = await count(); await page.keyboard.press(keys); console.log(name, await until(from + change, Number(process.env.WAIT ?? 90000)), "ms, objects", await count()); }
console.log(logs.slice(-6).join("\n"));
await context.close();
