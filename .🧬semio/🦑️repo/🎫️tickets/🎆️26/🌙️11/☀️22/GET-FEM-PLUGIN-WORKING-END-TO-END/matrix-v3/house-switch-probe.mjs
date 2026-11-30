import { chromium } from "playwright";
import { mkdirSync, writeFileSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const out = process.argv[2]; const cap = Number(process.argv[3] ?? 240000); const first = process.argv[4] ?? "House"; mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS["3d"], browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(240000);
const T0 = Date.now(); const note = s => console.log(`${((Date.now() - T0) / 1000).toFixed(1)}s ${s}`);
await x.solved(240000); note(`base "${await x.caption()}" counts ${JSON.stringify(await x.counts())}`);
await sleep(5000); let stop = false;
const poll = (async () => { while (!stop) { await sleep(10000); note(`poll cap="${await x.caption().catch(() => "?")}"`); writeFileSync(`${out}/console.json`, JSON.stringify(x.logs.map(l => `${((l.t - T0) / 1000).toFixed(1)} ${l.type} ${l.text}`), null, 1)); } })();
if (process.env.EDITS) { await x.panel("Artifact", true); const r = await x.runAction("addNodalLoad", { "nodeId|node": await x.refId("Nodes", 1), "dof|direction": "Tx", "value|force|magnitude": 1234 }, { verify: { pre: async () => 0, post: async () => { await sleep(6000); return true; } }, timeout: 120000 }); note(`edit: ${r.observed}`); await sleep(8000); note(`solved after ${await x.solved(60000)} ms`); }
const c0 = JSON.stringify(await x.counts());
for (const id of first.split(",")) {
  const t = Date.now();
  const r = await x.runAction("setActiveExample", { "example|exampleId|id": id }, { verify: { pre: async () => 0, post: async () => JSON.stringify(await x.counts()) !== (id === "Demo" ? "" : c0) }, timeout: cap });
  note(`${id}: ${r.observed} total ${Date.now() - t} ms`); await sleep(8000); note(`solved after ${await x.solved(60000)} ms`);
}
stop = true; await poll;
writeFileSync(`${out}/console.json`, JSON.stringify(x.logs.filter(l => l.type !== "debug"), null, 1));
note(`logs ${x.logs.length}`);
await browser.close();
