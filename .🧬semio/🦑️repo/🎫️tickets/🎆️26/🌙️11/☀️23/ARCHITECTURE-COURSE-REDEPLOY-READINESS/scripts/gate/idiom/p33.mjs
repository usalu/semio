import { launch, geometry, played } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
const [w,h,hash]=process.argv.slice(2);
const b = await launch();
const ctx = await b.newContext({ viewport:{width:+w,height:+h}, locale:"de-DE", storageState: await played(b), hasTouch:+w<1024, isMobile:+w<500 });
await ctx.addInitScript(([k])=>localStorage.setItem(k,"true"),[geometry.introducedKey]);
const p = await ctx.newPage();
await p.goto("http://127.0.0.1:6061/?show=everything#"+hash,{waitUntil:"domcontentloaded"});
await p.waitForTimeout(6000);
console.log(await p.evaluate(()=>{const R=e=>{const q=e.getBoundingClientRect();return `${q.x.toFixed(1)},${q.y.toFixed(1)} ${q.width.toFixed(1)}x${q.height.toFixed(1)} b${q.bottom.toFixed(1)}`};const out=[];
for(const e of document.querySelectorAll(".course-updated")){const cs=getComputedStyle(e);out.push("PAD "+cs.paddingLeft+" "+e.className);out.push("== "+e.tagName+" "+R(e));for(let a=e.parentElement,i=0;a&&i<5;a=a.parentElement,i++)out.push("  "+a.tagName+"."+[...a.classList].slice(0,3).join(".")+"["+(a.dataset.slot||"")+"] "+R(a))}
for(const e of document.querySelectorAll(".course-button[data-slot=button-group]")){out.push("BG "+R(e))}
return out.slice(0,24).join("\n")}));
await b.close();
