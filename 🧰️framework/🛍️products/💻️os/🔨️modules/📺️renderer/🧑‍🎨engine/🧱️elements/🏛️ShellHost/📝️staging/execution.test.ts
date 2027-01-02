/** 🧾️ The host continuation executes only current resident native arguments and carries the exact captured revision. */
import {expect,test} from "bun:test";
import {encodeWindowActionInvocation} from "../📨️window-invocation/🟦️.ts";
import type {ActiveSession} from "../../🐚️Shell/📦️program-sessions/🟦️.ts";
import windowCase from "./window-commit-case.json" with {type:"json"};
import {StagedActionHost,type StagedActionSource,type StagedActionLease} from "./session.ts";
import type {StagedOwnedSnapshot,StagedOwnedSubscription,StagedOwnedView} from "../../🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🛡️intents/owned.ts";
import lifecycle from "./lifecycle-cases.json" with {type:"json"};
import { captureWindowMountV1, createWindowMountRegistryV1 } from "../⌨️window-scope/mount.ts";
import {STAGED_FORM_STATUS_EXTENSION,STAGED_FORM_EVENT_ACTION,type StagedArgs} from "@semio-tech/framework/manifest/staging";
import fixture from "../../../../../../../../🔨️modules/🛂️manifest/🧮️arg-schema/📝️staging/commit-cases.json" with {type:"json"};
function toPublished(value: any): any {
 if (Array.isArray(value)) return ["list", value.map(toPublished)];
 if (typeof value === "number") return [value < 0 ? "int" : "uint", String(value)];
 if (value && typeof value === "object") return Object.fromEntries(Object.entries(value).map(([key, child]) => [key, toPublished(child)]));
 return value;
}
const tick=async()=>{for(let index=0;index<16;index++)await Promise.resolve();};
function deferred(){let resolve!:()=>void;const promise=new Promise<void>(accept=>{resolve=accept;});return {promise,resolve};}
function fixtureSource(locale:"en"|"de",ready:boolean,commitArgs:unknown,execute:StagedActionSource["execute"],failFirstRelease?:string){
 const view=Object.freeze({revision:1,root:0,hash:"original-staged-status"});
 const props={token:fixture.token,ready,commitArgs:toPublished(commitArgs),diagnostics:[],diagnosticOffset:"0",diagnosticTotal:"0"};
 const snapshot:StagedOwnedSnapshot={version:1,record:{id:0,key:"status",disabled:false,component:{type:"extension",extension:STAGED_FORM_STATUS_EXTENSION,props}}};
 const reads=new Set<StagedOwnedSubscription>(),abort=new AbortController();let closed=false,closeCalls=0;
 let publication:StagedOwnedView=view;
 const lease:StagedActionLease={
  signal:abort.signal,current:()=>!closed,
  source:{get view(){return publication;},subscribeView:()=>{throw new Error("status fixture has no view subscriber");},subscribeNode:(id)=>{if(id!==0)throw new Error("foreign node");const read={snapshot};reads.add(read);return read;},acknowledgeRead:()=>{},unsubscribeNode:read=>{reads.delete(read);}},
  close:async()=>{closeCalls++;closed=true;abort.abort();expect(reads.size).toBe(0);if(failFirstRelease&&closeCalls===1)throw new Error(failFirstRelease);},
 };
 const source:StagedActionSource<StagedActionLease>={owner:{token:fixture.token,locale,controllerId:"test"},surface:"7:typed-status",current:()=>!closed,revision:()=>fixture.token.revision,subscribe:()=>()=>{},query:async request=>{expect(request.args).toBe(fixture.draft);return lease;},execute};
 return {source,view,retirePublication:()=>{publication=Object.freeze({...view,revision:2});},closeCalls:()=>closeCalls,publish:(host:StagedActionHost<StagedActionLease>)=>{
  const controls=host.snapshot()?.controls;if(!controls)throw new Error("original controls absent");
  const read=controls.reads.subscribeNode(0,()=>{});return controls.publishStatus(read,read.snapshot!,view);
 }};
}
for(const locale of ["en","de"] as const)test(locale+": initial native readiness executes typed arguments once and keeps the original lease until settlement",async()=>{
 const host=new StagedActionHost<StagedActionLease>(),settle=deferred(),calls:{args:unknown;revision:string;signal:AbortSignal}[]=[];
 const owner=fixtureSource(locale,true,fixture.commitArgs,async(args,revision,signal)=>{calls.push({args,revision,signal});await settle.promise;});
 const opened=host.open(owner.source,fixture.draft);
 try{
  await tick();expect(host.snapshot()?.locale).toBe(locale);expect(owner.publish(host)).toBe(true);await tick();
  expect(calls).toHaveLength(1);expect(calls[0]!.args).toEqual(fixture.commitArgs);expect(calls[0]!.args).not.toEqual(fixture.draft);expect(calls[0]!.revision).toBe(fixture.token.revision);
  expect(host.snapshot()?.executing).toBe(true);expect(owner.closeCalls()).toBe(0);
  host.execute();expect(calls).toHaveLength(1);
  settle.resolve();expect(await opened).toBe("executed");expect(owner.closeCalls()).toBe(1);expect(host.snapshot()).toBeNull();
 }finally{settle.resolve();await host.close();await opened;}
});
test("cancel during execution aborts that exact native continuation and waits for its settlement",async()=>{
 const host=new StagedActionHost<StagedActionLease>(),settle=deferred();let signal:AbortSignal|undefined;
 const owner=fixtureSource("en",true,fixture.commitArgs,async(_args,_revision,original)=>{signal=original;await settle.promise;if(original.aborted)throw original.reason;});
 const opened=host.open(owner.source,fixture.draft);
 try{
  await tick();expect(owner.publish(host)).toBe(true);await tick();let closed=false;
  const closing=host.close().then(()=>{closed=true;});await tick();
  expect(signal?.aborted).toBe(true);expect(closed).toBe(false);expect(owner.closeCalls()).toBe(0);
  settle.resolve();await closing;expect(await opened).toBe("cancelled");expect(owner.closeCalls()).toBe(1);
 }finally{settle.resolve();await host.close();await opened;}
});

test("retiring the source window aborts an executing continuation before its lease is released", async () => {
  const host = new StagedActionHost<StagedActionLease>();
  const mounts = createWindowMountRegistryV1();
  mounts.reconcile(new Set([fixture.token.window]));
  const current = captureWindowMountV1(() => mounts.current, fixture.token.window);
  const settle = deferred();
  let signal: AbortSignal | undefined;
  const owner = fixtureSource("en", true, fixture.commitArgs, async (_args, _revision, original) => {
    signal = original;
    await settle.promise;
    if (original.aborted) throw original.reason;
  });
  const opened = host.open({ ...owner.source, current, subscribe: mounts.subscribe }, fixture.draft);
  try {
    await tick();
    expect(owner.publish(host)).toBe(true);
    await tick();
    expect(host.snapshot()?.executing).toBe(true);
    mounts.reconcile(new Set());
    mounts.reconcile(new Set([fixture.token.window]));
    expect(signal?.aborted).toBe(true);
    expect(owner.closeCalls()).toBe(0);
    settle.resolve();
    expect(await opened).toBe("cancelled");
    expect(owner.closeCalls()).toBe(1);
  } finally {
    settle.resolve();
    await host.close();
    await opened;
  }
});
for(const row of fixture.cases.filter(row=>!row.allowed||!row.ready))test("native status cannot execute "+JSON.stringify({ready:row.ready,commitArgs:row.commitArgs}),async()=>{
 const host=new StagedActionHost<StagedActionLease>();let executed=0;
 const owner=fixtureSource("en",row.ready,row.commitArgs,async()=>{executed++;});
 const opened=host.open(owner.source,fixture.draft);
 try{
  await tick();expect(owner.publish(host)).toBe(row.allowed);host.execute();await tick();expect(executed).toBe(0);expect(host.snapshot()?.ready).toBe(false);
  await host.close();expect(await opened).toBe("cancelled");expect(owner.closeCalls()).toBe(1);
 }finally{await host.close();await opened;}
});

test(lifecycle.committedRelease.id,async()=>{
 const host=new StagedActionHost<StagedActionLease>();let finished=false;
 const owner=fixtureSource("en",true,fixture.commitArgs,async()=>{},lifecycle.retirement.error);
 const opened=host.open(owner.source,fixture.draft);void opened.then(()=>{finished=true;});
 try{
  await tick();expect(owner.publish(host)).toBe(true);await tick();
  expect(finished).toBe(lifecycle.committedRelease.firstFinished);expect(host.snapshot()?.error).toBe(lifecycle.retirement.error);
  host.cancel();expect<string>(await opened).toBe(lifecycle.committedRelease.result);expect(owner.closeCalls()).toBe(lifecycle.committedRelease.closeCalls);
 }finally{await host.close().catch(()=>host.close());await opened;}
});

test("synchronous cancellation of the executing notification cannot enter native dispatch",async()=>{
 const host=new StagedActionHost<StagedActionLease>();let calls=0;
 const owner=fixtureSource("en",true,fixture.commitArgs,async()=>{calls++;});
 const unsubscribe=host.subscribe(()=>{if(host.snapshot()?.executing)host.cancel();}),opened=host.open(owner.source,fixture.draft);
 try{
  await tick();expect(owner.publish(host)).toBe(true);expect(await opened).toBe("cancelled");expect(calls).toBe(0);expect(owner.closeCalls()).toBe(1);
 }finally{unsubscribe();await host.close();await opened;}
});

test("retiring the ready publication during the executing notification refuses its captured arguments",async()=>{
 const host=new StagedActionHost<StagedActionLease>();let calls=0;
 const owner=fixtureSource("en",true,fixture.commitArgs,async()=>{calls++;});
 const unsubscribe=host.subscribe(()=>{if(host.snapshot()?.executing)owner.retirePublication();});
 const opened=host.open(owner.source,fixture.draft);
 try{
  await tick();expect(owner.publish(host)).toBe(true);await tick();
  expect(calls).toBe(0);
  expect(host.snapshot()?.error).toBe("staging.owner");
 }finally{unsubscribe();await host.close();await opened;}
});

test("an edited staged window waits for Execute and sends the captured window and revision",async()=>{
 const host=new StagedActionHost<StagedActionLease>();
 const session={pluginId:"s",app:{id:"artifact",windowKinds:[{id:"editor",bodyKey:"editor"},{id:"inspector",bodyKey:"inspector"}],modes:[]},viewState:{windowId:"editor"}} as ActiveSession;
 const {window,seed,originalName,arguments:expectedArgs}=windowCase;
 const edited=expectedArgs.nameParts.join("");
 const commitArgs={entityId:seed.entityId,nameParts:expectedArgs.nameParts,windowId:"foreign-window"};
 const forwards:unknown[]=[],queries:StagedArgs[]=[];
 const token={...fixture.token,window:window.id,revision:windowCase.revision};
 let published:{revision:number;root:number;hash:string}|undefined;
 const owner:StagedActionSource<StagedActionLease>={
  owner:{token,locale:"en",controllerId:"s"},surface:"7:window-status",current:()=>true,revision:()=>token.revision,subscribe:()=>()=>{},
  query:async request=>{
   queries.push(request.args);
   const abort=new AbortController();
   const view=published={revision:queries.length,root:0,hash:"revision-"+queries.length};
   const ready=request.args.name===edited;
   const props={token:request.token,ready,commitArgs:ready?toPublished(commitArgs):null,diagnostics:[],diagnosticOffset:"0",diagnosticTotal:"0"};
   const records=[
    {id:0,key:"status",disabled:false,component:{type:"extension",extension:STAGED_FORM_STATUS_EXTENSION,props}},
    {id:1,key:"name",disabled:false,component:{type:"input",kind:"text",value:"",commit:null},bindings:[{trigger:"change",action:{scope:"s",name:STAGED_FORM_EVENT_ACTION,version:1},args:{token:request.token,layout:"preserve",edits:[{source:"text",path:["name"]}],textPrefill:[originalName]}}]},
   ];
   return {signal:abort.signal,current:()=>!abort.signal.aborted,source:{view,subscribeView:()=>{throw new Error("unused source view subscription");},
    subscribeNode:id=>({snapshot:{version:view.revision,record:records[id]}}),acknowledgeRead:()=>{},unsubscribeNode:()=>{}},
    close:async()=>abort.abort()};
  },
  execute:async(args,revision)=>{
   forwards.push(JSON.parse(encodeWindowActionInvocation(session,{action:token.action,controllerId:"s",args},[window],window.id,revision)));
  },
 };
 const publish=()=>{
  const controls=host.snapshot()?.controls;
  if(!controls||!published)throw new Error("staged window is not resident");
  const status=controls.reads.subscribeNode(0,()=>{});
  expect(controls.publishStatus(status,status.snapshot!,published)).toBe(true);
  return {controls,view:published};
 };
 const opened=host.open(owner,seed);
 try{
  await tick();
  const {controls,view}=publish();
  expect(host.snapshot()?.ready).toBe(false);
  const input=controls.reads.subscribeNode(1,()=>{});
  const port=controls.control(input,input.snapshot!,view),record=port.read(1)!;
  expect(port.value(record)).toBe(originalName);
  port.dispatch(record,"change",edited);
  await tick();publish();await tick();
  expect(queries).toEqual([seed,{...seed,name:edited}]);
  expect(host.snapshot()?.ready).toBe(true);
  expect(forwards).toEqual([]);
  host.execute();
  expect(await opened).toBe("executed");
  expect(forwards).toEqual([{
   address:{pluginId:"s",appId:"artifact",modeId:"artifact",windowKindId:window.windowKindId,windowInstanceId:window.id,actionId:token.action},
   expectedDocumentRevision:token.revision,
   arguments:expectedArgs,
  }]);
 }finally{await host.close();await opened;}
});

test("IFC staged UInt and lists reach the action after authenticated publication", async () => {
 const host=new StagedActionHost<StagedActionLease>();
 const expected={instanceId:7,nameParts:["Wall"],nested:{delta:-3}};
 const calls:unknown[]=[];
 const owner=fixtureSource("en",true,expected,async args=>{calls.push(args);});
 const opened=host.open(owner.source,fixture.draft);
 try {
  await tick();expect(owner.publish(host)).toBe(true);expect(await opened).toBe("executed");
  expect(calls).toEqual([expected]);
 } finally {await host.close();await opened;}
});


