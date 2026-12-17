import assert from "node:assert/strict";
import { rename } from "node:fs/promises";

const file="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🔁️turn-settle/🟦️.ts";
const original=await Bun.file(file).text();
const before="    deferredEvents = result.deferredEvents ?? deferredEvents;";
const after="    deferredEvents = result.deferredEvents ?? 0;";
assert.equal(original.split(before).length,2,"Primary exact crossing must appear once");
assert.equal(original.split("      deferredEvents = turn.deferredEvents ?? deferredEvents;").length,2,"Preserve nested feedback behavior");
const source=original.replace(before,after);
new Bun.Transpiler({loader:"ts"}).transformSync(source);
const digest=(bytes:string)=>new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
console.log(digest(original),digest(source));
if(process.argv.includes("--apply")){
  assert.equal(process.argv.at(-1),digest(original),"Review the latest source before writing");
  const next=import.meta.dir+"/🗑️generated/renderer-settle-deferred-next.ts";
  await Bun.write(next,source);
  assert.equal(await Bun.file(file).text(),original,"Live source changed during staging");
  await rename(next,file);
  assert.equal(await Bun.file(file).text(),source);
}
