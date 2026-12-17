/** 🧩️ Loads the reviewed patch in memory only, then exercises the real modules. */
import {plugin} from "bun";
import {applyPatch,parsePatch} from "diff";
import {resolve} from "node:path";
const patch=await Bun.file(new URL("actor-operation-receipt-candidate.patch",import.meta.url)).text();
const virtual=new Map<string,string>();
for(const row of parsePatch(patch)){
 const path=resolve(row.newFileName!.replace(/^b\//,""));
 const original=await Bun.file(path).text(); const updated=applyPatch(original,row);
 if(updated===false)throw Error(`staged patch no longer applies: ${path}`);
 virtual.set(path,updated);
}
const schema=[...virtual].find(([path])=>path.endsWith("action-handoff/🧬️schema/🔣️.json"));
if(!schema)throw Error("missing staged schema");
(globalThis as typeof globalThis & {__actorSchema: object}).__actorSchema=JSON.parse(schema[1]);
plugin({name:"actor-receipt-virtual-patch",setup(build){build.onLoad({filter:/\.ts$/},async args=>({contents:virtual.get(resolve(args.path))??await Bun.file(args.path).text(),loader:"ts"}));}});
await import("./actor-operation-receipt-check.ts");
