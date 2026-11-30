import { measureRustCrate } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️authoring/📦️crate-tree/🗺️plan/📏️measure/🟦️.ts";
import { dirname } from "node:path";
for (const e of process.argv.slice(2)) {
  const m = await measureRustCrate("/Users/ueli/Documents/semio", e, false, new Map(), dirname(e));
  console.log(m.lines, m.files, e);
  if (process.env.V) for (const [p, v] of [...m.entries].sort((a,b)=>b[1].lines-a[1].lines).slice(0,25)) console.log("  ", v.lines, p.replace(/.*brep\//,""));
}
