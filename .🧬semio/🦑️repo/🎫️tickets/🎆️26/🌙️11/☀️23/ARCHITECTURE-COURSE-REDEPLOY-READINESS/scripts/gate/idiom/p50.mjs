import { launch } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
const b = await launch(); const c = await b.newContext({ viewport: { width: +process.argv[2], height: 900 } }); const p = await c.newPage();
await p.goto("http://127.0.0.1:6061/?show=peak#assignments"); await p.waitForTimeout(2500);
console.log(await p.evaluate(() => [...document.querySelectorAll(".course-card-status")].map(e => { const r = e.getBoundingClientRect(), q = e.parentElement.getBoundingClientRect(), c = getComputedStyle(e); return `${e.textContent} ${r.x.toFixed(1)}..${r.right.toFixed(1)} parent ${e.parentElement.className.slice(0,40)} ${q.x.toFixed(1)}..${q.right.toFixed(1)} pad ${c.paddingRight} disp ${c.display}`; }).join("\n")));
await b.close();
