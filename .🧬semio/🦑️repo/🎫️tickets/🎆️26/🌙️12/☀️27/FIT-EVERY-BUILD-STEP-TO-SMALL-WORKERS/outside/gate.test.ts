/** 🚶️ Contract: a request leaves the queue for the small program only when it is the first of its command, holds nothing and can come back; a command ends for a caller that is gone only when its output is lost too. The cases are language-neutral; a third-party validator checks them and the ticket.
 * @see ../🟦️.ts
 * @see ./🔣️.json */
import Ajv from "ajv";
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,readdirSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1,type HostCapacityOptionsV1} from "../../../🟦️.ts";
import decisionFixture from "../../../🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {HOST_OUTSIDE_POLICY_V1,hostCallerGoneV1,hostOfferForLaterV1,hostOutsideAllowedV1,hostOutsideCommandV1,hostOutsideRequestV1,hostRequestAtItsPlaceV1,hostSinceTextV1,HostQueueLeftErrorV1,hostQueueTicketOfV1,installHostQueuePortV1,leavesHostQueueV1,hostQueueTicketFromTextV1,type HostQueuePortV1} from "../🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

const ajv=new Ajv({strict:false}),check=(name:"Ticket"|"LeaveCase"|"CallerCase",value:unknown)=>{const validate=ajv.compile({...schema,$id:schema.$id+"/"+name+Math.random(),$ref:"#/definitions/"+name});expect(validate(value),JSON.stringify(validate.errors)).toBe(true);};
const base=readHostCapacityPolicyV1(decisionFixture.policy),policy=readHostCapacityPolicyV1({...decisionFixture.policy,wait:{...decisionFixture.policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0}});
const roots:string[]=[];afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
/** ⏱️ The options of a request that finds no room. Its clock says that the declared time has passed as soon as it stands in the queue, and it ends 1.3 s after that, so a loaded machine changes nothing. */
const waiting=(over:Partial<HostCapacityOptionsV1>={}):HostCapacityOptionsV1=>{
 const directory=mkdtempSync(join(tmpdir(),"hq-")),end=new AbortController();roots.push(directory);let stands=false;
 const queued=():boolean=>{if(!stands){try{stands=readdirSync(join(directory,"queue")).some(name=>name.endsWith(".json"));}catch{}if(stands)setTimeout(()=>end.abort(),1300);}return stands;};
 return{directory,policy,request:{id:newHostCapacityIdV1(),operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:8000,minimumMegabytes:8000,perJobMegabytes:0,cpuPerJob:1},control:{signal:AbortSignal.any([end.signal,AbortSignal.timeout(20000)]),remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined},environment:{LANG:"en_US.UTF-8"},write:()=>undefined,
  now:()=>queued()?Date.now()+HOST_OUTSIDE_POLICY_V1.leaveAfterMilliseconds:Date.now(),
  sample:async()=>({host:{version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:1000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null},swappedOutMegabytes:0}),...over};
};

test("who leaves the queue, and for whom nobody waits any more",()=>{
 for(const row of cases.leave){check("LeaveCase",row);expect({name:row.name,leaves:leavesHostQueueV1(row.facts)}).toEqual({name:row.name,leaves:row.leaves});}
 for(const row of cases.caller){check("CallerCase",row);expect({name:row.name,ends:hostCallerGoneV1(row)}).toEqual({name:row.name,ends:row.ends});}
});

test("only commands that read nothing from their input may be started again",()=>{for(const row of cases.commands)expect({argv:row.argv,again:hostOutsideCommandV1(row.argv,cases.filled)}).toEqual(row);});

test("the list of commands is the switch: empty, and then no command goes outside, or the whole declared one",()=>{
 const listed:readonly (readonly string[])[]=HOST_OUTSIDE_POLICY_V1.commands;const states:readonly(readonly(readonly string[])[])[]=[[],cases.filled];expect(states).toContainEqual(listed);
 for(const row of cases.commands){expect(hostOutsideCommandV1(row.argv,[])).toBe(false);expect(hostOutsideCommandV1(row.argv)).toBe(listed.length>0&&row.again);}
});

test("waiting outside gives the three fullest Macs of 1 January back two thirds of what their waiting calls held",()=>{
 const before=cases.macs.rows.reduce((sum,row)=>sum+row.heldMegabytes,0),after=cases.macs.rows.reduce((sum,row)=>sum+row.calls*cases.macs.smallMegabytes,0);
 expect(before).toBe(6830);expect(before-after).toBeGreaterThan(before*2/3);
});

test("a request nobody can wait for outside waits in place, one that can leaves with its ticket and no row in the queue, also after an earlier one has ended, and one beside another or of a command that has started waits in place",async()=>{
 const stays=waiting();await expect(withHostCapacityV1(stays,async()=>0)).rejects.not.toBeInstanceOf(HostQueueLeftErrorV1);
 const withdraw=installHostQueuePortV1(),options=waiting({session:{address:"0123456789ab.claude",weight:2}}),error=await withHostCapacityV1(options,async()=>0).then(()=>undefined,(failure:unknown)=>failure),ticket=hostQueueTicketOfV1(Error("wrapped",{cause:error}))!;
 expect(error).toBeInstanceOf(HostQueueLeftErrorV1);check("Ticket",ticket);
 expect({request:ticket.request,directory:ticket.directory,session:ticket.session}).toEqual({request:options.request,directory:options.directory,session:{address:"0123456789ab.claude",weight:2}});
 expect(hostQueueTicketFromTextV1(JSON.stringify(ticket))).toEqual(ticket);expect(readdirSync(join(options.directory,"queue"))).toEqual([]);expect(readdirSync(join(options.directory,"grants"))).toEqual([]);
 await expect(withHostCapacityV1(waiting(),async()=>0)).rejects.toBeInstanceOf(HostQueueLeftErrorV1);
 const first=new AbortController(),outcome=(row:HostCapacityOptionsV1)=>withHostCapacityV1(row,async()=>0).then(()=>undefined,(failure:unknown)=>failure),until=(signal:AbortSignal):Partial<HostCapacityOptionsV1>=>({control:{signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined}});
 const beside=outcome(waiting(until(first.signal)));expect(await outcome(waiting()),"beside another request").not.toBeInstanceOf(HostQueueLeftErrorV1);
 const alone=outcome(waiting(until(AbortSignal.timeout(10000))));await Bun.sleep(500);first.abort();expect(await beside).not.toBeInstanceOf(HostQueueLeftErrorV1);expect(await alone,"alone once the other has ended").toBeInstanceOf(HostQueueLeftErrorV1);
 withdraw();const started=installHostQueuePortV1(()=>false);await expect(withHostCapacityV1(waiting(),async()=>0)).rejects.not.toBeInstanceOf(HostQueueLeftErrorV1);started();
 expect((globalThis as unknown as Record<symbol,unknown>)[Symbol.for(HOST_OUTSIDE_POLICY_V1.registry)],"taken down again").toBeUndefined();
},20000);

test("the ticket says whether the request asks the memory warden",async()=>{
 const down=installHostQueuePortV1();
 try{for(const warden of [undefined,()=>null]){const error=await withHostCapacityV1(waiting(warden===undefined?{}:{warden}),async()=>0).then(()=>undefined,(failure:unknown)=>failure),ticket=hostQueueTicketOfV1(error)!;check("Ticket",ticket);expect(ticket.warden).toBe(warden===undefined?undefined:true);expect(hostQueueTicketFromTextV1(JSON.stringify(ticket))).toEqual(ticket);}}finally{down();}
},20000);

test("a request for another operation leaves the grant from outside to the later one it was waited for",()=>{for(const row of cases.offers)expect({...row,later:hostOfferForLaterV1(row.round===null?{}:{[HOST_OUTSIDE_POLICY_V1.roundEnvironment]:row.round},row.offered,row.request)}).toEqual(row);});

test("a service that stays waits in place, and a command goes outside only so often",()=>{
 for(const row of cases.kinds)expect({...row,whole:hostOutsideRequestV1(row,["interactive-service"])}).toEqual(row);
 for(const row of cases.rounds)expect({...row,allowed:hostOutsideAllowedV1({[HOST_OUTSIDE_POLICY_V1.switchEnvironment]:row.switch??undefined,[HOST_OUTSIDE_POLICY_V1.roundEnvironment]:row.round??undefined})}).toEqual(row);
});

test("a request that comes back queues where it stood, another one does not take that place",()=>{
 for(const row of cases.places){
  const request={id:"abcdefgh",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:1,perJobMegabytes:0,cpuPerJob:1,...row.request};
  const since=row.since===null?undefined:hostSinceTextV1({version:2,directory:"/x",arrivedAtMs:row.since.arrivedAtMs,request:{...request,operation:row.since.operation,label:row.since.label}});
  expect({name:row.name,at:hostRequestAtItsPlaceV1({[HOST_OUTSIDE_POLICY_V1.roundEnvironment]:row.round??undefined,[HOST_OUTSIDE_POLICY_V1.sinceEnvironment]:since},request).queuedSinceMs??null}).toEqual({name:row.name,at:row.queuedSinceMs});
 }
});

test("a request that came too late for its grant stays in the queue at its old place, however often its command starts too slowly, and the next one may leave again",async()=>{
 const withdraw=installHostQueuePortV1(),arrived=Date.now()-60000,base=waiting(),since=hostSinceTextV1({version:2,directory:base.directory,request:base.request,arrivedAtMs:arrived}),lost="lostgrantlostgrant0000.aaaaaaaaaaaaaaaaaaaaaa";
 const back=(round:number)=>({[HOST_OUTSIDE_POLICY_V1.roundEnvironment]:`${round}.1`,[HOST_OUTSIDE_POLICY_V1.sinceEnvironment]:since,SEMIO_HOST_CAPACITY_HANDOVER:lost,LANG:"en_US.UTF-8"});
 try{
  const options=waiting({environment:back(1),parent:async()=>undefined}),files:string[]=[],looking=setInterval(()=>{try{files.push(...readdirSync(join(options.directory,"queue")));}catch{}},20);
  const failure=await withHostCapacityV1(options,async()=>0).then(()=>undefined,(error:unknown)=>error);clearInterval(looking);
  expect(failure).toBeDefined();expect(failure).not.toBeInstanceOf(HostQueueLeftErrorV1);expect(files.some(name=>name.startsWith(String(arrived).padStart(15,"0"))),[...new Set(files)].join()).toBe(true);
  await expect(withHostCapacityV1(waiting({environment:back(1)}),async()=>0)).rejects.toBeInstanceOf(HostQueueLeftErrorV1);
 }finally{withdraw();}
 for(const round of [1,2,3]){const down=installHostQueuePortV1();try{await expect(withHostCapacityV1(waiting({environment:back(round),parent:async()=>undefined}),async()=>0)).rejects.not.toBeInstanceOf(HostQueueLeftErrorV1);}finally{down();}}
},30000);

test("the place a command brought back is used up by the request that had waited, so a later equal one queues as new, whether the first took its grant over or came too late",()=>{
 const request=waiting().request,environment={[HOST_OUTSIDE_POLICY_V1.roundEnvironment]:"1.1",[HOST_OUTSIDE_POLICY_V1.sinceEnvironment]:hostSinceTextV1({version:2,directory:"/x",request,arrivedAtMs:5})};
 for(const adopted of [true,false]){
  const down=installHostQueuePortV1(),port=(globalThis as unknown as Record<symbol,HostQueuePortV1>)[Symbol.for(HOST_OUTSIDE_POLICY_V1.registry)]!;
  try{const other={...request,operation:"tool-query" as const};expect(port.place(environment,other)).toBe(other);expect(port.spend(other,other,false)).toBe(false);const placed=port.place(environment,request);expect(placed.queuedSinceMs).toBe(5);expect(port.spend(request,placed,adopted)).toBe(!adopted);expect(port.place(environment,request)).toBe(request);}finally{down();}
 }
});

test("without a port the gate takes no notice of anything a command brought back",async()=>{
 const environment={[HOST_OUTSIDE_POLICY_V1.roundEnvironment]:"1.1",[HOST_OUTSIDE_POLICY_V1.sinceEnvironment]:hostSinceTextV1({version:2,directory:"/x",request:waiting().request,arrivedAtMs:5}),LANG:"en_US.UTF-8"};
 expect((globalThis as unknown as Record<symbol,HostQueuePortV1|undefined>)[Symbol.for(HOST_OUTSIDE_POLICY_V1.registry)]).toBeUndefined();
 const options=waiting({environment}),files:string[]=[],looking=setInterval(()=>{try{files.push(...readdirSync(join(options.directory,"queue")));}catch{}},20);
 await expect(withHostCapacityV1(options,async()=>0)).rejects.not.toBeInstanceOf(HostQueueLeftErrorV1);clearInterval(looking);expect(files.length).toBeGreaterThan(0);expect(files.some(name=>name.startsWith("000000000000005"))).toBe(false);
},20000);

test("only the declared shape is a ticket",()=>{for(const text of[undefined,"","null","{}","[1]",'{"version":3}','{"version":1,"directory":"/x","arrivedAtMs":1,"request":{"id":"a","operation":"run"}}','{"version":2,"directory":"/x","arrivedAtMs":1,"warden":false,"request":{"id":"a","operation":"run"}}','{"version":2,"directory":"/x","arrivedAtMs":-1,"request":{"id":"a","operation":"run"}}'])expect(hostQueueTicketFromTextV1(text)).toBeUndefined();});

test("the variables and times of the policy are its own and the offer lives as long as the gate accepts it",async()=>{
 const gate=(await import("../../../🧬️schema/🔣️.json",{with:{type:"json"}})).default.definitions.Protocol.const;
 expect(HOST_OUTSIDE_POLICY_V1.offerMilliseconds).toBe(gate.handoverMaximumAgeMilliseconds);
 expect(new Set([HOST_OUTSIDE_POLICY_V1.ticketEnvironment,HOST_OUTSIDE_POLICY_V1.switchEnvironment,HOST_OUTSIDE_POLICY_V1.offerEnvironment,HOST_OUTSIDE_POLICY_V1.roundEnvironment,HOST_OUTSIDE_POLICY_V1.sinceEnvironment,HOST_OUTSIDE_POLICY_V1.handoverEnvironment]).size).toBe(6);expect(HOST_OUTSIDE_POLICY_V1.handoverEnvironment).toBe(gate.handoverEnvironment);expect(base.wait.maximumWaiters).toBeGreaterThan(0);
});
