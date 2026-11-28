const L="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/";
const m=await import(L+"⚖️laws/🔒️cache-correctness/🟦️.ts");
const plugin=await import(L+"🏗️build/🕸️graph/📥️inference/🟨️.mjs");await plugin.libraryBootstrap;
const records=m.repositoryCacheRecordsV1("/Users/ueli/Documents/semio",plugin.cacheInternals);
for(const x of records.filter((x:any)=>["workspace-verify-scanners","workspace-repository-wide","workspace-verify-laws","workspace-verify-manifest-scanners"].includes(x.target.metadata?.semio?.inputPrecision?.rule)).slice(0,6))console.log(x.id,x.target.metadata.semio.inputPrecision.rule,JSON.stringify(x.target.inputs).slice(0,700));for(const id of process.argv.slice(2)){const r=records.find((x:any)=>x.id===id);console.log(id,JSON.stringify({inputs:r?.target.inputs,meta:r?.target.metadata?.semio?.inputPrecision,cmd:r?.target.options?.command},null,0).slice(0,1800));}
process.exit(0);
