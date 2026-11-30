import{ownerRecordHoldsV1,publishOwnerRowsV1}from"../../🟨️.mjs";
import{pinOfDocumentV1}from"../../📌️env-pins/🟨️.mjs";
import{pinOfManifestV1}from"../../🪞️reader/🟨️.mjs";
import{runVerifierLoopV1}from"../🟨️.mjs";

/** 🫧️ The verifier kernel of the whole read and the environment it pins: `read(names, signal)` is one private overlay read of the closure of `names` (no custody, no seal) whose waves publish a record per finished owner; it answers the manifest the owners were derived under, `base` (the sealed generation it started from) and `facts` (the digest of the observation rows of the owners it read). Every read publishes its pin in `pins` (environment, base, and the facts merged over the facts of the pin before it, which do not depend on the environment), so the next round pins exactly that environment and an edit between two rounds only queues the owners it moved, and readers serve under it. `verify` has the shape of `verifyOwnersV1`: it also publishes the owners of the queue that the read carried unchanged (their row holds under the environment, only the record was missing), carrying the facts the read observed, then counts the owners of the queue whose newest record holds under the pin including the facts. `confirm({names})` observes every owner once: it publishes the pin of a read of all of them and the records of the owners the read derived (`built.dirty`: their own files moved) and of those whose newest record does not hold under it (no record carried their facts). `sealed()` pins the environment of the sealed manifest with the facts of the newest published pin, or answers undefined. */
export function createOverlayVerifierV1({read,records,pins,implementation,sealed,by,now=Date.now}){
 let last;
 const pinned=async(result,base,signal)=>{
  const document=await pins.put({manifest:result.current.manifest,identity:result.current.manifest.identity,base:result.base??base??-1,facts:result.facts,by,signal});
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
  const next=await pinned(result,undefined,signal);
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
 async function confirm({names,signal}){
  const result=await read(names,signal),next=await pinned(result,undefined,signal);
  if(!next)return{dirty:0,published:0};
  last=next;
  const owners=result.current.manifest.owners,{heads}=await records.heads(names,{signal}),dirty=new Set(result.current.manifest.built?.dirty??[]),open=names.filter(name=>owners[name]&&(dirty.has(name)||!(heads.get(name)?.[0]&&ownerRecordHoldsV1(heads.get(name)[0],next.index,implementation,next.facts))));
  const out=await publishOwnerRowsV1({owners:Object.fromEntries(open.map(name=>[name,owners[name]])),index:next.index,implementation,store:records,facts:next.facts,at:now(),by,signal});
  return{dirty:open.length,published:out.published};
 }
 return Object.freeze({pin,verify,confirm});
}

/** 🏁️ The whole read as a verifier run: answers from the owner records that hold, derives only the owners whose records do not (the ones live commands wait for first), publishes each finished owner at once and never restarts on an edit that moved other owners. A registry fault of an owner (`adopt(reason)` repairs the registry rows the fault names and says whether it changed one) re-runs only the owners that failed, not the read: a registry move costs the owners it names. Files of an owner are observed by an overlay read of all owners, so a complete loop ends with one `confirm` read: it publishes the pin with the facts of every owner and the records of the owners whose newest record does not hold under it, and the read ends `confirmed` when that adds nothing; the records then carry their facts, a second run starts from the newest pin and a reader needs no read at all. Ends like `runVerifierLoopV1`; `attempts` counts the loop runs. */
export async function runWholeReadV1({read,records,pins,names,wanted,implementation,by,now,signal,progress,say,batch=64,adopt,attempts=8,audit,sealed}){
 const fresh=async()=>{
  const manifest=(await read([],signal)).current.manifest,pin=pinOfManifestV1(manifest),newest=await pins.newest({signal});
  if(!pin)return undefined;
  return newest&&newest.identity===manifest.identity?{...pin,facts:name=>newest.facts[name]}:pin;
 };
 const world=createOverlayVerifierV1({read,records,pins,implementation,by,now,sealed:sealed??fresh});
 let published=0,run=0,out,confirmed=false;
 for(;;){
  out=await runVerifierLoopV1({records,names,pin:world.pin,wanted,verify:world.verify,implementation,by,now,signal,progress,say,batch,audit});
  published+=out.published;run++;
  if(out.reason!=="complete"||run>=attempts)break;
  if(out.failed.length){
   let adopted=false;
   if(adopt)for(const row of out.failed)adopted=await adopt(row.reason)||adopted;
   if(!adopted)break;
   continue;
  }
  const seen=await world.confirm({names:await names(),signal});
  published+=seen.published;
  if(seen.published===0){confirmed=true;break;}
 }
 return Object.freeze({...out,published,attempts:run,confirmed});
}
