/** 🩺️ Boots 3D, applies the route rewrites in argv[2], runs Commit Checkpoint and prints every log line matching argv[3]. */
import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const browser = await chromium.launch();
const x = new Ctx(APPS["3d"], browser, { out: "C:/t/ckp/", shots: "C:/t/ckp/" });
await x.init();
const rules = JSON.parse(process.argv[2] ?? "[]");
for (const sub of new Set(rules.map(r => r[0]))) await x.page.route(u => u.href.includes(sub), async route => {
  const h = { ...route.request().headers() }; delete h["if-none-match"]; delete h["if-modified-since"];
  const res = await route.fetch({ headers: h }); let body = await res.text();
  for (const [s, from, to] of rules) if (s === sub) { if (from !== "^") console.log("rewrite", from.slice(0, 30), body.split(from).length - 1); body = from === "^" ? to + body : body.split(from).join(to); }
  await route.fulfill({ response: res, body });
});
await x.boot(240000);
const mark = x.logs.length;
if (process.env.EDIT) { const g0 = await x.groupCount("Nodes"); console.log("addNode", JSON.stringify(await x.runAction("addNode", { x: 3.5, y: 3.5, z: 0 }, { verify: { pre: async () => g0, post: async p => (await x.groupCount("Nodes")) === p + 1 } })).slice(0, 200)); }
console.log("committing");
const r = await x.runAction("commitCheckpoint", {}, { verify: { pre: async () => 0, post: async () => false }, timeout: 12000 });
console.log(JSON.stringify(r).slice(0, 300));
await x.panel("History", true); await sleep(2000); console.log(JSON.stringify(await x.page.evaluate(() => { const r = document.querySelector('[id="panel:framework.panel.history/framework.history.checkoutCheckpoint"]'); const h = document.querySelector('[id^="panel:framework.panel.history"]')?.closest('[role=region],[id]'); return { row: r && { aria: r.getAttribute("aria-disabled"), dis: r.disabled, txt: r.textContent.trim().slice(0, 60) }, alerts: [...document.querySelectorAll("[role=alert],[role=status]")].map(e => e.textContent.trim()).filter(Boolean), hist: [...document.querySelectorAll('[id*="framework.history"]')].map(e => e.id.split("/").pop() + "|" + (e.getAttribute("aria-disabled") ?? "") + "|" + e.textContent.trim().slice(0, 40)).slice(0, 30) }; }), null, 1)); const re = new RegExp(process.argv[3] ?? "DETAIL");
console.log(x.logs.slice(mark).filter(l => re.test(l.text)).map(l => l.text.slice(0, 700)).join("\n"));
await browser.close();
