import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const sleep = ms => new Promise(r => setTimeout(r, ms));
const browser = await chromium.launch({ headless: true });
let failed = false;
for (const key of ["3d", "2d"]) {
  const app = APPS[key], x = new Ctx(app, browser, { shots: "../🗑️generated/ws30/shots" });
  try {
    await x.init(); await x.boot(200000); await x.openWorkbench().catch(() => {});
    const out = [];
    if (key === "3d") {
      const attr = () => x.page.evaluate(() => document.querySelector(".semio-world-3d-host")?.getAttribute("data-hover-paint-id"));
      for (const [px, py] of [[500, 655], [390, 450], [568, 464]]) { await x.page.mouse.move(px - 20, py - 20); await x.page.mouse.move(px, py, { steps: 4 }); await sleep(1500); out.push(await attr()); }
      const ok = out.some(Boolean);
      console.log("3d fresh hover paint ids", JSON.stringify(out), ok ? "PASS" : "FAIL"); failed ||= !ok;
    } else {
      await x.toSummary(); await x.hover(...app.empty, 800); const h0 = await x.hash();
      for (const spot of [app.nodeA.at, app.nodeB.at, app.nodeC.at]) { await x.page.mouse.move(...spot); await sleep(1200); out.push((await x.hash()) !== h0); await x.page.mouse.move(...app.empty); await sleep(800); }
      const ok = out.some(Boolean);
      console.log("2d fresh hover canvas changed", JSON.stringify(out), ok ? "PASS" : "FAIL"); failed ||= !ok;
    }
  } finally { await x.context?.close().catch(() => {}); }
}
await browser.close(); process.exit(failed ? 1 : 0);
