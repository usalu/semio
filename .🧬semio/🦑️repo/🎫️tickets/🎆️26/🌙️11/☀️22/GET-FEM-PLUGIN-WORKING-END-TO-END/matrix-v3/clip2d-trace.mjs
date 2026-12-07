/** 🔬️ Traces the shell input funnel for Copy then Paste through the Command panel: logs the dispatched action, args and the retained fragment (page-local route patch, no repo file touched). Usage: node clip2d-trace.mjs <2d|3d> <out> */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const a = APPS[process.argv[2]]; const out = process.argv[3]; mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(a, browser, { out, shots: `${out}/shots` }); await x.init();
await x.context.route(/input-funnel/, async route => {
  const r = await route.fetch(); let t = await r.text();
  const needle = "const action = clipboard ? pasteActionWithRetainedFragment(addressed, clipboardFragmentRef.current, systemText) : addressed;";
  if (t.includes(needle)) t = t.replace(needle, `${needle} console.info("CLIPTRACE " + JSON.stringify({ clipboard, act: addressed.action, addrIn: addressed.commandAddress, argsIn: addressed.args, hasRef: clipboardFragmentRef.current !== undefined, sys: systemText, argsOut: action.args, addrOut: action.commandAddress }).slice(0, 1500));`);
  await route.fulfill({ response: r, body: t });
});
await x.boot(300000); await x.solved(300000);
await x.selectRow(a.rows.element, { group: "Elements" }); const e0 = await x.groupCount("Elements");
const c = await x.runAction("copy", {}); console.log("copy", c.observed);
const p = await x.runAction("paste", {}, { verify: { pre: async () => 0, post: async () => (await x.groupCount("Elements")) === e0 + 1 }, timeout: 25000 }); console.log("paste", p.observed, "elements", e0, await x.groupCount("Elements"));
console.log(x.logs.filter(l => /^CLIPTRACE|refused|clipboard\./.test(l.text)).map(l => `${l.type} ${l.text.slice(0, 1500)}`).join("\n"));
await browser.close();
