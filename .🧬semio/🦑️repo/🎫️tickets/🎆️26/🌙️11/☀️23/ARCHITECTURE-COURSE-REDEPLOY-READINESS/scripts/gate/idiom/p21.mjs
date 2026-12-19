import { launch, geometry, matchingSelects } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
const vp = geometry.select.viewports.find(v=>v.name==="1440x900");
const b = await launch();
console.log(JSON.stringify(await matchingSelects(b, vp, "select")));
const origNew = b.newContext.bind(b);
b.newContext = async (o) => { const c = await origNew(o); c.on("page", (p)=>{ setTimeout(async()=>{ try { console.log("PAGE", (await p.evaluate(()=>location.hash+" | "+[...document.querySelectorAll("button")].map(x=>x.innerText.trim()).filter(Boolean).join(" ; ")))); } catch(e){console.log("pe",String(e).slice(0,80))} }, 25000); }); return c; };
try { console.log(JSON.stringify(await matchingSelects(b, vp, "keyboard"))); } catch (e) { console.log("ERR", String(e).slice(0,200)); }
await b.close();
