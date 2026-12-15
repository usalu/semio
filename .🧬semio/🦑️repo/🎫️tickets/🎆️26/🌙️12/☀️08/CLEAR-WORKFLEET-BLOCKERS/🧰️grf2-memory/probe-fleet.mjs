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
const[ownerAt="0",stride="40",mode="derive"]=process.argv.slice(2),megabytes=1048576;
const producer=await load("🕸️graph/📥️inference/🟨️.mjs"),observation=await load("👁️observation/🟨️.mjs"),{openDeriverV1}=await load("🕸️graph/📥️inference/🔎️owner-discovery/🏭️farm/👷️deriver/🟨️.mjs");
const{readBuildOwnerRegistryTextV1}=await load("🕸️graph/🚪️admission/🟦️.ts"),{ownerRegistryDigestV1}=await load("🕸️graph/🧾️registry-reads/🟨️.mjs"),{loadedGraphAdmissionFormatV1}=await load("🕸️graph/🔐️authority/🟦️.ts"),{withBuildGraphStagingV1}=await load("📥️inputs/💾️storage/🟨️.mjs");
const settled=async()=>{await new Promise(resolve=>setTimeout(resolve,300));for(let at=0;at<4;at++)Bun.gc(true);const stats=heapStats();return{megabytes:+((stats.heapSize+stats.extraMemorySize)/megabytes).toFixed(1),objects:stats.objectCount};};
const registry=readBuildOwnerRegistryTextV1(producer.readBuildOwnerRegistrySourceV1(workspace,"current")),digest=ownerRegistryDigestV1(registry);
await producer.libraryBootstrap;
const baseline=await settled(),t00=performance.now(),derive=await openDeriverV1(workspace),owner=registry.owners.find(row=>row.name===process.env.PROBE_OWNER),staging=mkdtempSync(join(tmpdir(),"slice-first-owner-"));
const persist=await load("🕸️graph/💽️persist/🟨️.mjs"),store="/private/tmp/grf2art/persist-probe-"+mode,fleetStore="/private/tmp/grf2art/fleet-store",{observationsHold}=observation,q=JSON.stringify({owner:owner.name}),base={root:store,format:String(loadedGraphAdmissionFormatV1),registryDigest:digest,owner:owner.name,half:"targets",question:q};
const fleetCtx=producer.fleetFetchContextV1({},workspace,{storeRoot:fleetStore,remote:undefined}),holds=async rows=>{await producer.prepareOwnerRowsV1(workspace,rows);return observationsHold(rows);};
if(mode==="diag"){const fs=await import("node:fs");const file=fs.readdirSync("/private/tmp/grf2art/persist-probe-derive/graph-persist").map(n=>"/private/tmp/grf2art/persist-probe-derive/graph-persist/"+n)[0],rows=JSON.parse(JSON.parse(fs.readFileSync(file,"utf8")).body).rows;const bad=[];await producer.prepareOwnerRowsV1(workspace,rows);for(let at=0;at<rows.length;at+=500){const slice=rows.slice(at,at+500);if(!await observationsHold(slice)){for(const row of slice)if(!await observationsHold([row]))bad.push(row.kind+" "+row.path);}}console.log(JSON.stringify({rows:rows.length,bad:bad.length,sample:bad.slice(0,8)}));process.exit(0);}
if(mode==="publish"){const pub=await (await load("🕸️graph/💽️persist/📤️publish/🟦️.ts")).publishSealedPlanV1({context:fleetCtx,root:"/private/tmp/grf2art/persist-probe-derive",format:base.format,registryDigest:digest,sourceDigest:"probe",membershipDigest:"probe",origin:"g1-server",workers:[]});console.log(JSON.stringify(pub));process.exit(0);}
if(mode==="adopt"){const t0=performance.now(),fetched=await producer.fetchFleetHalfV1({...base,context:fleetCtx}),t1=performance.now(),answer=await persist.adoptHalfV1({...base,holds}),ms=Math.round(performance.now()-t1),after=await settled();console.log(JSON.stringify({mode,owner:owner.name,fetch:fetched.kind,fetchMilliseconds:Math.round(t1-t0),kind:answer.kind,reason:answer.reason,rows:answer.rows?.length,adoptMilliseconds:ms,baselineMegabytes:baseline.megabytes,afterMegabytes:after.megabytes}));process.exit(0);}
let rows=0,deriveMs=0,storeMs=0;
try{
 await withBuildGraphStagingV1({root:staging},()=>observation.captureObservedSourceInputsV1(async()=>{
  const answer=await derive({path:JSON.stringify({format:loadedGraphAdmissionFormatV1,epoch:"probe",registryDigest:digest,owner:owner.name,targets:JSON.parse(process.env.PROBE_TARGETS??"[]"),inputs:[],selection:{kind:"all"}})});
  rows=answer.fact.rows.length;const t1=performance.now();persist.storeHalfV1({...base,facts:answer.fact.facts,rows:answer.fact.rows});storeMs=Math.round(performance.now()-t1);globalThis.__stored=true;return"done";
 },undefined,false));
}finally{rmSync(staging,{recursive:true,force:true});}
const first=await settled();const pub=await (await load("🕸️graph/💽️persist/📤️publish/🟦️.ts")).publishSealedPlanV1({context:fleetCtx,root:store,format:base.format,registryDigest:digest,sourceDigest:"probe",membershipDigest:"probe",origin:"g1-server",workers:[]});console.error(JSON.stringify(pub));deriveMs=Math.round(performance.now()-t00);
observation.releaseInferenceMemoryV1();
const released=await settled();
console.log(JSON.stringify({mode,deriveMilliseconds:deriveMs,storeMilliseconds:storeMs,owner:owner.name,rows,baselineMegabytes:baseline.megabytes,firstOwnerMegabytes:first.megabytes,firstOwnerObjects:first.objects,releasedMegabytes:released.megabytes}));
await(await import(join(workspace,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs"))).flushClosureGraphsV1();
process.exit(0);
