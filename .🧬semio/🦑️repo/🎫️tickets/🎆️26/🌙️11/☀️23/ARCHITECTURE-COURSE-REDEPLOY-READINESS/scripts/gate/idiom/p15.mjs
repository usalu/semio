import { launch, geometry } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
const b = await launch();
const ctx = await b.newContext({ viewport:{width:1440,height:900}, locale:"de-DE" });
const p = await ctx.newPage();
p.on("pageerror",e=>console.log("PAGEERR",String(e).slice(0,300)));
p.on("console",m=>{if(m.type()==="error")console.log("ERR",m.text().slice(0,200))});
await p.goto("http://127.0.0.1:6061/",{waitUntil:"domcontentloaded"});
for(let i=0;i<8;i++){await p.waitForTimeout(3000);console.log(i,await p.locator(geometry.intro.callout).count(), (await p.locator("body").innerText()).length);}
await b.close();
