import { launch, geometry, played, judged } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
import { audit } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/📐️audit.mjs";
const [w,h]=process.argv.slice(2);
const b = await launch();
const st = await played(b);
for (let i=0;i<4;i++){
const ctx = await b.newContext({ viewport:{width:+w,height:+h}, locale:"de-DE", storageState: st, hasTouch:+w<1024, isMobile:+w<500 });
await ctx.addInitScript(([k])=>localStorage.setItem(k,"true"),[geometry.introducedKey]);
const p = await ctx.newPage();
await p.goto("http://127.0.0.1:6061/#prefs",{waitUntil:"domcontentloaded"});
await p.waitForTimeout(5000+i*2000);
const r = await p.evaluate(audit, judged);
console.log(i, r.float.join(" | ").slice(0,200), await p.evaluate(()=>{const c=document.querySelector("[data-slot=course-settings-content]");const bd=c.parentElement;const gs=[...c.children];return "content b"+c.getBoundingClientRect().bottom.toFixed(1)+" body b"+bd.getBoundingClientRect().bottom.toFixed(1)+" kids "+gs.map(g=>g.tagName+"."+String(g.getAttribute("class")).slice(0,20)+" b"+g.getBoundingClientRect().bottom.toFixed(1)).join(";")+" bodydisp "+getComputedStyle(bd).display}));
await ctx.close();
}
await b.close();
