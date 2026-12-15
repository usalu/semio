/** 🔭️ Probe: the memory a slice worker holds after its first owner. Opens the owner deriver on the real workspace, infers the `owner`-th owner of the registry (every `stride`-th, as the harness of the slice memory ticket does) inside one observation capture, lets the heap settle and prints one JSON line: the rows the owner observed, heap and external megabytes and the heap objects after two full collections, and the same after the in-process caches the host releases between waves are dropped. A line `{"skipped":…}` when the workspace has no owner registry.
 * @see ../🟦️.ts */
import{existsSync,mkdtempSync,readdirSync,rmSync,statSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import{heapStats}from"bun:jsc";
const build=new URL("file:///Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"),load=path=>import(new URL(path,build).href);
const workspace=(()=>{for(let directory="/Users/ueli/Documents/semio";;directory=dirname(directory)){if(existsSync(join(directory,"📋️build-owners.json")))return directory;if(dirname(directory)===directory)return undefined;}})();
const overlay=workspace!==undefined&&readdirSync(workspace,{withFileTypes:true}).some(entry=>entry.isSymbolicLink()&&entry.name!=="node_modules"&&statSync(join(workspace,entry.name),{throwIfNoEntry:false})?.isDirectory());
if(workspace===undefined||overlay){console.log(JSON.stringify({skipped:"no owner registry above the probe"}));process.exit(0);}
const[ownerAt="0",stride="40"]=process.argv.slice(2),megabytes=1048576;
const producer=await load("🕸️graph/📥️inference/🟨️.mjs"),observation=await load("👁️observation/🟨️.mjs"),{openDeriverV1}=await import("file:///Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🧰️grf2-memory/whole-deriver.mjs");
const{readBuildOwnerRegistryTextV1}=await load("🕸️graph/🚪️admission/🟦️.ts"),{ownerRegistryDigestV1}=await load("🕸️graph/🧾️registry-reads/🟨️.mjs"),{loadedGraphAdmissionFormatV1}=await load("🕸️graph/🔐️authority/🟦️.ts"),{withBuildGraphStagingV1}=await load("📥️inputs/💾️storage/🟨️.mjs");
const settled=async()=>{await new Promise(resolve=>setTimeout(resolve,300));for(let at=0;at<4;at++)Bun.gc(true);const stats=heapStats();return{megabytes:+((stats.heapSize+stats.extraMemorySize)/megabytes).toFixed(1),objects:stats.objectCount};};
const registry=readBuildOwnerRegistryTextV1(producer.readBuildOwnerRegistrySourceV1(workspace,"current")),digest=ownerRegistryDigestV1(registry);
await producer.libraryBootstrap;
const baseline=await settled(),derive=await openDeriverV1(workspace),owner=registry.owners.filter((_,at)=>at%Number(stride)===0)[Number(ownerAt)],staging=mkdtempSync(join(tmpdir(),"slice-first-owner-"));
let rows=0;
try{
 await withBuildGraphStagingV1({root:staging},()=>observation.captureObservedSourceInputsV1(async()=>{
  const answer=await derive({path:JSON.stringify({format:loadedGraphAdmissionFormatV1,epoch:"probe",registryDigest:digest,owner:owner.name,targets:["build","test"],inputs:[],selection:{kind:"all"}})});
  rows=answer.fact.rows.length;return"done";
 },undefined,false));
}finally{rmSync(staging,{recursive:true,force:true});}
const first=await settled();
observation.releaseInferenceMemoryV1();
const released=await settled();
console.log(JSON.stringify({owner:owner.name,rows,baselineMegabytes:baseline.megabytes,firstOwnerMegabytes:first.megabytes,firstOwnerObjects:first.objects,releasedMegabytes:released.megabytes}));
process.exit(0);
