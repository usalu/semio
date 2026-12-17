import {lstat,mkdtemp,opendir,realpath,readdir,rm} from "node:fs/promises";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {backend,semioStoreDirectoryV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🔌️backend/🟦️.ts";
import {runBuildCacheOperationV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🟦️.ts";
import {createBuildBootstrapCapabilitiesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts";
import {withExistingRepositoryStrictCommandLeasesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import {withExistingRepositoryProductsReadV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import {createScriptProcessEnvelope,createIssuedResourceControlV1,withScriptProcessEnvelope} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {withRepositoryCommandEnvironmentV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/📥️context/🟦️.ts";
import {readPhysicalFileV1} from "../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🧬️schema/🔣️.json" with {type:"json"};

const root=await realpath(process.cwd()),owner="qualification:semio-action-receipt";
const selector={task:"fixture:absent",key:"0".repeat(64)};
const {maximumBytes,emptyOutputsDigest}=schema.definitions.ActionReceiptPolicy.const;
const limit=128;

async function issue<T>(args:readonly string[],run:(invocation:Parameters<Parameters<typeof withScriptProcessEnvelope>[1]>[0],phaseControl:ReturnType<typeof createIssuedResourceControlV1>)=>Promise<T>,workspace=root,environment=process.env){
 const capabilities=await createBuildBootstrapCapabilitiesV1(workspace,["repo",...args],environment);
 return withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner,maximumElapsedMilliseconds:30_000},capabilities,Date.now()),invocation=>run(invocation,createIssuedResourceControlV1(invocation,owner,0)));
}
const argv=({key,task}:typeof selector)=>["cache","status","--tasks","--json","--action-key="+key,"--task="+task,"--tool=semio"];
const candidate=await issue(argv(selector),async(invocation,control)=>withExistingRepositoryStrictCommandLeasesV1(root,invocation,control,
 ()=>withExistingRepositoryProductsReadV1(root,invocation,control,async products=>{
  const ac=join(semioStoreDirectoryV1(products.root),"ac");
  if(await realpath(ac).catch(()=>undefined)!==ac)return;
  let examined=0;
  let candidate:typeof selector|undefined;
  const deadline=Date.now()+5_000;
  outer: for await(const shard of await opendir(ac)){
   if(!shard.isDirectory()||!/^[a-f0-9]{2}$/u.test(shard.name))continue;
   const path=join(ac,shard.name);
   if(await realpath(path).catch(()=>undefined)!==path)continue;
   for await(const leaf of await opendir(path)){
    if(++examined>limit||Date.now()>=deadline)break outer;
    if(!leaf.isFile()||!/^[a-f0-9]{64}\.json$/u.test(leaf.name)||!leaf.name.startsWith(shard.name))continue;
    const target=join(path,leaf.name),facts=await lstat(target);
    if(facts.nlink!==1||facts.size>maximumBytes)continue;
    try{
     const {bytes}=await readPhysicalFileV1(target,{maxBytes:maximumBytes,maxWork:6,chunkBytes:maximumBytes,cancelled:()=>control.signal.aborted,remainingMs:()=>deadline-Date.now(),onProgress:()=>{}});
     const row=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));
     if(row.version===1&&row.key+".json"===leaf.name&&row.files?.length===0&&row.digest===emptyOutputsDigest&&typeof row.task==="string"){
      candidate={key:row.key,task:row.task};break outer;
     }
    }catch{control.signal.throwIfAborted();}
   }
  }
  return {candidate,examined};
 })));
console.log(JSON.stringify({alreadyMountedProducts:Boolean(candidate),examined:candidate?.examined??0}));
for(const [query,status] of [[selector,"missing"],...(candidate?.candidate?[[candidate.candidate,"matched"] as const]:[])] as const){
 const args=argv(query);
 await issue(args,async(invocation,phaseControl)=>withRepositoryCommandEnvironmentV1(root,args,invocation,phaseControl,async({selected,resolved})=>{
  const actual=await runBuildCacheOperationV1(selected.tool,resolved.args.slice(1),{root,invocation,phaseControl},()=>backend.cache());
  const expected={version:1,tool:"semio",task:query.task,key:query.key,status};
  if(JSON.stringify(actual)!==JSON.stringify(expected))throw Error("unexpected receipt: "+JSON.stringify(actual));
  console.log(JSON.stringify(actual));
 }));
}
const scratch=await mkdtemp(fileURLToPath(new URL("./🗑️generated/receipt-absence-",import.meta.url)));
try{
 const environment={...process.env,SEMIO_WORKSPACE_ROOT:scratch};
 delete environment.SEMIO_SCRIPT_CAPABILITIES;
 const args=argv(selector);
 const query=(invocation:Parameters<Parameters<typeof withScriptProcessEnvelope>[1]>[0],phaseControl:ReturnType<typeof createIssuedResourceControlV1>)=>
  runBuildCacheOperationV1("semio",args.slice(1,-1),{root:scratch,invocation,phaseControl},()=>backend.cache());
 const receipt=await issue(args,query);
 const expected={version:1,tool:"semio",task:selector.task,key:selector.key,status:"unavailable"};
 if(JSON.stringify(receipt)!==JSON.stringify(expected))throw Error("unexpected unavailable Products report: "+JSON.stringify(receipt));
 console.log(JSON.stringify(receipt));

 const refused=await issue(args,query,scratch,environment).then(()=>false,()=>true);
 if(!refused)throw Error("absent image owner refusal was suppressed");
 if((await readdir(scratch)).length!==0)throw Error("receipt query created artifacts in the absent Products fixture");
 console.log(JSON.stringify({absentImageRefused:true,createdFiles:0}));
}finally{await rm(scratch,{recursive:true,force:true});}
