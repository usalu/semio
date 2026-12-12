import{mkdtempSync,writeFileSync,readFileSync,appendFileSync}from"node:fs";
import{join,resolve}from"node:path";
import{tmpdir}from"node:os";
import{captureNxAuthorizerSourcesV1,nxAuthorizerCapturedImportsV1}from"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";
import{nxAuthorizerMemoFileV1}from"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧊️memo/🟦️.ts";
const workspace=resolve(process.argv[2]),entry=process.argv[3],mode=process.argv[4]??"report";
const base=mkdtempSync(join(tmpdir(),"imports-bench-")),file=nxAuthorizerMemoFileV1(base,workspace,entry,true);
const served:string[]=[];
const run=async(label:string)=>{
 const t0=performance.now();
 const result=await captureNxAuthorizerSourcesV1(workspace,entry,new AbortController().signal,{installed:true,memo:{file,served:s=>served.push(s)},report:()=>undefined});
 const t1=performance.now(),imports=nxAuthorizerCapturedImportsV1(workspace,result),t2=performance.now();
 console.log(JSON.stringify({label,files:result.manifest.sources.length,captureMs:Math.round(t1-t0),importsMs:Math.round(t2-t1),served:served.at(-1),digest:result.digest.slice(0,12)}));
};
await run("cold");
await run("warm");
console.log("memo",file);
