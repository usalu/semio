/** 🔎️ Counts the mutation records the shared-border compositors receive during a cold load by kind, attribute and target, plus resize-observer entries. Usage: node triggers2.mjs [profile] [origin] */
import { open, sleep } from "./lib.mjs";
const s = await open(process.argv[2] ?? "mobile", { origin: process.argv[3] ?? "http://127.0.0.1:6062" });
const { page } = s;
await page.addInitScript(() => {
  const c = (window.__c = {});
  const add = (k) => (c[k] = (c[k] ?? 0) + 1);
  const Native = window.MutationObserver;
  window.MutationObserver = class extends Native {
    constructor(cb) {
      let ours = false;
      super((records, obs) => { if (ours) for (const r of records) { const t = r.target; add(`${r.type}:${r.attributeName ?? ""}:${t.tagName}.${(t.getAttribute?.("class") ?? "").split(" ").slice(0, 2).join(".")}`); } return cb(records, obs); });
      this.mark = () => { ours = true; };
    }
    observe(node, opts) { if (node.hasAttribute?.("data-shared-border-root")) this.mark(); return super.observe(node, opts); }
  };
  const NativeRO = window.ResizeObserver;
  window.ResizeObserver = class extends NativeRO {
    constructor(cb) { super((entries, o) => { for (const e of entries) add(`resize:${e.target.tagName}.${(e.target.getAttribute("class") ?? "").split(" ").slice(0, 2).join(".")}`); return cb(entries, o); }); }
  };
});
await s.goto();
await page.waitForSelector("[data-layered-overview]", { state: "attached", timeout: 120000 });
await sleep(8000);
const c = await page.evaluate(() => window.__c);
console.log(JSON.stringify(Object.fromEntries(Object.entries(c).sort((a, b) => b[1] - a[1]).slice(0, 30)), null, 1));
await s.browser.close();
