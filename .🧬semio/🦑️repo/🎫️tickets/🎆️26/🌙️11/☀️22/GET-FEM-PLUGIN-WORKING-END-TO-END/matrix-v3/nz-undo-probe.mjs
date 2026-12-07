import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const out = process.argv[2]; mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const a = APPS["2d"]; const x = new Ctx(a, browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(420000);
const T = Date.now(); const lap = (m) => console.log(`${((Date.now() - T) / 1000).toFixed(1)}s ${m}`);
await x.toSummary(); lap("summary"); const g = await x.groupCount("Nodes"); lap(`nodes ${g}`);
for (const [id, args, want] of [["addNode", { x: 1.5, y: 1.5, z: 0 }, g + 1], ["undo", {}, g], ["redo", {}, g + 1]]) {
  const r = await x.runAction(id, args, { verify: { pre: async () => 0, post: async () => (await x.groupCount("Nodes")) === want } });
  lap(`${id} ${JSON.stringify(r)}`);
}
await x.shot("end"); await browser.close();
