import { chromium } from "./lib.mjs";
const b = await chromium.launch({ channel: "chromium" });
b.on("disconnected", () => console.log("browser disconnected"));
const p = await (await b.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
p.on("crash", () => console.log("CRASH")); p.on("console", m => console.log(m.type() + ": " + m.text().slice(0, 300))); p.on("pageerror", e => console.log("PE " + String(e).slice(0, 400)));
await p.goto("http://127.0.0.1:6061/", { waitUntil: "commit" }).catch(e=>console.log("goto",String(e).slice(0,100))); await p.waitForTimeout(8000).catch(e=>console.log("wait",String(e).slice(0,80)));
console.log((await p.evaluate(() => document.body.innerText).catch(e=>"ERR")).slice(0, 300));
await b.close().catch(()=>{});
