import { launch, geometry } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
const [w,h,hash,sel] = process.argv.slice(2);
const b = await launch();
const ctx = await b.newContext({ viewport:{width:+w,height:+h}, locale:"de-DE", colorScheme:"light" });
await ctx.addInitScript(([k])=>localStorage.setItem(k,"true"),[geometry.introducedKey]);
const p = await ctx.newPage();
await p.goto("http://127.0.0.1:6061/#"+hash,{waitUntil:"domcontentloaded"});
await p.waitForTimeout(4000);
console.log(await p.evaluate((sel)=>{
 return [...document.querySelectorAll(sel)].slice(0,6).map(e=>{const r=e.getBoundingClientRect();const s=getComputedStyle(e);let chain=[];for(let a=e;a&&chain.length<5;a=a.parentElement){const q=a.getBoundingClientRect();const c=getComputedStyle(a);chain.push(`${a.tagName}.${[...a.classList].slice(0,3).join(".")}[${a.dataset.slot||""}] ${Math.round(q.x)},${Math.round(q.y)} ${Math.round(q.width)}x${Math.round(q.height)} pad ${c.paddingTop}/${c.paddingBottom} lh ${c.lineHeight} disp ${c.display}`)};return chain.join("\n  ")}).join("\n---\n");
}, sel));
await b.close();
