/** 🎨️ Samples the inline style rewrites of the elements the shared-border compositors watch during a cold load: which properties change on which element. Usage: node styles.mjs [profile] [origin] */
import { open, sleep } from "./lib.mjs";
const s = await open(process.argv[2] ?? "mobile", { origin: process.argv[3] ?? "http://127.0.0.1:6062" });
const { page } = s;
await page.addInitScript(() => {
  const c = (window.__c = {});
  const parse = (t) => Object.fromEntries((t ?? "").split(";").filter(Boolean).map((p) => { const i = p.indexOf(":"); return [p.slice(0, i).trim(), p.slice(i + 1).trim()]; }));
  document.addEventListener("DOMContentLoaded", () => new MutationObserver((rs) => {
    for (const r of rs) if (r.type === "attributes" && r.attributeName === "style") {
      const a = parse(r.oldValue), b = parse(r.target.getAttribute("style"));
      for (const k of new Set([...Object.keys(a), ...Object.keys(b)])) if (a[k] !== b[k]) { const t = r.target; const key = `${t.tagName}.${(t.getAttribute("class") ?? "").split(" ").slice(0, 2).join(".")} ${k}`; c[key] = (c[key] ?? 0) + 1; }
    }
  }).observe(document, { subtree: true, attributes: true, attributeOldValue: true, attributeFilter: ["style"] }));
});
await s.goto();
await page.waitForSelector("[data-layered-overview]", { state: "attached", timeout: 120000 });
await sleep(8000);
const c = await page.evaluate(() => window.__c);
console.log(JSON.stringify(Object.fromEntries(Object.entries(c).sort((a, b) => b[1] - a[1]).slice(0, 24)), null, 1));
await s.browser.close();
