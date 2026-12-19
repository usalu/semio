import { launch, geometry } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
const b = await launch();
const ctx = await b.newContext({ viewport:{width:1440,height:900}, locale:"de-DE" });
await ctx.addInitScript(([k])=>localStorage.setItem(k,"true"),[geometry.introducedKey]);
const p = await ctx.newPage();
await p.goto("http://127.0.0.1:6061/",{waitUntil:"domcontentloaded"});
await p.waitForTimeout(4000);
await p.locator(".course-status").click(); await p.waitForTimeout(1500);
console.log(await p.evaluate(()=>{const out=[];const pop=document.querySelector(".course-popover");if(!pop)return "no popover";const R=e=>{const q=e.getBoundingClientRect();return `${q.x.toFixed(1)},${q.y.toFixed(1)} ${q.width.toFixed(1)}x${q.height.toFixed(1)}`};
const w=document.createTreeWalker(pop,NodeFilter.SHOW_TEXT);for(let n=w.nextNode();n;n=w.nextNode()){if(!n.textContent.trim())continue;let e=n.parentElement;out.push("TEXT "+n.textContent.trim().slice(0,30));for(let a=e;a&&a!==pop.parentElement;a=a.parentElement){const s=getComputedStyle(a);out.push("   "+a.tagName+"."+[...a.classList].slice(0,3).join(".")+"["+(a.dataset.slot||"")+(a.hasAttribute("data-shared-border-cell")?" CELL":"")+"] "+R(a)+" pad "+s.padding)}}
return out.slice(0,40).join("\n")}));
await b.close();
