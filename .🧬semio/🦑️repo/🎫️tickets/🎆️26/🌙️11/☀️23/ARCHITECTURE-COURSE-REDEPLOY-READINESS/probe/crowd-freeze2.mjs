import { createRequire } from "node:module";
const require = createRequire(process.argv[2]);
const { chromium } = require("@playwright/test");
const N = Number(process.argv[3] ?? 10);
const b = await chromium.launch();
const control = (a) => fetch(`http://127.0.0.1:8794/proctor/${a}`, { method: "POST" }).then((r) => r.status);
const pages = await Promise.all(Array.from({ length: N }, async (_, i) => {
  const p = await (await b.newContext({ viewport: { width: 1280, height: 800 }, locale: "en-GB" })).newPage();
  await p.goto("http://127.0.0.1:6063/"); await p.waitForTimeout(2500 + i * 100);
  await p.locator("button[lang=en]").click().catch(() => {}); await p.waitForTimeout(300);
  await p.getByRole("button", { name: /skip/i }).click().catch(() => {}); await p.waitForTimeout(500);
  await p.getByRole("radio", { name: /^Anonym/ }).click();
  await p.getByRole("button", { name: "Continue" }).click();
  await p.getByRole("dialog").getByRole("button", { name: "Sign in" }).click();
  return p;
}));
const footer = (p) => p.evaluate(() => document.querySelector("[data-presence-footer] [data-presence-status]") !== null).catch(() => "err");
await new Promise((r) => setTimeout(r, 4000));
console.log("joined", (await Promise.all(pages.map(footer))).filter((x) => x === true).length, "of", N);
if (process.argv[4] === "brief") { await control("pause"); await new Promise((r) => setTimeout(r, 1000)); await control("resume"); await new Promise((r) => setTimeout(r, 6000)); console.log("after brief", (await Promise.all(pages.map(footer))).filter((x) => x === true).length); }
const t0 = Date.now(); await control("pause"); const dropped = new Array(N).fill(null);
while (Date.now() - t0 < 50000) {
  const seen = await Promise.all(pages.map(footer));
  seen.forEach((s, i) => { if (s === false && dropped[i] === null) dropped[i] = Math.round((Date.now() - t0) / 1000); });
  await new Promise((r) => setTimeout(r, 1000));
}
console.log("dropped at (s):", JSON.stringify(dropped));
await control("resume"); await b.close();
