import{mkdtempSync,rmSync,readFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{heapStats}from"bun:jsc";
const B="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
const W="/Users/ueli/Documents/semio";
const[N=12,STRIDE=40,OUT="",SNAP="0"]=process.argv.slice(2);
const producer=await import(B+"🕸️graph/📥️inference/🟨️.mjs");
const obs=await import(B+"👁️observation/🟨️.mjs");
const{openDeriverV1}=await import(B+"🕸️graph/📥️inference/🔎️owner-discovery/🏭️farm/👷️deriver/🟨️.mjs");
const{readBuildOwnerRegistryV1}=await import(B+"🕸️graph/🚪️admission/🟦️.ts");
const{ownerRegistryDigestV1}=await import(B+"🕸️graph/🧾️registry-reads/🟨️.mjs");
const{loadedGraphAdmissionFormatV1}=await import(B+"🕸️graph/🔐️authority/🟦️.ts");
const load=await import(B+"🕸️graph/📥️load/🟦️.ts");
const memo=await import(B+"🕸️graph/📥️load/🧠️admission-memo/🟦️.ts");
const rt=await import(B+"👁️observation/🔢️row-table/🟨️.mjs");
const{createStringSharingV1}=await import(B+"🕸️graph/📥️load/🪢️string-sharing/🟦️.ts");
const{sharedPackedRowStoreV1}=await import(B+"🧠️memory/🗜️packed-rows/🟨️.mjs");
const{summariseHeapSnapshotV1}=await import(B+"🧠️memory/🧽️settle/🔭️heap-profile/🟨️.mjs");
const MiB=1048576,rows=[],SETTLE=Number(process.env.SETTLE??0);
const live=async label=>{await new Promise(r=>setTimeout(r,SETTLE));Bun.gc(true);Bun.gc(true);const s=heapStats(),u=process.memoryUsage();const mu=process.memoryUsage();const r={label,heapUsedMB:Math.round(mu.heapUsed/MiB),externalMB:Math.round(mu.external/MiB),abMB:Math.round(mu.arrayBuffers/MiB),heapMB:+(s.heapSize/MiB).toFixed(1),extraMB:+(s.extraMemorySize/MiB).toFixed(1),objects:s.objectCount,rssMB:Math.round(u.rss/MiB),top:Object.entries(s.objectTypeCounts).sort((a,b)=>b[1]-a[1]).slice(0,6).map(([k,v])=>k+":"+v).join(" ")};rows.push(r);console.error(JSON.stringify(r));return r;};
const registrySource=producer.readBuildOwnerRegistrySourceV1(W,"current"),registry=readBuildOwnerRegistryV1(JSON.parse(registrySource)),digest=ownerRegistryDigestV1(registry);
await producer.libraryBootstrap;
await live("baseline-modules");
const derive=await openDeriverV1(W);
const all=registry.owners.filter((_,at)=>at%Number(STRIDE)===0).slice(0,Number(N));
await live("deriver-open");
const epoch="harness",sharing=createStringSharingV1();
const results={owners:all.length};
let factsKept=[];
const staging=mkdtempSync(join(tmpdir(),"slice-stage-")),{withBuildGraphStagingV1}=await import(B+"📥️inputs/💾️storage/🟨️.mjs");
const t0=performance.now();
const captured=await withBuildGraphStagingV1({root:staging},()=>obs.captureObservedSourceInputsV1(async()=>{
 let at=0;
 for(const owner of all){
  const key="harness\0"+loadedGraphAdmissionFormatV1+"\0"+owner.name+"\0[[],[]]";
  try{
   const facts=await load.observeOwnerFactsMemoizedV1({key,owner:owner.name,hold:async()=>true,observation:obs,observe:async()=>{const answer=await derive({path:JSON.stringify({format:loadedGraphAdmissionFormatV1,epoch,registryDigest:digest,owner:owner.name,targets:["build","test"],inputs:[],selection:{kind:"all"}})});obs.retainObservedRowsV1(obs.shareObservationRowsV1(answer.fact.rows));return answer.fact.facts;}});
   factsKept.push(sharing.share(facts));
  }catch(error){console.error("owner failed",owner.name,String(error?.message).slice(0,160));}
  if(++at%4===0)await live("owners-"+at);
 }
 return"done";
},undefined,false));
results.deriveSeconds=+((performance.now()-t0)/1000).toFixed(1);
results.observations=captured.observations.length;
await live("captured");
if(process.env.ROWS_OUT)await Bun.write(process.env.ROWS_OUT,JSON.stringify(captured.observations));
if(SNAP==="1"){const s=summariseHeapSnapshotV1(Bun.generateHeapSnapshot(),{});results.snapshot=s;}
const before=await live("before-sealed-admission");
let sealedAdmission=load.selectedAdmissionFactsV1.entries("harness").map(entry=>({owner:entry.suffix.slice(0,entry.suffix.indexOf("\0")),suffix:entry.suffix,facts:entry.facts,rows:entry.rows}));
const after=await live("sealed-admission-materialized");
results.factsJsonBytes=sealedAdmission.reduce((sum,e)=>sum+JSON.stringify(e.facts).length,0);
results.entryRows=sealedAdmission.reduce((sum,e)=>sum+e.rows.length,0);
results.sealedAdmissionMB=+(after.heapMB+after.extraMB-before.heapMB-before.extraMB).toFixed(1);
sealedAdmission=undefined;
await live("sealed-admission-released");
{
 const lazy=load.selectedAdmissionFactsV1.entries("harness").map(entry=>({owner:entry.suffix.slice(0,entry.suffix.indexOf("\0")),suffix:entry.suffix,get facts(){return entry.facts;},get rows(){return entry.rows;}}));
 const b=await live("before-lazy-pass");let worst=0;
 for(const entry of lazy){const rows=entry.rows,facts=entry.facts;const s=heapStats();worst=Math.max(worst,(s.heapSize+s.extraMemorySize-(b.heapMB+b.extraMB)*MiB)/MiB);void rows.length;void facts;}
 results.lazyPassPeakMB=+worst.toFixed(1);
 await live("after-lazy-pass");
}
const dir=mkdtempSync(join(tmpdir(),"slice-mem-")),path=join(dir,"s.admission.json");
const entries=load.selectedAdmissionFactsV1.entries("harness").length;
results.memoOwners=load.selectedAdmissionFactsV1.entries("harness").length;
const scopeKeys=load.selectedAdmissionFactsV1;
let packed=memo.packAdmissionMemoV1({format:loadedGraphAdmissionFormatV1,scope:"harness",admission:{owners:[],files:[],targets:{},inputs:{},catalogProviders:[]},observations:captured.observations,owners:scopeKeys.entries("harness"),store:sharedPackedRowStoreV1()});
await live("packed");
await memo.writeAdmissionMemoV1(path,packed,2**40);
results.memoBytes=readFileSync(path).length;
packed=undefined;
await live("memo-written");
{
 const{streamJsonObjectV1}=await import(B+"🕸️graph/📥️load/🧠️admission-memo/🌊️json-stream/🟦️.ts"),{open}=await import("node:fs/promises");
 const baseline=await live("memo-read-objects-before");
 const file=await open(path,"r"),events=streamJsonObjectV1(file,new Set(["observations","owners"]));let objects=[];
 for(;;){const next=await events.next();if(next.done)break;const event=next.value;if(event.key==="owners")break;if(event.key==="observations"){if("element" in event)objects.push(event.element);else if("end" in event)break;}}
 await events.return(undefined);await file.close();
 results.objectObservations=objects.length;
 await live("memo-read-objects-held");results.objectMemoMB=+(rows.at(-1).heapMB+rows.at(-1).extraMB-baseline.heapMB-baseline.extraMB).toFixed(1);
 results.objectKeep=objects.length;objects=undefined;
}
const sizeBefore=await live("memo-read-packed-before");
const lent=await memo.readAdmissionMemoV1(path,"harness",()=>true);
const sizeAfter=await live("memo-read-observations");results.packedMemoMB=+(sizeAfter.heapMB+sizeAfter.extraMB-sizeBefore.heapMB-sizeBefore.extraMB).toFixed(1);
results.lentObservations=lent.observations.length;
let n=0;for await(const o of memo.ownersOfAdmissionMemoV1(lent))n++;
await lent.close();
{
 const{createPackedRowStoreV1}=await import(B+"🧠️memory/🗜️packed-rows/🟨️.mjs");
 const base=await live("memo-read-cold-before");
 const cold=await memo.readAdmissionMemoV1(path,"harness",()=>true,createPackedRowStoreV1());
 const held=await live("memo-read-cold-held");results.coldPackedMemoMB=+(held.heapMB+held.extraMB-base.heapMB-base.extraMB).toFixed(1);results.coldRows=cold.observations.length;
 await cold.close();
}
await live("memo-owners-streamed");
const kinds=["file","exists","directory","dir","stat","read"];
const encoded=rt.encodeAuthorityObservationsV1(captured.observations,2**40,()=>{});
results.encodedBytes=encoded.length;
await live("encoded");
await Bun.write(OUT||"/dev/null",JSON.stringify({...results,timeline:rows}));
const decoded=rt.decodeAuthorityObservationsV1(JSON.parse(encoded),[...new Set(captured.observations.map(r=>r.kind))].sort(),()=>{});
results.decoded=decoded.length;
await live("decoded");
rmSync(dir,{recursive:true,force:true});
results.timeline=rows;
if(OUT)await Bun.write(OUT,JSON.stringify(results,null,1));else console.log(JSON.stringify(results.timeline,null,1));
process.exit(0);
