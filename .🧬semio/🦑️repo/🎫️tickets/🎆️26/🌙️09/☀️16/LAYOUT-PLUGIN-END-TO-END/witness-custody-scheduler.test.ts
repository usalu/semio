import {expect, test} from "bun:test";

const modulePath = `${process.cwd()}/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️commit-witness/🛑️scheduler/🟦️.ts`;
const {WitnessRetirementScheduler} = await import(modulePath);
const owner = {scope:{spaceId:"s",documentId:"d"},verifiedSurfaceId:"v",appChannelVersion:26,activationGeneration:"1",instanceId:0,surfaceRevision:1,actionSequence:1};
const sleep = () => new Promise(resolve => setTimeout(resolve, 40));

test("exact late cancellation is scheduled off-lane and finishes only after guest acknowledgement",async()=>{
 const child={},abort=new AbortController(),calls:string[]=[];let live=true,inside=true;
 const session={child,abort,witnessRetirementIdentity:(candidate:typeof owner,actual:object)=>live&&actual===child&&candidate.actionSequence===1?{birth:{operationId:"7",generation:"2"},token:null}:null};
 const transport={step:async (_owner:typeof owner,_child:object,action:string)=>{expect(inside).toBe(false);calls.push(action);if(action==="ack")live=false;return {status:action==="request"?"pending":action==="poll"?"ready":"acknowledged"};},release:async()=>{calls.push("release");return true;}};
 const scheduler=new WitnessRetirementScheduler(session,transport);scheduler.wake(owner,{});scheduler.wake(owner,child);expect(calls).toEqual([]);inside=false;await sleep();expect(calls).toEqual(["request","poll","ack","release"]);abort.abort();
});

test("unconfirmed transport is bounded and retains custody for an explicit later wake",async()=>{
 const child={},abort=new AbortController();let calls=0;
 const session={child,abort,witnessRetirementIdentity:()=>({birth:{operationId:"7",generation:"2"},token:null})};
 const transport={step:async()=>{calls++;return null;},release:async()=>true};
 const scheduler=new WitnessRetirementScheduler(session,transport);scheduler.wake(owner,child);await new Promise(resolve=>setTimeout(resolve,100));expect(calls).toBe(16);await sleep();expect(calls).toBe(16);scheduler.wake(owner,child);await new Promise(resolve=>setTimeout(resolve,100));expect(calls).toBe(32);abort.abort();
});
