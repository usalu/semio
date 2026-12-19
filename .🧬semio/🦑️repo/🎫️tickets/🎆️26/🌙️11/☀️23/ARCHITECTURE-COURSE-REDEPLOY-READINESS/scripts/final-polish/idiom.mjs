import { counts, launch, measure, viewports, schemes } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
const rules = (process.env.RULES ?? "inset,frame,track").split(",");
let total = 0;
for (const vp of viewports()) for (const scheme of schemes()) {
  let found; for (let t = 0; t < 3 && !found; t++) found = await (async () => { const browser = await launch(); try { return await measure(browser, vp, scheme); } finally { await browser.close().catch(() => {}); } })().catch((e) => { console.log('retry', vp.name, scheme, String(e).slice(0, 80)); return undefined; });
  if (!found) { console.log('FAILED', vp.name, scheme); continue; }
  for (const e of found) {
    const c = counts(e);
    if (c) { total += 1; console.log(`${vp.name} ${scheme} ${e.screen}: ${c}`); for (const r of rules) for (const l of e[r] ?? []) console.log(`   ${r}: ${l}`); }
  }
}
console.log("screens with hits", total);
