/** 🔭️ Probe: the memory a slice worker holds after each of its first `PROBE_OWNERS` owners (default 4), the series the one-owner and four-owner budgets of the slice memory contract are read from. Same run as the first-owner probe, repeated in one process; `PROBE_DIR` writes a heap summary at the end.
 * @see ../🟦️.ts */
import{existsSync,mkdtempSync,readdirSync,rmSync,statSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import{heapStats}from"bun:jsc";
const build=new URL("../../../../../",import.meta.url),load=path=>import(new URL(path,build).href);
const workspace=(()=>{for(let directory=dirname(fileURLToPath(import.meta.url));;directory=dirname(directory)){if(existsSync(join(directory,"📋️build-owners.json")))return directory;if(dirname(directory)===directory)return undefined;}})();
const overlay=workspace!==undefined&&readdirSync(workspace,{withFileTypes:true}).some(entry=>entry.isSymbolicLink()&&entry.name!=="node_modules"&&statSync(join(workspace,entry.name),{throwIfNoEntry:false})?.isDirectory());
if(workspace===undefined||overlay){console.log(JSON.stringify({skipped:"no owner registry above the probe"}));process.exit(0);}
const[ownerAt="0",stride="40"]=process.argv.slice(2),megabytes=1048576;
const producer=await load("🕸️graph/📥️inference/🟨️.mjs"),observation=await load("👁️observation/🟨️.mjs"),{openDeriverV1}=await load("🕸️graph/📥️inference/🔎️owner-discovery/🏭️farm/👷️deriver/🟨️.mjs");
const{readBuildOwnerRegistryTextV1}=await load("🕸️graph/🚪️admission/🟦️.ts"),{ownerRegistryDigestV1}=await load("🕸️graph/🧾️registry-reads/🟨️.mjs"),{loadedGraphAdmissionFormatV1}=await load("🕸️graph/🔐️authority/🟦️.ts"),{withBuildGraphStagingV1}=await load("📥️inputs/💾️storage/🟨️.mjs");
const settled=async()=>{await new Promise(resolve=>setTimeout(resolve,300));for(let at=0;at<4;at++)Bun.gc(true);const stats=heapStats();return{megabytes:+((stats.heapSize+stats.extraMemorySize)/megabytes).toFixed(1),objects:stats.objectCount};};
const registry=readBuildOwnerRegistryTextV1(producer.readBuildOwnerRegistrySourceV1(workspace,"current")),digest=ownerRegistryDigestV1(registry);
await producer.libraryBootstrap;
const baseline=await settled(),derive=await openDeriverV1(workspace),all=registry.owners.filter((_,at)=>at%Number(stride)===0),count=Number(process.env.PROBE_OWNERS??"4"),series=[];
for(let at=0,skipped=0;series.length<count&&Number(ownerAt)+at<all.length;at++){
 const owner=all[Number(ownerAt)+at],staging=mkdtempSync(join(tmpdir(),"slice-first-owner-"));let rows=0,failed=false;
 try{
  await withBuildGraphStagingV1({root:staging},()=>observation.captureObservedSourceInputsV1(async()=>{
   const answer=await derive({path:JSON.stringify({format:loadedGraphAdmissionFormatV1,epoch:"probe",registryDigest:digest,owner:owner.name,targets:["build","test"],inputs:[],selection:{kind:"all"}})});
   rows=answer.fact.rows.length;return"done";
  },undefined,false));
 }catch(error){if(!String(error?.message).startsWith("Unknown admitted build target"))throw error;failed=true;skipped++;}finally{rmSync(staging,{recursive:true,force:true});}
 if(failed)continue;
 const now=await settled();series.push({owner:owner.name,rows,megabytes:now.megabytes,objects:now.objects,skippedBefore:skipped});
}
observation.releaseInferenceMemoryV1();
const released=await settled();
if(process.env.PROBE_DIR)console.log("SUMMARY "+JSON.stringify((await load("🧠️memory/📸️heap-snapshot/🟨️.mjs")).writeHeapSummaryV1({directory:process.env.PROBE_DIR})));
console.log(JSON.stringify({baselineMegabytes:baseline.megabytes,series,releasedMegabytes:released.megabytes}));
process.exit(0);
