import { launch, geometry } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
const [w,h,hash,txt] = process.argv.slice(2);
const b = await launch();
const ctx = await b.newContext({ viewport:{width:+w,height:+h}, locale:"de-DE", colorScheme:"light" });
await ctx.addInitScript(([k])=>localStorage.setItem(k,"true"),[geometry.introducedKey]);
const p = await ctx.newPage();
await p.goto("http://127.0.0.1:6061/#"+hash,{waitUntil:"domcontentloaded"});
await p.waitForTimeout(4000);
console.log(await p.evaluate((txt)=>{
 const out=[];const w=document.createTreeWalker(document.body,NodeFilter.SHOW_TEXT);
 for(let n=w.nextNode();n;n=w.nextNode()){ if(!n.textContent.includes(txt))continue; let e=n.parentElement; const rg=document.createRange();rg.selectNodeContents(n);const t=rg.getBoundingClientRect();out.push("TEXT "+[t.x,t.y,t.width,t.height].map(Math.round));
 for(let a=e;a&&out.length<12;a=a.parentElement){const q=a.getBoundingClientRect();const c=getComputedStyle(a);out.push(`${a.tagName}.${[...a.classList].slice(0,4).join(".")}[${a.dataset.slot||""}] ${q.x.toFixed(1)},${q.y.toFixed(1)} ${q.width.toFixed(1)}x${q.height.toFixed(1)} pad ${c.paddingTop}/${c.paddingBottom} lh ${c.lineHeight} fs ${c.fontSize} disp ${c.display} ov ${c.overflow} mh ${c.minHeight} h ${c.height}`)}}
 return out.join("\n")}, txt));
await b.close();
