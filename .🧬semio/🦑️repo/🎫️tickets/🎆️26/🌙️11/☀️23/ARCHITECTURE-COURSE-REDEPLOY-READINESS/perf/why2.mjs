/** 🧭️ Names the mutation records that make a shared-border compositor schedule a commit: after each observer callback that left the root pending, tallies the kinds of its records. Usage: node why2.mjs [profile] [origin] */
import { open, sleep } from "./lib.mjs";
const s = await open(process.argv[2] ?? "mobile", { origin: process.argv[3] ?? "http://127.0.0.1:6062" });
const { page } = s;
await page.addInitScript(() => {
  const c = (window.__c = {});
  const add = (k) => (c[k] = (c[k] ?? 0) + 1);
  const Native = window.MutationObserver;
  window.MutationObserver = class extends Native {
    constructor(cb) {
      let root = null;
      super((records, obs) => {
        const before = root?.hasAttribute("data-shared-border-pending");
        const result = cb(records, obs);
        if (root && !before && root.hasAttribute("data-shared-border-pending")) for (const r of records) { const t = r.target; add(`${r.type}:${r.attributeName ?? ""}:${t.tagName}.${(t.getAttribute?.("class") ?? "").split(" ").slice(0, 2).join(".")}${r.attributeName === "style" ? " " + (r.oldValue ?? "").slice(0, 0) : ""}`); }
        return result;
      });
      this.setRoot = (n) => { root = n; };
    }
    observe(node, opts) { if (node.hasAttribute?.("data-shared-border-root")) this.setRoot(node); return super.observe(node, opts); }
  };
});
await s.goto();
await page.waitForSelector("[data-layered-overview]", { state: "attached", timeout: 120000 });
await sleep(8000);
console.log(JSON.stringify(Object.fromEntries(Object.entries(await page.evaluate(() => window.__c)).sort((a, b) => b[1] - a[1]).slice(0, 25)), null, 1));
await s.browser.close();
