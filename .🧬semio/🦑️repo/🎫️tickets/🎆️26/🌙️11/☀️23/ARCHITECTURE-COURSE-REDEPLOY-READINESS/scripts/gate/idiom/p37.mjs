import { launch, geometry, played, judged } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
import { audit } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/📐️audit.mjs";
const [quiz,skip]=process.argv.slice(2);
const b = await launch();
const ctx = await b.newContext({ viewport:{width:1440,height:900}, locale:"de-DE", storageState: await played(b) });
await ctx.addInitScript(([k])=>localStorage.setItem(k,"true"),[geometry.introducedKey]);
const p = await ctx.newPage(); p.setDefaultTimeout(20000);
await p.goto("http://127.0.0.1:6061/#"+quiz,{waitUntil:"domcontentloaded"});
await p.waitForTimeout(3000);
await p.getByText(/^(Leicht|Easy)$/).first().click();
await p.getByRole("button",{name:/Starten|Start|Nochmal/}).first().click();
await p.waitForSelector('[data-card="run"]');
for(let i=0;i<+skip;i++){ await p.waitForTimeout(1200); await p.getByRole("button",{name:/Nächste Aufgabe/}).first().click(); }
await p.waitForTimeout(3000);
const r = await p.evaluate(audit, judged);
console.log(r.double.join("\n"));
console.log(await p.evaluate(()=>{const R=e=>{const q=e.getBoundingClientRect();return `${q.x.toFixed(1)},${q.y.toFixed(1)} ${q.width.toFixed(1)}x${q.height.toFixed(1)} b${q.bottom.toFixed(1)}`};const trs=[...document.querySelectorAll(".course-run tr")];const t=trs[trs.length-1];const out=[];out.push("last tr "+R(t)+" lastchild "+(t===t.parentElement.lastElementChild)+" parent "+t.parentElement.tagName);for(let a=t.parentElement,i=0;a&&i<9;a=a.parentElement,i++){const s=getComputedStyle(a);out.push(a.tagName+"."+String(a.getAttribute("class")).slice(0,40)+"["+(a.dataset.slot||"")+"] "+R(a)+" ov "+s.overflowY+" pb "+s.paddingBottom+" mb "+s.marginBottom)}return out.join("\n")}));
await b.close();
