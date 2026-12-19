import { launch, geometry, matchingSelects } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
const b = await launch();
const origNew = b.newContext.bind(b);
b.newContext = async (o) => { const c = await origNew(o); c.on("page", (p)=>{ const t=setInterval(async()=>{ try { console.log("PAGE", (await p.evaluate(()=>location.hash+" | "+[...document.querySelectorAll("button")].map(x=>x.innerText.trim()).filter(Boolean).slice(0,14).join(" ; ")))); } catch(e){ clearInterval(t) } }, 40000); }); return c; };
for (const [n,m] of [["390x844","keyboard"],["390x844","mouse"],["1440x900","select"],["1440x900","keyboard"]]) { const vp = geometry.select.viewports.find(v=>v.name===n); const t=Date.now(); try { console.log(n,m, JSON.stringify(await matchingSelects(b, vp, m)), Date.now()-t); } catch (e) { console.log(n,m,"ERR", String(e).slice(0,160), Date.now()-t); } }
await b.close();
