import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = APPS["2d"];
const browser = await chromium.launch({ headless: true });
const x = new Ctx(app, browser, { out: "inspect-probe", shots: "inspect-probe" }); await x.init(); await x.boot(300000);
const a = app;
await x.page.evaluate(() => { window.__lag = 0; let t = performance.now(); setInterval(() => { const n = performance.now(); window.__lag = Math.max(window.__lag, n - t - 200); t = n; }, 200); });
const ends = (process.argv[2] ?? "n1,n1").split(","); for (const [i, f] of ["Start", "End"].entries()) console.log(f, JSON.stringify(await x.editField(a.rows.element, f, { keys: ["element." + f.toLowerCase()], value: ends[i], group: "Elements" })).slice(0, 160));
const t0 = Date.now();
await x.expandGroup("Materials"); const row = await x.findRow(a.rows.material); await row.scrollIntoViewIfNeeded(); await row.click({ timeout: 8000 });
for (let i = 0; i < 4; i++) { await x.page.waitForTimeout(3000); console.log(i, Date.now() - t0, "lag", await x.page.evaluate(() => { const l = window.__lag; window.__lag = 0; return Math.round(l); }), (await x.insp()).slice(0, 40), ""); }
const r3 = await x.findRow(/^e3/); await r3.click({ timeout: 8000 }); for (let i = 0; i < 4; i++) { await x.page.waitForTimeout(3000); console.log("e3", i, (await x.insp()).slice(0, 40)); }
const rr = await x.findRow(/^r1/); if (rr) { await rr.click({ timeout: 8000 }); for (let i = 0; i < 3; i++) { await x.page.waitForTimeout(3000); console.log("r1", i, (await x.insp()).slice(0, 40)); } }
console.log((x.logs ?? []).filter(l => !/vite|HMR/i.test(l.text)).slice(-25).map(l => l.type + " " + l.text.slice(0, 220)).join(String.fromCharCode(10)));
await browser.close();
