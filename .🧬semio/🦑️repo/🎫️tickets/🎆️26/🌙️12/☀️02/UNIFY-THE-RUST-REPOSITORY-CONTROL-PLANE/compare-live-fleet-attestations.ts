import {readAttestationsV1,type FleetAttestationV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🟦️.ts";
import {readNativeFleetV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/🦀️native/🟦️.ts";
import type {FleetAttestationFrameV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/🩺️attestations/🟦️.ts";
import {deepEqual,ok} from "node:assert/strict";
import {createHash} from "node:crypto";

const [store,executable]=process.argv.slice(2) as [string,string];
const signal=AbortSignal.timeout(15000),docs=new Map<string,FleetAttestationV1>();
let origins=0,sealed=false;
const work=readNativeFleetV1<FleetAttestationFrameV1>({executable,section:"replica-lag",store,nowMs:Date.now(),signal,attestations:true},frame=>{
 if(frame.type==="attestation-origins")origins=frame.origins.length;
 if(frame.type==="attestations-complete")sealed=frame.complete;
 if(frame.type==="attestation"){
  deepEqual(createHash("sha256").update(frame.document).digest("hex"),frame.digest);
  const row: FleetAttestationV1=JSON.parse(frame.document);
  docs.set(frame.origin,frame.older?{...row,legacy:true}:row);
 }
});
const [expected,lagComplete]=await Promise.all([readAttestationsV1(store,signal),work]);
ok(sealed,"native source did not complete its attestation observations");
let same=0,advanced=0;
for(const [origin,record] of docs){
 const oracle=expected[origin];
 if(oracle===undefined||record.hlc!==oracle.hlc){advanced++;continue;}
 deepEqual(record,oracle);
 same++;
}
console.log(JSON.stringify({origins,validated:docs.size,exactOnSameRevision:same,changedDuringRead:advanced,lagComplete}));
