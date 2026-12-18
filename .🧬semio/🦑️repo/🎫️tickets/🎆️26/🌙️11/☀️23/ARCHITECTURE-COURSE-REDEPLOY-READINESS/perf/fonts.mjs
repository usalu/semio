/** 🔤️ Lists the elements whose text is drawn with a fallback face (not the Anta or Share Tech families), the text they hold and the characters no face covers. Usage: node fonts.mjs [origin] */
import { open, sleep } from "./lib.mjs";
const s = await open("desktop", { origin: process.argv[2] ?? "http://127.0.0.1:6062", network: false, cpu: 1 });
const { page, cdp } = s;
await s.goto();
await page.waitForSelector("[data-layered-overview]", { state: "attached", timeout: 60000 });
await sleep(8000);
await cdp.send("DOM.enable"); await cdp.send("CSS.enable");
const { root } = await cdp.send("DOM.getDocument", { depth: 0 });
const { nodeIds } = await cdp.send("DOM.querySelectorAll", { nodeId: root.nodeId, selector: "body *" });
const found = new Map();
for (const nodeId of nodeIds) {
  const { fonts } = await cdp.send("CSS.getPlatformFontsForNode", { nodeId }).catch(() => ({ fonts: [] }));
  for (const f of fonts) if (!/^(Anta|Share Tech)/u.test(f.familyName) || f.isCustomFont === false) {
    const { outerHTML } = await cdp.send("DOM.getOuterHTML", { nodeId });
    const k = `${f.familyName} custom=${f.isCustomFont}`;
    const list = found.get(k) ?? []; if (list.length < 6) list.push(`[${f.glyphCount}] ${outerHTML.replace(/\s+/g, " ").slice(0, 160)}`); found.set(k, list);
  }
}
for (const [k, v] of found) console.log(k + "\n  " + v.join("\n  "));
console.log("fonts loaded:", JSON.stringify(await page.evaluate(() => [...document.fonts].filter((f) => f.status === "loaded").map((f) => f.family))));
await s.browser.close();
