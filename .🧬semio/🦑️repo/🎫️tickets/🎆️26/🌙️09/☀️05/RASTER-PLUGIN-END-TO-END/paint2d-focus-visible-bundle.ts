import assert from "node:assert/strict";
import { rename } from "node:fs/promises";
const file="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🟦️.tsx";
const original=await Bun.file(file).text();
const before='className={"absolute inset-0 z-30 touch-none outline-none"+(tool==="layers"';
const after='className={"absolute inset-0 z-30 touch-none outline-none focus-visible:outline focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring"+(tool==="layers"';
assert.equal(original.split(before).length,2,"Pixel overlay class anchor must match once");
const source=original.replace(before,after);
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
const digest=(bytes:string)=>new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
console.log(digest(original),digest(source));
if(process.argv.includes("--apply")){
  assert.equal(process.argv.at(-1),digest(original),"Review current source before applying");
  const next=import.meta.dir+"/🗑️generated/paint2d-focus-visible-next.tsx";
  await Bun.write(next,source);
  assert.equal(await Bun.file(file).text(),original,"Overlay changed during staging");
  await rename(next,file);
  assert.equal(await Bun.file(file).text(),source);
}
