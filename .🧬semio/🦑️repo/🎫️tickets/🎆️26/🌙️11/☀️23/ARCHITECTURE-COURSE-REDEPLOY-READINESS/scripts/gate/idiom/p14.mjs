import { launch, geometry } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
const b = await launch();
const ctx = await b.newContext({ viewport:{width:375,height:812}, locale:"de-DE", hasTouch:true, isMobile:true });
await ctx.addInitScript(([k])=>localStorage.setItem(k,"true"),[geometry.introducedKey]);
const p = await ctx.newPage();
await p.goto("http://127.0.0.1:6061/#quizzes",{waitUntil:"domcontentloaded"});
await p.waitForTimeout(5000);
console.log(await p.evaluate(()=>{const nav=document.querySelector("header nav");const out=[];for(const e of nav.querySelectorAll("*")){const q=e.getBoundingClientRect();if(q.height>30&&q.height<60&&q.width>0&&q.y<2)out.push(`${e.tagName}.${[...e.classList].slice(0,4).join(".")}[${e.dataset.slot||""}] ${q.x.toFixed(1)}..${(q.x+q.width).toFixed(1)}`)}return out.join("\n")}));
await b.close();
