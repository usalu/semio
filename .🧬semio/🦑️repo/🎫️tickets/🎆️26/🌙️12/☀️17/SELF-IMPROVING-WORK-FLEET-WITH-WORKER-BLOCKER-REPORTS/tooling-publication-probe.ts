import{cpSync,mkdtempSync,rmSync}from"node:fs";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{createNxAuthorizerReadSessionV1}from"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🔒️read-session/🟦️.ts";
import{promoteLiveTreeV1}from"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🟦️.ts";
import{repositoryCommandKernelKeyV1}from"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🧭️selection/🟦️.ts";
import kernels from"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🧭️selection/🧬️schema/🔣️.json"with{type:"json"};
const mode=process.argv[2]??"full",root=process.cwd(),store=mkdtempSync(join(process.env.TMPDIR??"/tmp","probe-"));
const base=fileURLToPath(new URL("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/",import.meta.url));
const _kernels=[...new Set(Object.values(kernels.properties.kernels.const).map(path=>repositoryCommandKernelKeyV1(join(base,path))))];
if(process.env.PROBE_SEED)cpSync(process.env.PROBE_SEED,store,{recursive:true});
const entries=[repositoryCommandKernelKeyV1(join(base,"../🏛️sealed/🚪️entry/🟦️.ts")),..._kernels];
let peak=0;const sample=()=>{peak=Math.max(peak,process.memoryUsage().rss);};const timer=setInterval(sample,100);
const shared=createNxAuthorizerReadSessionV1(),started=Date.now();
try{for(const entry of entries){const session=mode==="segmented"?createNxAuthorizerReadSessionV1():shared;let result:{status:string};try{result=await promoteLiveTreeV1(root,entry,process.env,()=>{},undefined,{stage:true,generation:session,isolatedStore:store,summary:process.env.PROBE_SUMMARY==="1"});}catch(error){result={status:"refused "+String((error as Error).message).slice(0,80)};}console.log(entry,result.status,"files",session.files.size,"listings",session.listings.size,"kinds",session.kinds.size,"rssMB",Math.round(process.memoryUsage().rss/1048576));if(mode==="segmented"){session.files.clear();session.listings.clear();session.kinds.clear();}sample();}}
finally{clearInterval(timer);rmSync(store,{recursive:true,force:true});}
console.log(JSON.stringify({mode,entries:entries.length,peakRssMB:Math.round(peak/1048576),seconds:Math.round((Date.now()-started)/1000)}));
