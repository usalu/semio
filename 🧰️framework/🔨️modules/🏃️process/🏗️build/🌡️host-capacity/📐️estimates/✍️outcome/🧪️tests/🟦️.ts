/** 🧪 Projects the neutral outcome corpus through the retained learning owner. */
import {expect, test} from "bun:test";
import {emptyHostEstimateStoreV1,hostRunAfterNeedV1,learnableHostLineageV1,learnableHostRunV1} from "../../🟦️.ts";
import {readHostCapacityPolicyV1} from "../../../📏️decision/🟦️.ts";
import {recordHostPhasesV1,type HostPhasedRunV1} from "../../../🪜️phases/🟦️.ts";
import decision from "../../../🧪️tests/🧫️fixtures/🔣️.json";
import estimates from "../../../🧪️tests/📐️estimates/🧫️fixtures/🔣️.json";
import vectors from "./🔣️.json";

const policy=readHostCapacityPolicyV1({...decision.policy,estimates:{...estimates.policy,phaseReferenceMegabytes:1024}});
for(const {name,event,samples} of vectors)test(name,()=>{
 const status=event.status as "ok"|"failed"|"cancelled";
 const run=hostRunAfterNeedV1({...event,status},event.needMegabytes);
 const lineage=(event as {lineage?:readonly string[]}).lineage,store=learnableHostRunV1(status,run)&&run.peakMegabytes>0&&(lineage===undefined||learnableHostLineageV1(event.operation,status,lineage,event as {needMegabytes?:number}))
   ? recordHostPhasesV1(policy,emptyHostEstimateStoreV1(),(event as {lineage?:readonly string[]}).lineage??[event.operation],event.operation,event.defaultMegabytes,{...run,keepPeak:true} as HostPhasedRunV1)
   : emptyHostEstimateStoreV1();
 expect<unknown>(Object.fromEntries(Object.entries(store.classes).map(([name,value])=>[name,value.samples]))).toEqual(samples);
});
