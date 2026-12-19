import { launch, geometry } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
const [w,h,hash,sel,mode]=process.argv.slice(2);
const b = await launch();
const ctx = await b.newContext({ viewport:{width:+w,height:+h}, locale:"de-DE", hasTouch:+w<1024, isMobile:+w<500 });
await ctx.addInitScript(([k])=>localStorage.setItem(k,"true"),[geometry.introducedKey]);
const p = await ctx.newPage();
await p.goto("http://127.0.0.1:6061/"+(mode||"")+"#"+hash,{waitUntil:"domcontentloaded"});
await p.waitForTimeout(5000);
console.log(await p.evaluate((sel)=>{const R=e=>{const q=e.getBoundingClientRect();return `${q.x.toFixed(1)},${q.y.toFixed(1)} ${q.width.toFixed(1)}x${q.height.toFixed(1)} b${q.bottom.toFixed(1)} r${q.right.toFixed(1)}`};const out=[];
for(const e of [...document.querySelectorAll(sel)].slice(-1)){out.push("== "+R(e));for(let a=e.parentElement,i=0;a&&i<4;a=a.parentElement,i++){const s=getComputedStyle(a);out.push("  "+a.tagName+"."+[...a.classList].slice(-1).join(".")+"["+(a.dataset.slot||"")+"] "+R(a)+" disp "+s.display+" ai "+s.alignItems)}}
return out.join("\n")},sel));
await b.close();
