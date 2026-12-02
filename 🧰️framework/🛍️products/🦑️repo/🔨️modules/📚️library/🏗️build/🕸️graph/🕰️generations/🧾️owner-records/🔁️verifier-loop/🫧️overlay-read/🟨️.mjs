import{ownerRecordHoldsV1,publishOwnerRowsV1}from"../../🟨️.mjs";
import{pinOfDocumentV1}from"../../📌️env-pins/🟨️.mjs";
import{publishPartsOfManifestV1}from"../../🌐️part-records/🟨️.mjs";
import{pinOfManifestV1}from"../../🪞️reader/🟨️.mjs";
import{runVerifierLoopV1}from"../🟨️.mjs";

/** 🫧️ The verifier kernel of the whole read and the environment it pins: `read(names, signal)` is one private overlay read of the closure of `names` (no custody, no seal) whose waves publish a record per finished owner; it answers the manifest the owners were derived under, `base` (the sealed generation it started from) and `facts` (the digest of the observation rows of the owners it read). Every read publishes its pin in `pins` (environment, base, and the facts merged over the facts of the pin before it, which do not depend on the environment), so the next round pins exactly that environment and an edit between two rounds only queues the owners it moved, and readers serve under it. `verify` has the shape of `verifyOwnersV1`: it also publishes the owners of the queue that the read carried unchanged (their row holds under the environment, only the record was missing), carrying the facts the read observed, then counts the owners of the queue whose newest record holds under the pin including the facts. `observe({names})` observes every owner once: it publishes the pin and the global parts of a read of all of them and the records of the owners whose newest record does not hold under that pin; the facts of the read decide alone (an owner the read derived has the new digest of its own files, so its old record no longer holds), no list of derived owners is consulted. `sealed()` pins the environment of the sealed manifest with the facts of the newest published pin, or answers undefined. `observe` publishes the pin and the records of a slice it has read even when the signal aborted meanwhile (the read was paid for), and takes `slice` and `progress` to observe in slices and `first`, the result of a read of exactly `names` that was made already (used instead of reading them again when the observation is not sliced). */
export function createOverlayVerifierV1({read,records,pins,parts,implementation,sealed,by,now=Date.now}){
 let last;
 const pinned=async(result,base,signal)=>{
  const document=await pins.put({manifest:result.current.manifest,identity:result.current.manifest.identity,base:result.base??base??-1,facts:result.facts,head:result.overlay,by,signal});
  if(document)await publishPartsOfManifestV1({store:parts,manifest:result.current.manifest,facts:result.facts,by,now,signal});
  return document&&pinOfDocumentV1(document);
 };
 const pin=async()=>last??=await sealed();
 const stop=(failed,total,done,cancelled)=>({published:0,failed,cancelled,done,total});
 async function verify({queue,signal,progress,say}){
  const total=queue.length,failed=[];
  if(signal?.aborted)return stop(failed,total,0,true);
  const fail=reason=>{for(const name of queue){failed.push({name,reason});say?.("failed",{name,reason});}return stop(failed,total,total,false);};
  let result;
  try{result=await read(queue,signal);}
  catch(error){
   if(signal?.aborted){say?.("cancelled",{done:0,total});return stop(failed,total,0,true);}
   return fail(String(error?.message??error));
  }
  const next=await pinned(result,undefined);
  if(!next)return fail("environment");
  last=next;
  const owners=result.current.manifest.owners,rows={};
  for(const name of queue)if(owners[name])rows[name]=owners[name];
  await publishOwnerRowsV1({owners:rows,index:next.index,implementation,store:records,facts:next.facts,at:now(),by});
  const{heads}=await records.heads(queue);let published=0;
  for(const name of queue){
   const head=heads.get(name)?.[0];
   if(head&&ownerRecordHoldsV1(head,next.index,implementation,next.facts)){published++;say?.("verified",{name,id:head.id.slice(0,8)});}
   else{const reason=rows[name]?"unrecorded":"absent";failed.push({name,reason});say?.("failed",{name,reason});}
  }
  await progress?.({phase:"owners",done:total,total});
  if(signal?.aborted)say?.("cancelled",{done:published,total});
  return{published,failed,cancelled:signal?.aborted===true,done:total,total};
 }
 async function observe({names,signal,slice,progress,first}){
  const size=slice>0?slice:Math.max(names.length,1);let open=0,published=0,observed=0;
  const outcome=()=>({open,published,observed});
  for(let at=0;at<Math.max(names.length,1);at+=size){
   signal?.throwIfAborted();
   const chunk=names.slice(at,at+size),result=first&&at===0&&size>=names.length?first:await read(chunk,signal),next=await pinned(result,undefined);
   if(!next)return outcome();
   last=next;
   const owners=result.current.manifest.owners,{heads}=await records.heads(chunk),stale=chunk.filter(name=>owners[name]&&!(heads.get(name)?.[0]&&ownerRecordHoldsV1(heads.get(name)[0],next.index,implementation,next.facts)));
   const out=await publishOwnerRowsV1({owners:Object.fromEntries(stale.map(name=>[name,owners[name]])),index:next.index,implementation,store:records,facts:next.facts,at:now(),by});
   open+=stale.length;published+=out.published;observed+=chunk.length;
   await progress?.({phase:"owners",done:observed,total:names.length});
  }
  return outcome();
 }
 return Object.freeze({pin,verify,observe});
}

/** 🏁️ The whole read as a verifier run: answers from the owner records that hold, derives only the owners whose records do not (the ones live commands wait for first), publishes each finished owner at once and never restarts on an edit that moved other owners. A registry fault of an owner (`adopt(reason)` repairs the registry rows the fault names and says whether it changed one) re-runs only the owners that failed, not the read: a registry move costs the owners it names. The files of every owner are observed once at the start by an overlay read of all owners (`observe`: the pin with the facts of every owner, the global parts of the environment and the records of the owners whose record does not hold under it), the loop then derives what is left; there is no read at the end because the facts alone decide, and `observeFirst` false skips that observation (the loop then trusts the pin it finds); a read ends `confirmed` when its loop completed without failed owners: the records carry their facts, a second run starts from the newest pin and a reader needs no read at all. Ends like `runVerifierLoopV1`; `attempts` counts the loop runs. `observeSlice` observes the owners in slices of that many owners (a pin and the records of a slice are published before the next slice starts, so memory stays bounded by the slice and a cancelled observation keeps its finished slices); `observed` (as a read result of exactly the names) is observed without reading again; a cancellation during the observation ends `cancelled` with `observed` counting the owners observed. */
export async function runWholeReadV1({read,records,pins,parts,names,wanted,implementation,by,now,signal,progress,say,batch=64,adopt,attempts=8,audit,sealed,observeFirst=true,observeSlice,observed:preread}){
 const fresh=async()=>{
  const manifest=(await read([],signal)).current.manifest,pin=pinOfManifestV1(manifest),newest=await pins.newest({signal});
  if(!pin)return undefined;
  return newest&&newest.identity===manifest.identity?{...pin,facts:name=>newest.facts[name]}:pin;
 };
 const world=createOverlayVerifierV1({read,records,pins,parts,implementation,by,now,sealed:sealed??fresh});
 let published=0,run=0,out,observed=0;
 if(observeFirst){
  const list=await names();
  try{const seen=await world.observe({names:list,signal,slice:observeSlice,first:preread,progress:async row=>{observed=row.done;await progress?.(row);}});published+=seen.published;}
  catch(error){
   if(!signal?.aborted)throw error;
   say?.("cancelled",{done:0,total:list.length});
   return Object.freeze({reason:"cancelled",rounds:0,published,failed:[],drifted:[],usable:0,total:list.length,observed,attempts:0,confirmed:false});
  }
 }
 for(;;){
  out=await runVerifierLoopV1({records,names,pin:world.pin,wanted,verify:world.verify,implementation,by,now,signal,progress,say,batch,audit});
  published+=out.published;run++;
  if(out.reason!=="complete"||run>=attempts||!out.failed.length)break;
  let adopted=false;
  if(adopt)for(const row of out.failed)adopted=await adopt(row.reason)||adopted;
  if(!adopted)break;
 }
 return Object.freeze({...out,published,observed,attempts:run,confirmed:out.reason==="complete"&&out.failed.length===0});
}
