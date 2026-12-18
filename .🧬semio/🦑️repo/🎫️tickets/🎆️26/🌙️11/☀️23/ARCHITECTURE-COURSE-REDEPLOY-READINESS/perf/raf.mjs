/** 🔁️ Counts requestAnimationFrame callbacks by function name and mutation sources while idle and while the pointer sweeps, on the unminified analysis build. Usage: node raf.mjs [origin] */
import { open, sleep } from "./lib.mjs";
const s = await open("desktop", { origin: process.argv[2] ?? "http://127.0.0.1:6064", network: false, cpu: 4 });
const { page } = s;
await page.addInitScript(() => {
  window.__raf = new Map();
  const orig = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = (fn) => orig((t) => { const k = fn.name || "(anon)"; window.__raf.set(k, (window.__raf.get(k) ?? 0) + 1); return fn(t); });
});
await s.goto();
await page.waitForSelector("[data-layered-overview]", { state: "attached", timeout: 120000 });
await sleep(6000);
const skip = page.getByRole("button", { name: /Überspringen/u });
if (await skip.count()) { await skip.first().click().catch(() => {}); await sleep(800); }
const read = () => page.evaluate(() => { const r = Object.fromEntries([...window.__raf].sort((a, b) => b[1] - a[1]).slice(0, 8)); window.__raf.clear(); return r; });
await read();
await sleep(4000);
console.log("idle 4s:", JSON.stringify(await read()));
const vp = page.viewportSize();
for (let r = 0; r < 2; r++) for (let i = 0; i <= 40; i++) { await page.mouse.move(vp.width * (0.1 + 0.8 * i / 40), vp.height / 2); await sleep(8); }
console.log("sweep:", JSON.stringify(await read()));
await s.browser.close();
