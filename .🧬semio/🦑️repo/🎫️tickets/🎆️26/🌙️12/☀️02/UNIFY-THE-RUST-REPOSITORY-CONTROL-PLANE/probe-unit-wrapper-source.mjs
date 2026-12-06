import {mkdtempSync,rmSync} from "node:fs";
import {resolve,join} from "node:path";
import {pathToFileURL} from "node:url";
const [source,base]=process.argv.slice(2),unit=resolve(source,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache"),scratch=mkdtempSync(join(base,"seal-probe-"));
const {sealModulesV1}=await import(pathToFileURL(join(unit,"🏛️seal/🟦️.ts")).href);
const entry=join(unit,"📜️script.ts");
try{
 const result=sealModulesV1(scratch,[entry,join(unit,"🏁️entry.ts")],{attempts:1,checked:[entry],runtime:process.execPath});
 console.log(JSON.stringify({digest:result.digest,files:result.files,fresh:result.fresh,blocked:result.stale}));
}finally{rmSync(scratch,{recursive:true,force:true});}
