/** 🧭️ Names what schedules the shared-border commit during a cold load: counts the call stacks (top frames) that request a `commit` animation frame. Usage: node why.mjs [profile] [origin] */
import { open, sleep } from "./lib.mjs";
const s = await open(process.argv[2] ?? "mobile", { origin: process.argv[3] ?? "http://127.0.0.1:6062" });
const { page } = s;
await page.addInitScript(() => {
  window.__w = {};
  const orig = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = (fn) => { if (fn.name === "commit") { const st = new Error().stack.split("\n").slice(2, 6).map((l) => l.trim().replace(/\(?https?:\/\/[^/]+\/assets\//, "(").replace(/\)$/, "")).join(" < "); window.__w[st] = (window.__w[st] ?? 0) + 1; } return orig(fn); };
});
await s.goto();
await page.waitForSelector("[data-layered-overview]", { state: "attached", timeout: 120000 });
await sleep(8000);
console.log(JSON.stringify(Object.fromEntries(Object.entries(await page.evaluate(() => window.__w)).sort((a, b) => b[1] - a[1]).slice(0, 12)), null, 1));
await s.browser.close();
