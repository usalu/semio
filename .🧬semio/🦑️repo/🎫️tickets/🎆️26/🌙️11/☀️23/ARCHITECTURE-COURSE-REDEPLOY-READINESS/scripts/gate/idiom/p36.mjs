import { launch, geometry, played } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
const b = await launch();
const ctx = await b.newContext({ viewport:{width:1440,height:900}, locale:"de-DE", storageState: await played(b) });
await ctx.addInitScript(([k])=>localStorage.setItem(k,"true"),[geometry.introducedKey]);
const p = await ctx.newPage();
await p.goto("http://127.0.0.1:6061/#quizzes",{waitUntil:"domcontentloaded"});
await p.waitForTimeout(5000);
console.log(await p.evaluate(()=>[...document.querySelectorAll("a[href^='#']")].map(a=>a.getAttribute("href")).join(" ")));
await b.close();
