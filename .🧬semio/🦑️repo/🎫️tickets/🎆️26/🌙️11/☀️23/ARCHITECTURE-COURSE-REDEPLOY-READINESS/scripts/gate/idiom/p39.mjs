import { launch, geometry, played, judged } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
import { audit } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/📐️audit.mjs";
const [w,h]=process.argv.slice(2);
const b = await launch();
const ctx = await b.newContext({ viewport:{width:+w,height:+h}, locale:"de-DE", storageState: await played(b), hasTouch:true, isMobile:+w<500 });
await ctx.addInitScript(([k])=>localStorage.setItem(k,"true"),[geometry.introducedKey]);
const p = await ctx.newPage(); p.setDefaultTimeout(20000);
await p.goto("http://127.0.0.1:6061/",{waitUntil:"domcontentloaded"});
for (const s of geometry.screens){ await p.evaluate(h=>{location.hash=h},s); await p.waitForTimeout(3500); const r=await p.evaluate(audit,judged); console.log(s||"overview", r.floatCount, r.doubleCount, r.insetCount, r.contrastCount, r.targetCount, [...r.float,...r.double,...r.inset].join(" | ").slice(0,300)); }
await b.close();
