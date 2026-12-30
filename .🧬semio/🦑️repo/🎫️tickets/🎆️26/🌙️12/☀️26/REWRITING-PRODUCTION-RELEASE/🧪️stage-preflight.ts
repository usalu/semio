import {resolve} from "node:path";
import {mkdir,rm} from "node:fs/promises";
const target=process.argv[2]??"preflight",table:Readonly<Record<string,string>>={"door":"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚪️entry/🟦️.ts","preflight":"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🩺️preflight/🟦️.ts","dependencies":"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/📦️dependencies/🟦️.ts","runtime":"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/⚙️runtime/🟦️.ts","graph-current":"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🔎️graph-query/🚪️current/🟦️.ts","graph-pinned":"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🔎️graph-query/🧷️pinned/🟦️.ts","utility":"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🧰️utility/🟦️.ts","cache":"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/💾️cache/🟦️.ts","cache-ledger":"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/💾️cache/📋️ledger/🟦️.ts","task":"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🏃️task/🟦️.ts"};
if(!Object.hasOwn(table,target))throw Error("Expected an exact declared tooling kernel");
const root=resolve("."),store=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️26/REWRITING-PRODUCTION-RELEASE/🗑️generated/sp-"+target);
const {promoteLiveTreeV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🟦️.ts"));
const entry=table[target];
await mkdir(store);
try{
  const outcome=await promoteLiveTreeV1(root,entry,{...process.env,SEMIO_LANGUAGE:"en"},line=>process.stderr.write(line),AbortSignal.timeout(60000),{stage:true,isolatedStore:store,current:true});
  console.log(JSON.stringify({kind:outcome.kind,status:outcome.status,reason:outcome.reason,keys:Object.keys(outcome)}));
  if(outcome.kind!=="staged"&&outcome.status!=="staged")process.exitCode=1;
}finally{await rm(store,{recursive:true,force:true});}
