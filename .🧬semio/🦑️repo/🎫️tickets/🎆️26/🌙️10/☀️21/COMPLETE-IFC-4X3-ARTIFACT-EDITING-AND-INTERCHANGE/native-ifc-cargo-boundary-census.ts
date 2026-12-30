import { readFile } from "node:fs/promises";
import { resolve, relative } from "node:path";
const [requestedRoot,...entries] = process.argv.slice(2);
if (!requestedRoot || !entries.length) throw Error("Provide source root and at least one crate entry");
const root = resolve(requestedRoot);
const {readRustSourceClosureV1,rustSourceCountsV1} = await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const cfg = ["target_arch=wasm32","target_endian=little","target_env=p2","target_family=wasm","target_os=wasi","target_pointer_width=32","target_vendor=unknown"];
if (process.env.IFC_SOURCE_CENSUS_TEST === "1") cfg.push("test");
for (const entry of entries) {
 const inputs = await readRustSourceClosureV1([resolve(root,entry)],root,cfg,async (path:string) => {
  try { return await readFile(path); } catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return null; throw error; }
 });
 console.log(JSON.stringify({entry,counts:rustSourceCountsV1(inputs),inputs:inputs.map((input:{path:string;bytes:number;activeLines:number;kind:string})=>({path:relative(root,input.path),bytes:input.bytes,lines:input.activeLines,kind:input.kind}))}));
}
