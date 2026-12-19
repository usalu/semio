import { launch, geometry, matchingSelects } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
const vp = geometry.select.viewports.find(v=>v.name===process.argv[2]);
const b = await launch();
for (const m of process.argv.slice(3)) { const t=Date.now(); try { console.log(m, JSON.stringify(await matchingSelects(b, vp, m)), Date.now()-t); } catch (e) { console.log(m, "ERR", String(e).slice(0,200), Date.now()-t); } }
await b.close();
