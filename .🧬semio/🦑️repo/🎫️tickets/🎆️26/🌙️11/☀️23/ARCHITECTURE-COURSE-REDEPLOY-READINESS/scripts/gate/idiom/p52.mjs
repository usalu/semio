import { launch, geometry, played, judged } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
import { audit } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/📐️audit.mjs";
const [w,h,quiz]=process.argv.slice(2);
const b = await launch();
const ctx = await b.newContext({ viewport:{width:768,height:1024}, locale:"de-DE", storageState: await played(b), hasTouch:+w<1024, isMobile:+w<500 });
await ctx.addInitScript(([k])=>localStorage.setItem(k,"true"),[geometry.introducedKey]);
const p = await ctx.newPage(); p.setDefaultTimeout(20000);
await p.goto("http://127.0.0.1:6061/?show=everything#parametric-design",{waitUntil:"domcontentloaded"});
await p.waitForTimeout(3000);
await p.getByText(/^(Leicht|Easy)$/).first().click();
await p.getByRole("button",{name:/Starten|Start|Nochmal/}).first().click();
await p.waitForSelector('[data-card="run"]');
for (let t=1;t<=4;t++){ await p.waitForTimeout(1500);
 if (t>=2) { const r = await p.evaluate(audit, judged); console.log("task",t, r.double.join("\n")); 
  console.log(await p.evaluate(()=>{const R=e=>{const q=e.getBoundingClientRect();return `${q.x.toFixed(1)},${q.y.toFixed(1)}..${q.right.toFixed(1)},${q.bottom.toFixed(1)}`};return [...document.querySelectorAll(".course-bin, .course-button")].map(e=>e.tagName+"."+e.className.slice(0,40)+" "+R(e)+" "+(e.dataset.slot||"")).join("\n")})); }
 const nx=p.getByRole("button",{name:/Nächste Aufgabe|Next task/}).first(); if(!(await nx.count())||await nx.isDisabled())break; await nx.click(); }
await b.close();
