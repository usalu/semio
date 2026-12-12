import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = { ...APPS[process.env.LAT_APP ?? "2d"] };
const browser = await chromium.launch(); const x = new Ctx(app, browser, { out: "/tmp", shots: "/tmp" }); await x.init();
try { await x.boot(100000); const mark = x.mark(); await x.btn("Viewer").first().click(); await x.until(async () => (await x.isPressed("Viewer")) === true, 20000, 50); console.log("pressed:", await x.isPressed("Viewer"));
  for (const l of x.logs.slice(mark)) if (!/g3d-probe|\[TRACE\]|typed-operation slots/.test(l.text)) console.log(l.type, l.text.slice(0, 400)); }
catch (e) { console.log("ERR", String(e).slice(0, 300)); for (const l of x.logs) if (/panic|error/.test(l.type + l.text) && !/g3d-probe/.test(l.text)) console.log(l.type, l.text.slice(0, 300)); } finally { await browser.close(); }
