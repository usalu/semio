import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = { ...APPS[process.env.LAT_APP ?? "2d"] };
const browser = await chromium.launch(); const x = new Ctx(app, browser, { out: "/tmp", shots: "/tmp" }); await x.init();
try { await x.boot(100000); const mark = x.mark(); const dl = x.page.waitForEvent("download", { timeout: 30000 }).catch(() => null); const r = await x.runAction("exportDocument", {}); console.log("run", JSON.stringify(r).slice(0, 300)); console.log("download", !!(await dl));
  for (const l of x.logs.slice(mark)) if (!/g3d-probe|\[TRACE\]|typed-operation slots/.test(l.text)) console.log(l.type, l.text.slice(0, 400)); }
catch (e) { console.log("ERR", String(e).slice(0, 300)); } finally { await browser.close(); }
