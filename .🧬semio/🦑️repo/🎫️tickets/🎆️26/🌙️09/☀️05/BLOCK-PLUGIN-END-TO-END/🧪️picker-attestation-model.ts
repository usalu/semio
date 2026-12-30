import { isDeepStrictEqual } from "node:util";
import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { PickerActionRegistry } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️original-media/action-owner.ts";
import { SignedOriginalMediaOwner } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️original-media/🟦️.ts";
import { registerPickerCustody } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️original-media/custody.ts";
import { encodeBrowserActorHostEffectV1, decodeBrowserActorHostEffectsV1 } from "@semio-tech/framework/browser-bundle/action-handoff/publication";
import { encodePackValue } from "@semio-tech/framework/packs";
const fixture=JSON.parse(readFileSync(new URL("./🧫️picker-attestation.json",import.meta.url),"utf8"));
const child={}, active={child,activationGeneration:12n,closed:false};
const registry=new PickerActionRegistry(()=>active,(_child,action)=>action.appId==="block"&&action.actionId==="openImportMesh");
for(const sequence of [4,9]) registry.issue(child,{activationGeneration:12n,sequence,instanceId:0,documentId:"doc",surfaceId:"world",appId:"block",windowKindId:"world",windowId:"world",actionId:"openImportMesh"});
for(const sequence of [4,9]) {
 const loan={kind:240,maximumFileBytes:8192,loan:{operationId:sequence.toString(16).padStart(16,"0"),generation:"0000000000000001",instanceId:0,documentId:"doc",baseRevision:"00".repeat(32)}};
 const owner=new SignedOriginalMediaOwner("doc",()=>({child,bindingGeneration:12n,closed:false}));
 const step=async(event:any,observe:(value:any)=>void)=>{if(!event)return; const phase=event.val.control.tag; observe({kind:0,originalMediaAck:{loan:loan.loan,owner:0n,seq:9n,kind:loan.kind,extent:0,phase,result:"accepted",custody:phase==="custody-page"?{activationGeneration:12n,actionSequence:BigInt(sequence)}:undefined}});};
 await registerPickerCustody(loan,"doc",child,9n,registry,owner,step);
 assert.equal(owner.verify(loan).actionSequence,sequence);
 const effect=encodeBrowserActorHostEffectV1({tag:"request-file-open",val:{req:1n,params:{accept:".gltf",importAction:"importMesh",multiple:false,args:{tag:"some",val:encodePackValue({originalMedia:loan})}}}});
 const decoded:any=decodeBrowserActorHostEffectsV1([effect])[0]; assert.deepEqual(decoded.requestFileOpen.args.originalMedia,loan);
 for(const row of fixture.cases.filter((item:any)=>item.originSequence===sequence)) {
   const hypothetical={effectIndex:row.effectIndex,generation:row.generation??fixture.generation,document:row.document??fixture.document,originSequence:sequence,loan:row.alterLoan?{...loan,maximumFileBytes:loan.maximumFileBytes-1}:loan};
   const accepted=!row.missing && hypothetical.effectIndex===0 && hypothetical.generation===fixture.generation && hypothetical.document===fixture.document && isDeepStrictEqual(hypothetical.loan,decoded.requestFileOpen.args.originalMedia);
   assert.equal(accepted,row.accepted,row.case);
 }
}
console.log("actual custody matches direct and deferred origin; proposed sidecar model rejects foreign occurrence/document/generation");
