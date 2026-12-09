/** 🧪️ Boots 2D with an optional in-flight rewrite of served modules: argv[2]=seconds, argv[3]=JSON array of [urlSubstring, from, to]. */
import { chromium } from "playwright";
import { fileURLToPath } from "node:url";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const out = fileURLToPath(new URL("../🗑️generated/route/", import.meta.url));
const browser = await chromium.launch();
const x = new Ctx(APPS[process.argv[4] ?? "2d"], browser, { out, shots: out });
await x.init(); if (process.env.DIAG) await x.page.addInitScript(() => { try { localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"); } catch {} }); const full = []; x.page.on("console", m => full.push(`${Date.now()} ${m.text()}`));
const rules = JSON.parse(process.argv[3] ?? "[]");
const subs = [...new Set(rules.map(r => r[0]))];
for (const sub of subs) {
  await x.page.route(u => u.href.includes(sub), async route => {
    const h = { ...route.request().headers() }; delete h["if-none-match"]; delete h["if-modified-since"];
    const res = await route.fetch({ headers: h }); let body = await res.text();
    for (const [s2, from, to] of rules) if (s2 === sub && from === "^") body = to + body; else if (s2 === sub) { const n = body.split(from).length - 1; if (n) console.log("rewrite", from.slice(0, 40), n); body = body.split(from).join(to); }
    await route.fulfill({ response: res, body });
  });
}
const t0 = Date.now();
await x.page.goto(x.app.url).catch(() => {});
for (let i = 0; i < Number(process.argv[2] ?? 20); i++) {
  await sleep(3000);
  const cap = await x.page.evaluate(() => [...document.querySelectorAll("*")].filter(e => e.children.length === 0 && /Pending|Residual|Converged/.test(e.textContent)).map(e => e.textContent.trim()).slice(0, 2)).catch(e => String(e));
  console.log(((Date.now() - t0) / 1000).toFixed(0) + "s", JSON.stringify(cap), "logs", x.logs.length);
  if (cap.some?.(c => /Converged/.test(c))) break;
}
console.log(x.logs.filter(l => l.text.includes(process.env.TAGF ?? "[jd]")).slice(-Number(process.env.JD_TAIL ?? 25)).map(l => (l.t - t0) + " " + l.text).join("\n"));
console.log("ALLTAIL"); console.log(x.logs.slice(-Number(process.env.ALL_TAIL ?? 0)).map(l => (l.t - t0) + " " + l.type + " " + l.text.slice(0, 400)).join(String.fromCharCode(10)));
if (process.env.FULLOUT) (await import('node:fs')).writeFileSync(process.env.FULLOUT, full.join(String.fromCharCode(10)));
await browser.close();
