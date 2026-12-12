import { chromium } from "playwright";
const url = process.argv[2] ?? "http://127.0.0.1:6087/";
const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: 1600, height: 1000 } });
const seen = []; p.on("console", m => { if (/error|warn/.test(m.type())) seen.push(`${m.type()} ${m.text().slice(0, 240)}`); }); p.on("pageerror", e => seen.push("pageerror " + String(e.message).slice(0, 240)));
p.on("requestfailed", r => seen.push("requestfailed " + r.url().slice(0, 160) + " " + r.failure()?.errorText));
await p.goto(url); await p.waitForTimeout(Number(process.argv[3] ?? 40000));
console.log("text:", (await p.evaluate(() => document.body.innerText)).slice(0, 300).replace(/\s+/g, " "));
console.log(seen.slice(0, 25).join("\n")); await b.close();
