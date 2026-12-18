/** 🔎️ Counts what can wake the shared-border compositor during a cold load: scroll and transition events, mutation records by kind, and frames in which the compositor ran. Usage: node triggers.mjs [profile] [origin] */
import { open, sleep } from "./lib.mjs";
const s = await open(process.argv[2] ?? "mobile", { origin: process.argv[3] ?? "http://127.0.0.1:6062" });
const { page } = s;
await page.addInitScript(() => {
  const c = (window.__c = {});
  const add = (k) => (c[k] = (c[k] ?? 0) + 1);
  for (const t of ["scroll", "transitionrun", "transitionend", "resize"]) addEventListener(t, (e) => add(`${t}:${e.target?.nodeType === 1 ? e.target.tagName + "." + [...e.target.classList].slice(0, 2).join(".") : "doc"}`), true);
  document.addEventListener("DOMContentLoaded", () => new MutationObserver((rs) => { for (const r of rs) add(r.type === "attributes" ? `attr:${r.attributeName}` : "childList"); }).observe(document, { subtree: true, childList: true, attributes: true }));
});
await s.goto();
await page.waitForSelector("[data-layered-overview]", { state: "attached", timeout: 120000 });
await sleep(8000);
const c = await page.evaluate(() => window.__c);
console.log(JSON.stringify(Object.fromEntries(Object.entries(c).sort((a, b) => b[1] - a[1]).slice(0, 25)), null, 1));
await s.browser.close();
