/** 🧩️ Tests the reviewed raster sample patch as an in-memory source overlay. */
import {plugin} from "bun";
import {applyPatch,parsePatch} from "diff";
import {resolve} from "node:path";
const staged=await Bun.file(new URL("raster-samples-candidate.patch",import.meta.url)).text(),virtual=new Map<string,string>();
for(const row of parsePatch(staged)){const path=resolve(row.newFileName!.replace(/^b\//,"")),result=applyPatch(await Bun.file(path).text(),row);if(result===false)throw Error(`source changed: ${path}`);virtual.set(path,result);}
plugin({name:"raster-samples-overlay",setup(build){build.onLoad({filter:/\.ts$/},async args=>({contents:virtual.get(resolve(args.path))??await Bun.file(args.path).text(),loader:"ts"}));}});
await import("./raster-samples-check.ts");
