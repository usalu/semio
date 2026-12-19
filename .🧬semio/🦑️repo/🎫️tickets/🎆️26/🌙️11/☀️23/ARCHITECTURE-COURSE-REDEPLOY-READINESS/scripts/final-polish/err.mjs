import { launch } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
const b = await launch(); const p = await b.newPage();
p.on("console", (m) => console.log("console", m.type(), m.text().slice(0, 300)));
p.on("pageerror", (e) => console.log("pageerror", String(e).slice(0, 400)));
p.on("requestfailed", (r) => console.log("reqfail", r.url().slice(0, 120)));
await p.goto("http://127.0.0.1:6061/", { waitUntil: "domcontentloaded" });
await p.waitForTimeout(8000);
console.log(await p.evaluate(() => document.body.innerText.slice(0, 300)));
await b.close();
