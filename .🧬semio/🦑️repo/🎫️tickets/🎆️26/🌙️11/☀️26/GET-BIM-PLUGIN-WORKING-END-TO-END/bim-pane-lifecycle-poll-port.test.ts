import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {pathToFileURL} from "node:url";
const generated=new URL("./🗑️generated/",import.meta.url),dir=new URL("bim-pane-lifecycle-poll-port-stage/",generated);
const read=(suffix:string)=>{const r=JSON.parse(readFileSync(new URL("review.json",dir),"utf8")),row=r.changes.find((x:any)=>x.path.endsWith(suffix));expect(row).toBeDefined();const s=readFileSync(new URL(row.after,dir),"utf8");expect(Bun.SHA256.hash(s,"hex")).toBe(row.after);return s};
const compile=(s:string)=>"data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(s)).toString("base64");
const load=async(enabled=false)=>{let s=read("pane-lifecycle.ts");expect(s).toContain("const PANE_LIFECYCLE_POLL_ENABLED = false;");if(enabled)s=s.replace("const PANE_LIFECYCLE_POLL_ENABLED = false;","const PANE_LIFECYCLE_POLL_ENABLED = true;");return import(compile(s))};
const child={},life={activationGeneration:4n,instanceId:3,guestLifetime:7n},mount={session:"session",sequence:3,type:"mount",windowId:"plan",kind:"plan",incarnation:"new"} as const;
const bound={child,scope:{spaceId:"s",documentId:"d"},clientInstanceId:"c",activationGeneration:"4",instanceId:3,lifetime:life,mount};
const close={...mount,type:"close",sequence:4};
const fact=(kind="committed-mount",seq=3n)=>({lifetime:life,transitionSequence:seq,paneEpoch:3n,windowId:"plan",windowKindId:"plan",kind});
const turn=(tag:string,input:any=fact())=>({status:{tag:"idle"},paneLifecycleOutcome:{tag,val:input}});
const fake=()=>{const events:any[]=[],drives:any[]=[];return {events,drives,lanes:{enqueueTurn:(f:any)=>f(),invokePoll:async(c:any,e:any,cold:any,check:any)=>{check();events.push({c,e,cold});return turn("applied")}},patches:{driveTurnResult:async(v:any,c:any,check:any,_a:any,_b:any,_d:any,observer:any)=>{check();drives.push({v,c});observer.settled(v);return 0}}}};
test("disabled port and shared lane reject lifecycle traffic",async()=>{
 const {bindPaneLifecyclePoll,assertPaneLifecyclePollAllowed}=await load(),f=fake(),port=bindPaneLifecyclePoll(bound,mount,f.lanes,f.patches,()=>{});
 expect(port.input).toEqual(fact());
 await expect(port.run(child,port.input,new AbortController().signal)).rejects.toThrow("pane-lifecycle-poll-disabled");
 expect(f.events).toEqual([]);
 expect(()=>assertPaneLifecyclePollAllowed([{tag:"pane-poll-lifecycle",val:{}}])).toThrow("pane-lifecycle-poll-disabled");
 expect(()=>assertPaneLifecyclePollAllowed([{tag:"wake"}])).not.toThrow();
 const lane=read("🛤️poll-lanes/🟦️.ts");expect(lane.indexOf("assertPaneLifecyclePollAllowed(events)")).toBeLessThan(lane.indexOf('child.invoke(["reactor", "poll"]'));
});
test("conditional fixture queues exact nonzero instance mount and retirement events",async()=>{
 const {bindPaneLifecyclePoll}=await load(true);const f=fake();let checks=0;
 const mountPort=bindPaneLifecyclePoll(bound,mount,f.lanes,f.patches,()=>{checks++});
 expect(await mountPort.run(child,mountPort.input,new AbortController().signal)).toEqual({input:fact(),outcome:"applied"});
 expect(f.events[0]).toEqual({c:child,e:[{tag:"pane-poll-lifecycle",val:fact()}],cold:null});
 const retired=fact("retired",4n);
 f.lanes.invokePoll=async(c:any,e:any,cold:any,check:any)=>{check();f.events.push({c,e,cold});return turn("applied",retired)};
 const closePort=bindPaneLifecyclePoll(bound,close,f.lanes,f.patches,()=>{checks++});
 expect(closePort.input).toEqual(retired);
 expect(await closePort.run(child,closePort.input,new AbortController().signal)).toEqual({input:retired,outcome:"applied"});
 expect(f.events[1].e).toEqual([{tag:"pane-poll-lifecycle",val:retired}]);expect(checks).toBeGreaterThan(2);
});
test("foreign child, altered request, close sequence and owner cannot poll",async()=>{
 const {bindPaneLifecyclePoll}=await load(true),f=fake(),port=bindPaneLifecyclePoll(bound,mount,f.lanes,f.patches,()=>{});
 for(const input of [{...port.input,transitionSequence:4n},{...port.input,paneEpoch:4n},{...port.input,windowId:"other"},{...port.input,lifetime:{...life,instanceId:0}},{...port.input,kind:"retired"}])await expect(port.run(child,input,new AbortController().signal)).rejects.toThrow();
 await expect(port.run({},port.input,new AbortController().signal)).rejects.toThrow();
 for(const transition of [{...close,sequence:5},{...close,incarnation:"old"},{...close,session:"other"},{...close,windowId:"other"}])expect(()=>bindPaneLifecyclePoll(bound,transition,f.lanes,f.patches,()=>{})).toThrow();
 expect(()=>bindPaneLifecyclePoll({...bound,activationGeneration:"5"},mount,f.lanes,f.patches,()=>{})).toThrow();
 expect(()=>bindPaneLifecyclePoll({...bound,child:3},mount,f.lanes,f.patches,()=>{})).toThrow();
 expect(f.events).toEqual([]);
});
test("only exact final terminal receipt after effects drain reaches settlement",async()=>{
 const {bindPaneLifecyclePoll}=await load(true),f=fake(),port=bindPaneLifecyclePoll(bound,mount,f.lanes,f.patches,()=>{});
 for(const value of [turn("pending"),turn("fenced"),turn("applied",{...fact(),paneEpoch:2n}),{status:{tag:"idle"}},turn("applied",{...fact(),extra:true})]){
  f.lanes.invokePoll=async()=>value;
  await expect(port.run(child,port.input,new AbortController().signal)).rejects.toThrow();
 }
 f.lanes.invokePoll=async()=>turn("rejected");
 expect(await port.run(child,port.input,new AbortController().signal)).toEqual({input:fact(),outcome:"rejected"});
});

test("real settlement adapter waits for exact guest terminal and Worker publication drain",async()=>{
 const {bindPaneLifecyclePoll}=await load(true),f=fake(),owner=bound,gate=Promise.withResolvers<void>(),entered=Promise.withResolvers<void>();
 const generatedBase=new URL("schedule-outline-disabled-pane-refresh-coordinator/",generated),review=JSON.parse(readFileSync(new URL("review.json",generatedBase),"utf8"));
 const row=review.changes.find((x:any)=>x.path.endsWith("pane-lifecycle-settlement.ts")),source=readFileSync(new URL(row.after,generatedBase),"utf8");
 expect(Bun.SHA256.hash(source,"hex")).toBe(row.after);
 const {PaneLifecycleSettlement}=await import(compile(source)),port=bindPaneLifecyclePoll(owner,mount,f.lanes,f.patches,()=>{});
 const settlement=new PaneLifecycleSettlement(child,()=>true,port.run,async()=>{entered.resolve();await gate.promise});
 let completed=false;const work=settlement.settle(child,port.input).then(()=>completed=true);
 await entered.promise;expect(completed).toBe(false);gate.resolve();await work;expect(completed).toBe(true);
});
test("stale owner, abort and nonzero document mutations prevent terminal delivery",async()=>{
 const {bindPaneLifecyclePoll}=await load(true),f=fake(),entered=Promise.withResolvers<void>(),gate=Promise.withResolvers<any>();
 let live=true;const port=bindPaneLifecyclePoll(bound,mount,f.lanes,f.patches,()=>{if(!live)throw Error("retired")});
 f.lanes.invokePoll=async()=>{entered.resolve();return await gate.promise};
 const work=port.run(child,port.input,new AbortController().signal);await entered.promise;live=false;gate.resolve(turn("applied"));await expect(work).rejects.toThrow("retired");
 live=true;const cancelled=new AbortController();cancelled.abort();await expect(port.run(child,port.input,cancelled.signal)).rejects.toThrow();
 f.lanes.invokePoll=async()=>turn("applied");f.patches.driveTurnResult=async(v:any,_c:any,_x:any,_a:any,_b:any,_d:any,observer:any)=>{observer.settled(v);return 1};
 await expect(port.run(child,port.input,new AbortController().signal)).rejects.toThrow("pane-lifecycle-mutated-document");
});
test("shared staged poll lane denies direct lifecycle bypass before child call",async()=>{
 const helper=compile(read("pane-lifecycle.ts")),refresh=read("🛤️poll-lanes/🟦️.ts");
 const privatePart=refresh.slice(refresh.indexOf("  private invokeWithPages("),refresh.indexOf("  private invokeJobs("));
 const publicPart=refresh.slice(refresh.indexOf("  invokePoll(child:"),refresh.indexOf("  invokeCommandPage("));
 const {Lane}=await import(compile(`
  import {assertPaneLifecyclePollAllowed} from ${JSON.stringify(helper)};
  const assertPaneRefreshPollAllowed=()=>{},browserActorTurnShape=()=>({}),naturalSourceReceiptV1=()=>({ingress:null}),browserActorTurnResult=v=>v;
  export class Lane { constructor(readonly session){} ${privatePart} ${publicPart} }
 `));
 let calls=0;const actual={invoke:async()=>{calls++;return {}}},session={child:actual,closed:false,pollTail:Promise.resolve(),naturalSourceReceipts:null},lane=new Lane(session);
 await expect(lane.invokePoll(actual,[{tag:"pane-poll-lifecycle",val:fact()}],null,()=>{})).rejects.toThrow("pane-lifecycle-poll-disabled");
 expect(calls).toBe(0);
 await lane.invokePoll(actual,[{tag:"wake"}],null,()=>{});expect(calls).toBe(1);
});
test("generic actor input lift preserves the proposed lifecycle event only",async()=>{
 const root=JSON.parse(readFileSync(new URL("bim-candidate-source-1625.json",generated),"utf8")).root,url=pathToFileURL(root+"/🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/📨️actor-input-wire/🟦️.ts").href;
 const {createActorInputWireV1}=await import(url),wire=createActorInputWireV1(),event={tag:"pane-poll-lifecycle",val:fact()};
 expect(wire.event(event)).toEqual(event);expect(wire.encode({operation:"poll",events:[wire.event(event)]}).length).toBeGreaterThan(0);
});
test("SQLite independently checks original mount, close and runtime lifetime",async()=>{
 const {Database}=await import("bun:sqlite");const db=new Database(":memory:");
 const q=db.query("SELECT ? = ? AND ? = ? AND ? = ? AND ? + 1 = ? AND ? = ? AS exact");
 expect(q.get("4","4","7","7","plan","plan",3,4,"new","new")).toEqual({exact:1});
 expect(q.get("4","4","7","8","plan","plan",3,4,"new","new")).toEqual({exact:0});
 expect(q.get("4","4","7","7","plan","plan",3,5,"new","new")).toEqual({exact:0});db.close();
});

test("language-independent exact transition vectors",async()=>{
 const {bindPaneLifecyclePoll}=await load(),f=fake(),rows=JSON.parse(readFileSync(new URL("./bim-pane-lifecycle-poll-port.vectors.json",import.meta.url),"utf8"));
 for(const row of rows){const transition={...mount,type:row.type,sequence:row.sequence,incarnation:row.incarnation};
  if(row.valid)expect(bindPaneLifecyclePoll(bound,transition,f.lanes,f.patches,()=>{}).input.kind).toBe(row.kind);
  else expect(()=>bindPaneLifecyclePoll(bound,transition,f.lanes,f.patches,()=>{})).toThrow();
 }
});
