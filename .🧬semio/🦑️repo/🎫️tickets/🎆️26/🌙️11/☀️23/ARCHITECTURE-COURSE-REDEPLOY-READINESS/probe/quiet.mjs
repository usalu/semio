import { createRequire } from "node:module";
const require = createRequire(process.argv[2]);
const { chromium } = require("@playwright/test");
const brief = process.argv[3] === "brief";
const b = await chromium.launch();
const p = await (await b.newContext({ viewport: { width: 1280, height: 800 }, locale: "en-GB" })).newPage();
const t0 = Date.now(); const at = () => ((Date.now() - t0) / 1000).toFixed(1);
p.on("websocket", (ws) => { console.log(at(), "WS open", ws.url()); ws.on("framereceived", (f) => console.log(at(), "WS frame", String(f.payload).slice(0, 40))); ws.on("close", () => console.log(at(), "WS close", ws.url())); });
await p.goto("http://127.0.0.1:6063/"); await p.waitForTimeout(2500);
await p.locator("button[lang=en]").click(); await p.waitForTimeout(300);
await p.getByRole("button", { name: /skip/i }).click().catch(() => {}); await p.waitForTimeout(500);
await p.getByRole("radio", { name: /^Anonym/ }).click();
await p.getByRole("button", { name: "Continue" }).click();
await p.getByRole("dialog").getByRole("button", { name: "Sign in" }).click(); await p.waitForTimeout(1500);
const control = (a) => fetch(`http://127.0.0.1:8794/proctor/${a}`, { method: "POST" }).then((r) => r.status);
const footer = () => p.evaluate(() => document.querySelector("[data-presence-footer] [data-presence-status]") !== null);
console.log(at(), "footer", await footer());
if (brief) { console.log(at(), "pause", await control("pause")); await p.waitForTimeout(1000); console.log(at(), "resume", await control("resume")); await p.waitForTimeout(6000); console.log(at(), "footer", await footer()); }
for (let i = 0; i < 6; i++) { await p.waitForTimeout(10000); console.log(at(), "footer", await footer()); }
await b.close(); process.exit(0);
for (let i = 0; i < 20; i++) { await p.waitForTimeout(2500); console.log(at(), "footer", await footer()); if (!(await footer())) break; }
console.log(at(), "resume", await control("resume"));
await p.waitForTimeout(8000); console.log(at(), "footer", await footer());
await b.close();
