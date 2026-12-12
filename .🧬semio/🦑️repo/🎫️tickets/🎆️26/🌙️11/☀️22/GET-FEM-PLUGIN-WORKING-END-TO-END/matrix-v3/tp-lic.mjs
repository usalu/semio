import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = { ...APPS[process.env.LAT_APP ?? "2d"] };
const browser = await chromium.launch(); const x = new Ctx(app, browser, { out: "/tmp", shots: "/tmp" }); await x.init();
await x.context.route(/channel-adapter/, async route => {
  const r = await route.fetch(); let t = await r.text();
  t = t.replace(/const capture = decodeLocalInteractionCaptureJson\(bytes\);/, "(globalThis.__lic ??= []).push([performance.now(), new TextDecoder().decode(bytes)]); const capture = decodeLocalInteractionCaptureJson(bytes);");
  await route.fulfill({ response: r, body: t });
});
console.log("boot", await x.boot(200000)); await x.toSummary(); await x.page.waitForTimeout(1500); await x.panel("Artifact", true); await x.expandGroup("Nodes");
const row = await x.findRow(app.rows.node); await row.click(); await x.page.waitForTimeout(3000);
const l = await x.page.evaluate(() => (globalThis.__lic ?? []).map(([t, s]) => [Math.round(t), s.length, s]));
console.log(l.length, l.map(a => a[1]).join(","));
console.log(l.at(-1)?.[2].slice(0, 2500));
await browser.close();
