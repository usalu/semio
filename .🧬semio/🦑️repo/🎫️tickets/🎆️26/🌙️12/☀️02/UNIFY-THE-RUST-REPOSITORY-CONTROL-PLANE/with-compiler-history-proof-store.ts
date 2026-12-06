import {strict as assert} from "node:assert";
import {createHash} from "node:crypto";
import {lstatSync,mkdirSync,statSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const [root,state,candidate,initializer,bun,mode]=process.argv.slice(2);
assert(root&&state&&candidate&&initializer&&bun);
const load=(path:string)=>import(pathToFileURL(join(root,path)).href);
const framework="🧰️framework/🔨️modules/🏃️process";
const library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const {openNativePlatformStorageV1}=await load(framework+"/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts");
const {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope}=await load(framework+"/📦️packages/🟦️typescript/🧭️routing/🟦️.ts") as typeof import("../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const {withRepositoryRuntimeEntriesV1}=await load(library+"/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts");
const {readUnitHistoryV1,recordUnitHistoryV1,unitHistoryPathV1,unitKeyPartsV1}=await load(framework+"/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts");
const {repositoryStrictStorageV1}=await load(library+"/⚡️caching/💾️storage/🔒️enforcement/🟦️.ts");
const source=unitHistoryPathV1(join(repositoryStrictStorageV1(root).directory,"m","components"));
const key="semio_framework_repo_cli|host|library";
const learned=[...(await readUnitHistoryV1(source))].filter(([name]:[string,unknown])=>(unitKeyPartsV1(name)?.crate+"|"+unitKeyPartsV1(name)?.target+"|library")===key).flatMap(([,rows]:[string,unknown[]])=>rows);
assert(learned.length>0,source);
async function verify(state?:string){
 const child=Bun.spawn([candidate,"--repo",root,"--lang=en","tools","exec","--light","python","--",join(import.meta.dir,"verify-native-compiler-capacity-history.py"),candidate,initializer,bun,mode==="live"?"all":mode??"all"],{cwd:root,env:{...process.env,...state?{SEMIO_PROOF_COMPILER_HISTORY_STATE:state}:{}},stdout:"inherit",stderr:"inherit"});
 if(await child.exited!==0) throw Error("Public compiler history proof failed");
}
const budget=join(state,"b");
const controls=join(budget,"c");
if(mode!=="live")mkdirSync(controls,{recursive:true});
await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"compiler-history-physical-proof",maximumElapsedMilliseconds:0},{},Date.now()),async original=>{
 const control=createIssuedResourceControlV1(original,"cache:compiler-history-proof",0);
 await withRepositoryRuntimeEntriesV1(root,original,control,async()=>{
  if(mode==="live"){
   const {acquireQueuedResourceLease}=await load(framework+"/🔒️leases/🟦️.ts");
   const {withNativeStorageMappingReadV1}=await load(framework+"/📦️artifacts/🏗️native-build/💾️storage/🔒️mapping/🟦️.ts");
   const {directory,leaseDirectory}=repositoryStrictStorageV1(root);
   const mount=join(directory,"m"), backing=join(directory,"fixed.dmg");
   const observed=()=>{
    const image=lstatSync(backing),device=statSync(mount).dev;
    assert(image.isFile()&&image.nlink===1&&image.dev!==device);
    return JSON.stringify([image.dev,image.ino,image.size,device]);
   };
   const held=await acquireQueuedResourceLease({directory:leaseDirectory,resource:"native-fixed-image:"+directory,
    mode:"shared",sharedCohort:true,owner:"compiler-history-physical-proof",control,signal:control.signal});
   try{
    const identity=observed();
    await withNativeStorageMappingReadV1({root:mount,identity,leaseDirectory,control},async()=>{
     assert.equal(observed(),identity);
     await verify();
     assert.equal(observed(),identity);
    });
   }finally{held.release();}
   return;
  }
  const hold=(id:string,leaseDirectory:string)=>openNativePlatformStorageV1({directory:join(budget,id),leaseDirectory,filesystemBytes:33_554_432,maximumPhysicalBytes:34_603_008,control});
  const leases=await hold("l",controls);
  try{
   const leaseDirectory=join(leases.root,"data");
   mkdirSync(leaseDirectory,{recursive:true});
   const compiler=await hold("r",leaseDirectory);
   try{
    await compiler.recheck();
    await recordUnitHistoryV1(unitHistoryPathV1(join(compiler.root,"components")),learned,{leaseDirectory,control});
    if(mode==="cancel"){
     const {acquireQueuedResourceLease}=await load(framework+"/🔒️leases/🟦️.ts");
     const resource="native-storage-mapping:"+createHash("sha256").update(compiler.root).digest("hex");
     const held=await acquireQueuedResourceLease({directory:leaseDirectory,resource,mode:"exclusive",
      owner:"compiler-history-cancel-proof",control,signal:control.signal});
     try { await verify(state); } finally { held.release(); }
    }else{
     await verify(state);
    }
   }finally{await compiler.close();}
  }finally{await leases.close();}
 });
});
