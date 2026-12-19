import { launch, geometry } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
const b = await launch();
const ctx = await b.newContext({ viewport:{width:375,height:812}, locale:"de-DE" });
await ctx.addInitScript(([k])=>localStorage.setItem(k,"true"),[geometry.introducedKey]);
const p = await ctx.newPage();
await p.goto("http://127.0.0.1:6061/#quizzes",{waitUntil:"domcontentloaded"});
await p.waitForTimeout(5000);
console.log(await p.evaluate(()=>[...document.querySelectorAll("header .course-cell, header [data-shared-border-cell], header .course-status")].map(e=>{const q=e.getBoundingClientRect();return `${e.tagName}.${[...e.classList].slice(0,3).join(".")} ${q.x.toFixed(1)}..${(q.x+q.width).toFixed(1)} y ${q.y.toFixed(1)}+${q.height.toFixed(1)} "${e.textContent.slice(0,14)}"`}).join("\n")));
await b.close();
