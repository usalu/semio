import { refuseBuildV1 } from "../../../../📖️texts/🟦️.ts";
import{assembleOwnerViewV1,auditSampleV1,verifierQueueV1,verifyOwnersV1}from"../🟨️.mjs";

/** 🔁️ The verifier loop that replaces the whole read: every round pins the environment (and the facts the pin observed) again, derives the owners that do not hold (the ones live commands wait for first, then the stale ones, then the missing ones) in batches of `batch`, publishes each record at once and starts over from the published records, so an edit of the environment or the code between two rounds only queues the owners it moved and nothing a round finished is ever derived again; there is no custody of the whole workspace and a killed or cancelled loop loses nothing it published. It ends `complete` when no owner is left to derive (owners that failed are listed and not retried in the same run), `cancelled` on the signal, `no-pin` when no environment can be pinned. With `audit.count` a complete loop re-derives the `count` records verified longest ago and names the owners whose record changed (`drifted`): the recorder under-reported their reads. `verify` replaces the owner-by-owner kernel (default `verifyOwnersV1`) by a function with the same input and result that derives the whole queue its own way (an overlay read whose waves publish), so `derive` is then unused; `assemble(heads,index,names,facts)` defaults to one implementation id; pass the per-language assembler of the components to use their ids. */
export async function runVerifierLoopV1({records,names,pin,wanted=()=>[],derive,verify=verifyOwnersV1,implementation,assemble,by,now=Date.now,signal,progress,say,batch=64,audit}){
 if(!Number.isSafeInteger(batch)||batch<1)throw refuseBuildV1("invalid","graph.positive-batch-size-required");
 const view=(heads,index,list,facts)=>assemble?assemble(heads,index,list,facts):assembleOwnerViewV1({heads,index,implementation,names:list,facts}),skip=new Set(),failed=[],drifted=[];
 let published=0,rounds=0,last;
 const finish=reason=>Object.freeze({reason,rounds,published,failed,drifted,usable:last?.usable??0,total:last?.total??0});
 for(;;){
  if(signal?.aborted)return finish("cancelled");
  const current=await pin();
  if(!current)return finish("no-pin");
  const list=await names();if(signal?.aborted)return finish("cancelled");const{heads}=await records.heads(list,{signal});last=view(heads,current.index,list,current.facts);
  const queue=verifierQueueV1(last,await wanted()).filter(name=>!skip.has(name));
  if(!queue.length){
   if(audit?.count>0&&!audit.done){
    audit.done=true;const sample=auditSampleV1(last,audit.count),before=new Map(last.chosen.map(record=>[record.name,record.id+record.fragment]));
    const out=await verify({queue:sample,derive,store:records,index:current.index,implementation:current.implementation??implementation,by,now,signal,progress,say});
    published+=out.published;failed.push(...out.failed);
    if(out.cancelled)return finish("cancelled");
    const{heads:after}=await records.heads(sample,{signal});
    for(const name of sample){const head=after.get(name)?.[0];if(head?.id+head?.fragment!==before.get(name))drifted.push(name);}
    continue;
   }
   return finish("complete");
  }
  const out=await verify({queue:queue.slice(0,batch),derive,store:records,index:current.index,implementation:current.implementation??implementation,by,now,signal,progress,say});
  published+=out.published;rounds++;
  for(const row of out.failed){failed.push(row);skip.add(row.name);}
  if(out.cancelled)return finish("cancelled");
 }
}
