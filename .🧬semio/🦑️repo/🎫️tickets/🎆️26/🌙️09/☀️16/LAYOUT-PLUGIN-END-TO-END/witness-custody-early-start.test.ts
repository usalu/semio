import {expect, mock, test} from "bun:test";

mock.module("@semio-tech/framework/browser-bundle/action-handoff",()=>({
 browserActorActionOwnerMatchesV1:(a:any,b:any)=>a.actionSequence===b.actionSequence&&a.instanceId===b.instanceId&&a.activationGeneration===b.activationGeneration,
 parseBrowserActorActionRequestV1:(x:any)=>x,parseBrowserActorActionResultV1:(x:any)=>x,
 parseBrowserActorOperationStartV1:(x:any)=>{if(!x||!/^([1-9][0-9]*)$/.test(x.operationId)||!/^([1-9][0-9]*)$/.test(x.generation))throw Error("invalid birth");return x;},
}));
mock.module("@semio-tech/framework-actor/wire-turn",()=>({TYPED_OPERATION_LANE_COMMIT_WITNESS:17}));
const path=`${process.cwd()}/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️commit-witness/🟦️.ts`;
const {WorkerWitnessReceiversV1}=await import(path);
const owner={actionSequence:1,instanceId:0,activationGeneration:"1",payload:{kind:"app-command"}};

test("issued late birth is exact, idempotent and wakes a cancelled owner",()=>{
 const child={},wake:any[]=[];const r=new WorkerWitnessReceiversV1(1,30000,(o:any,c:any)=>wake.push([o.actionSequence,c]));r.reserve(owner,child);expect(r.markDispatched(owner,child)).toBe(true);r.cancel(owner);expect(wake).toEqual([[1,child]]);expect(r.retirementIdentity(owner,child)).toBeNull();
 expect(r.bindStarted({...owner,instanceId:1},child,{operationId:"7",generation:"2"})).toBe(false);expect(r.bindStarted(owner,{}, {operationId:"7",generation:"2"})).toBe(false);expect(r.bindStarted(owner,child,{operationId:"07",generation:"2"})).toBe(false);
 expect(r.bindStarted(owner,child,{operationId:"7",generation:"2"})).toBe(true);expect(wake).toEqual([[1,child],[1,child]]);expect(r.bindStarted(owner,child,{operationId:"7",generation:"2"})).toBe(true);expect(r.bindStarted(owner,child,{operationId:"7",generation:"3"})).toBe(false);expect(r.retirementIdentity(owner,child)).toEqual({birth:{operationId:"7",generation:"2"},token:null});r.cancel(owner);expect(wake).toEqual([[1,child],[1,child],[1,child]]);r.close();
});

test("timeout wakes the owner and a subsequently captured birth wakes it again",async()=>{
 const child={},wake:any[]=[];const r=new WorkerWitnessReceiversV1(1,5,(o:any,c:any)=>wake.push([o.actionSequence,c]));r.reserve(owner,child);r.markDispatched(owner,child);await new Promise(resolve=>setTimeout(resolve,20));expect(wake).toEqual([[1,child]]);expect(r.bindStarted(owner,child,{operationId:"7",generation:"2"})).toBe(true);expect(wake).toEqual([[1,child],[1,child]]);r.close();
});
