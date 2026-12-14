import {expect, test} from "bun:test";
import {createHash} from "node:crypto";
import Ajv from "ajv";
import laws from "./receiver.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "../../../../../🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🧾️commit-witness/🧪️tests/🔣️.json" with {type:"json"};
import {BrowserActorActionMailboxV1} from "../../📮️requests/🟦️.ts";
import {CommitWitnessReceiversV1} from "../📥️receiver/🟦️.ts";
const hash=async(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const owner={scope:{spaceId:"s",documentId:"d"},verifiedSurfaceId:"v",appChannelVersion:25 as const,activationGeneration:"1",instanceId:0,surfaceRevision:1,actionSequence:1};
const request={...owner,kind:"browser-actor-action" as const,payload:{kind:"app-command" as const,bytes:[1]}};
const result={...owner,kind:"browser-actor-action-result" as const,outcome:"guest-applied" as const,mutationCount:0,commit:null,hostEffects:[],historyPatches:[],started:{operationId:"17",generation:"4"}};
const [fragment,terminal]=fixture.valid;
test("neutral receiver laws validate independently",()=>{const validate=new Ajv({strict:false}).compile(schema);for(const law of laws)expect(validate(law)).toBe(true);expect(validate({...laws[0],unexpected:1})).toBe(false);});
test("post-reply witness follows exact owner, birth and contiguous fragments",async()=>{
 const r=new CommitWitnessReceiversV1(hash,1);const held=r.reserve(request);expect(r.started({...result,actionSequence:2})).toBe(false);expect(r.fragment(owner,fragment)).toBe(false);expect(r.started(result)).toBe(true);expect(r.started(result)).toBe(false);expect(r.fragment({...owner,instanceId:1},fragment)).toBe(false);expect(r.fragment(owner,{...fragment,generation:"5"})).toBe(false);expect(r.fragment(owner,fragment)).toBe(true);expect(await r.terminal(owner,terminal)).toBe(true);expect((await held.result).items).toHaveLength(1);expect(await r.terminal(owner,terminal)).toBe(false);
});
test("bounded reservations cancel and retire without accepting stale pages",async()=>{
 const r=new CommitWitnessReceiversV1(hash,1),a=r.reserve(request);expect(()=>r.reserve({...request,actionSequence:2})).toThrow();a.cancel();await expect(a.result).rejects.toThrow();expect(r.started(result)).toBe(false);const b=r.reserve({...request,actionSequence:2});r.close();await expect(b.result).rejects.toThrow();expect(()=>r.reserve(request)).toThrow();
});

test("mailbox holds receiver beyond action reply and retires on disconnect",async()=>{
 let held!:ReturnType<BrowserActorActionMailboxV1["reserveCommitWitness"]>;let issued:any;
 const mailbox=new BrowserActorActionMailboxV1(request=>{issued=request;held=mailbox.reserveCommitWitness(request);});
 const action=mailbox.dispatchCommand(owner as any,{address:{commandId:"c",owner:{plugin:"p"}},arguments:{}} as any,{} as any);
 expect(()=>mailbox.reserveCommitWitness(issued)).toThrow();expect(mailbox.settle({...result,...issued,payload:undefined})).toBe(false);
 const {payload,...actual}=issued;expect(mailbox.settle({...actual,...result})).toBe(true);await action;
 expect(mailbox.receiveCommitWitnessFragment(actual,fragment)).toBe(true);expect(await mailbox.receiveCommitWitnessTerminal(actual,terminal)).toBe(true);expect((await held.result).items).toHaveLength(1);
 let second!:ReturnType<BrowserActorActionMailboxV1["reserveCommitWitness"]>;
 const other=new BrowserActorActionMailboxV1(request=>{second=other.reserveCommitWitness(request);});
 const pending=other.dispatchCommand(owner as any,{address:{commandId:"c",owner:{plugin:"p"}},arguments:{}} as any,{} as any);const outcomes=Promise.allSettled([pending,second.result]);other.close("closed");expect((await outcomes).map(x=>x.status)).toEqual(["rejected","rejected"]);
});

test("cancellation wins a pending digest and rejected starts close only their own reservation",async()=>{
 let release!:(value:string)=>void;const r=new CommitWitnessReceiversV1(()=>new Promise(resolve=>{release=resolve;}),2);
 const a=r.reserve(request);const cancelled=a.result.catch(e=>e.message);expect(r.started(result)).toBe(true);expect(r.fragment(owner,fragment)).toBe(true);const terminalPending=r.terminal(owner,terminal);a.cancel();release(terminal.sha256!);expect(await terminalPending).toBe(false);expect(await cancelled).toContain("cancelled");
 const request2={...request,actionSequence:2};const b=r.reserve(request2);const failed=b.result.catch(e=>e.message);
 const {started,...withoutStarted}=result;expect(r.started({...withoutStarted,actionSequence:2,outcome:"rejected",reason:"refused"})).toBe(true);expect(await failed).toContain("did not start");expect(()=>r.reserve(request)).toThrow();
});

test("opt-in subscriber reserves only during the exact command send",async()=>{
 const key=Symbol.for("semio.browser.actor.commit-witness.v1");let issued:any,held:any,calls=0;
 Reflect.set(globalThis,key,(request:any,reserve:any)=>{calls++;held=reserve();issued=request;});
 const box=new BrowserActorActionMailboxV1(()=>{});try{const action=box.dispatchCommand(owner as any,{address:{commandId:"c",owner:{plugin:"p"}},arguments:{}} as any,{} as any);const pending=Promise.allSettled([action,held.result]);expect(calls).toBe(1);expect(()=>box.reserveCommitWitness(issued)).toThrow();box.close("closed");expect((await pending).map(x=>x.status)).toEqual(["rejected","rejected"]);}finally{Reflect.deleteProperty(globalThis,key);}
});
