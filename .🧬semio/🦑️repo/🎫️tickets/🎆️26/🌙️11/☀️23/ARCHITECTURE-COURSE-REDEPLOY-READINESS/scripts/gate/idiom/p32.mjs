import { launch, geometry } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
const b = await launch();
const ctx = await b.newContext({ viewport:{width:1440,height:900}, locale:"de-DE" });
await ctx.addInitScript(([k])=>localStorage.setItem(k,"true"),[geometry.introducedKey]);
const p = await ctx.newPage(); p.setDefaultTimeout(20000);
await p.goto("http://127.0.0.1:6061/",{waitUntil:"domcontentloaded"});
await p.waitForSelector("[data-course-grid], #course-main");
await p.evaluate(h=>{location.hash=h}, geometry.play.profile);
await p.getByText(new RegExp(geometry.play.anonymous)).first().click();
await p.getByRole("button",{name:new RegExp(geometry.play.next)}).first().click();
await p.waitForTimeout(3000);
console.log(await p.evaluate(()=>{const d=document.querySelector("[role=dialog],[role=alertdialog]");return d?d.innerText.slice(0,500)+" || "+[...d.querySelectorAll("button,input")].map(x=>x.tagName+":"+(x.innerText||x.name)+(x.disabled?"(disabled)":"")).join(","):"none"}));
for (let i=0;i<4;i++){ await p.waitForTimeout(1500); const d=p.getByRole("dialog"); if(!(await d.count())) {console.log("no dialog round",i);break;} console.log("ROUND",i, await d.innerText().then(t=>t.slice(0,300).replace(/\n/g," / ")), await d.getByRole("button").evaluateAll(bs=>bs.map(x=>x.innerText+(x.disabled?"(dis)":"")).join(","))); try{ await d.getByRole("button").last().click({timeout:5000}); }catch(e){console.log("click fail");break;} }
await p.screenshot({path:"p32.png"});
await b.close();
