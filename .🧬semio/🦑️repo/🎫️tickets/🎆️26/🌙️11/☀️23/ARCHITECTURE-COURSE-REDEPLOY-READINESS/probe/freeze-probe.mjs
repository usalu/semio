import { createRequire } from "node:module";
const require = createRequire(process.argv[2]);
const { chromium } = require("@playwright/test");
const b = await chromium.launch();
const ctx = await b.newContext({ viewport: { width: 1440, height: 900 } });
await ctx.addInitScript(() => { window.__ws = []; const W = window.WebSocket; window.WebSocket = class extends W { constructor(...a) { super(...a); const r = { url: String(a[0]), open: Math.round(performance.now()), msgs: 0, last: 0 }; window.__ws.push(r); this.addEventListener("message", () => { r.msgs++; r.last = Math.round(performance.now()); }); this.addEventListener("close", () => { r.closed = Math.round(performance.now()); }); } }; });
const p = await ctx.newPage();
await p.goto("http://127.0.0.1:6063/");
await p.locator('[data-slot="introduction-close"]').click();
await p.locator('[data-layered-card="learner"] [data-overview-card-action="primary"]').click();
await p.locator('input[type="radio"][value="anonymous"]').locator("xpath=ancestor::label[1]").click();
await p.locator('[data-overview-card-action="primary"]').last().click();
const st = () => p.evaluate(() => ({ footer: document.querySelector("[data-presence-footer] [data-presence-status]") !== null, t: Math.round(performance.now()), ws: window.__ws }));
await p.waitForTimeout(8000); console.log("before", await st());
await fetch("http://127.0.0.1:8794/proctor/pause", { method: "POST" });
for (const s of [15, 30, 45]) { await p.waitForTimeout(15000); console.log("frozen", s, await st()); }
await fetch("http://127.0.0.1:8794/proctor/resume", { method: "POST" });
await p.waitForTimeout(15000); console.log("resumed", await st());
await b.close();
