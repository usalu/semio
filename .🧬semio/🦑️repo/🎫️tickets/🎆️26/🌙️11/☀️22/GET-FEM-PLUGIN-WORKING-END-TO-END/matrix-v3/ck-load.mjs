import { chromium } from "playwright";
const b = await chromium.launch(); const p = await b.newPage(); const errs = [];
p.on("pageerror", e => errs.push(String(e).slice(0, 200)));
await p.goto(process.argv[2], { waitUntil: "load", timeout: 60000 }); await p.waitForTimeout(15000);
console.log("PAGEERRORS", JSON.stringify(errs)); await b.close();
