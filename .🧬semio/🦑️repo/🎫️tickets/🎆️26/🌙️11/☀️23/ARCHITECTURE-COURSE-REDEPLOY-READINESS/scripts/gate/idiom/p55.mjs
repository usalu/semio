import { launch } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
const b = await launch(); const c = await b.newContext({ viewport: { width: 1440, height: 900 } }); const p = await c.newPage();
p.on("requestfailed", (r) => console.log("FAILED", r.url().slice(-90), r.failure()?.errorText));
p.on("response", (r) => { if (r.status() >= 400) console.log("HTTP", r.status(), r.url().slice(-90)); });
p.on("console", (m) => { if (m.type() === "error") console.log("ERR", m.text().slice(0, 200)); });
await p.goto("http://127.0.0.1:6061/", { waitUntil: "domcontentloaded" }); await p.waitForTimeout(12000);
console.log(await p.locator('[data-slot="introduction-coachmark"]').count());
await b.close();
