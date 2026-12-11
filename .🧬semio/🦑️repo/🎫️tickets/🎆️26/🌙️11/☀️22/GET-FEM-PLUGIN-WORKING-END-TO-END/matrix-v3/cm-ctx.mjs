import { chromium } from "playwright";
const b = await chromium.launch({ headless: true }); const p = await b.newPage();
const hits = [];
p.on("response", async r => { try { const t = await r.text(); const m = t.match(/tutorialRecorderAvailable = useMemo[\s\S]{0,240}/); if (m) hits.push(t.split("\n").filter(l => /import\.meta\.env/.test(l)).slice(0, 6).join("\n") + "\n----" + m[0].slice(0, 120)); } catch {} });
await p.goto(process.argv[2]); await p.waitForTimeout(25000);
console.log(hits.length, hits[0]); await b.close();
