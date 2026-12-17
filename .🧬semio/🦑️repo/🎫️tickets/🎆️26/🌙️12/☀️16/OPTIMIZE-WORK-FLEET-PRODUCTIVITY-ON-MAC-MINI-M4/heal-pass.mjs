import {meshCallV1,meshDirectoryV1,meshReadStoreV1,meshSchemaV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs";
import {healPolicyV1,healRoundV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🟨️.mjs";
const store="/Users/Shared/semio-store",dry=process.argv[2]==="dry",self="g1-server",directory=meshDirectoryV1();
const read=meshReadStoreV1(store);
const call=async input=>dry&&!["status","ping"].includes(input.verb)?{status:0,answer:{ok:true,result:{dry:true}}}:meshCallV1(input);
const round=await healRoundV1({storeRoot:store,self,directory,roster:read.roster,revocations:read.revocations,originKeys:read.originKeys,call,policy:{...healPolicyV1,assignees:99,maximumPerHour:60},settleMs:50,log:row=>console.log(row.outcome,row.peer,row.action,row.notice.en)});
console.log(JSON.stringify({targets:round.targets.map(t=>({origin:t.origin,reachable:t.reachable,stopped:(t.status?.stopped??[]).map(r=>r.comm+":"+r.stoppedForMs),orphans:t.status?.orphans,disk:t.status?.diskFreeBytes,attestAge:t.attest?.ageMs,err:t.error&&String(t.error).slice(0,80)})),unmeshed:round.unmeshed.map(u=>u.originId)},null,0));
