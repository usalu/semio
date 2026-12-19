import { launch, geometry } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
const {play}=geometry;
const b = await launch();
const ctx = await b.newContext({ viewport:{width:1440,height:900}, locale:"de-DE" });
ctx.setDefaultTimeout(15000);
await ctx.addInitScript(([k])=>localStorage.setItem(k,"true"),[geometry.introducedKey]);
const p = await ctx.newPage();
p.on("pageerror",e=>console.log("PAGEERR",String(e).slice(0,300)));
await p.goto("http://127.0.0.1:6061/",{waitUntil:"domcontentloaded"});
await p.waitForSelector("[data-course-grid], #course-main");
await p.evaluate((hash) => { location.hash = hash; }, play.profile);
await p.getByText(new RegExp(play.anonymous)).first().click();
await p.getByRole("button", { name: new RegExp(play.next) }).first().click();
for (let r=0;r<4;r++){await p.waitForTimeout(1500); const n=await p.getByRole("dialog").count(); console.log("dialogs",n); if(!n)break; console.log(await p.getByRole("dialog").innerText()); console.log(await p.getByRole("dialog").getByRole("button").allInnerTexts()); await p.screenshot({path:"dlg"+r+".png"}); try{await p.getByRole("dialog").getByRole("button").last().click({timeout:8000});}catch(e){console.log("CLICKFAIL",String(e).slice(0,200));break}}
await b.close();
