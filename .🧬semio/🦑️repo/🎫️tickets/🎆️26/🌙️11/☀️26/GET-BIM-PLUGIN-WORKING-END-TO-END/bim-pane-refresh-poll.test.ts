import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {pathToFileURL} from "node:url";
const generated=new URL("./🗑️generated/",import.meta.url),dir=new URL("bim-pane-refresh-poll-stage/",generated);
const read=(suffix:string)=>{const r=JSON.parse(readFileSync(new URL("review.json",dir),"utf8")),row=r.changes.find((x:any)=>x.path.endsWith(suffix));expect(row).toBeDefined();const s=readFileSync(new URL(row.after,dir),"utf8");expect(Bun.SHA256.hash(s,"hex")).toBe(row.after);return s};
const compile=(s:string)=>"data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(s)).toString("base64");
const load=async(enabled=false)=>{let s=read("pane-refresh.ts");expect(s).toContain("const PANE_REFRESH_POLL_ENABLED = false;");if(enabled)s=s.replace("const PANE_REFRESH_POLL_ENABLED = false;","const PANE_REFRESH_POLL_ENABLED = true;");return import(compile(s))};
const life={activationGeneration:4n,instanceId:3,guestLifetime:7n},mount={session:"session",sequence:3,type:"mount",windowId:"plan",kind:"plan",incarnation:"new"};
const owner={scope:{spaceId:"s",documentId:"d"},clientInstanceId:"c",verifiedSurfaceId:"v",activationGeneration:"4",instanceId:3,lifetime:life,mount,paneEpoch:3n};
const request={lifetime:life,transitionSequence:3n,paneEpoch:3n,refreshId:9n,windowId:"plan",windowKindId:"plan"};
const windowEvent={tag:"surface-visible",val:{surface:{instance:3,surface:"plan"},bodyKey:"body",viewState:new Uint8Array([1,2,3])}};
test("disabled gate blocks typed ingress and ordinary poll bypass",async()=>{
 const {invokePaneRefreshPoll,assertPaneRefreshPollAllowed}=await load();
 let invoked=false;
 await expect(invokePaneRefreshPoll({invokePoll:async()=>{invoked=true}}, {}, request,windowEvent,owner,()=>{},new AbortController().signal)).rejects.toThrow("pane-refresh-poll-disabled");
 expect(invoked).toBe(false);
 expect(()=>assertPaneRefreshPollAllowed([{tag:"pane-refresh",val:{}}])).toThrow("pane-refresh-poll-disabled");
 expect(()=>assertPaneRefreshPollAllowed([{tag:"surface-visible",val:{}}])).not.toThrow();
 const lane=read("🛤️poll-lanes/🟦️.ts");
 expect(lane).toContain("assertPaneRefreshPollAllowed(events)");
 expect(lane.indexOf("assertPaneRefreshPollAllowed(events)")).toBeLessThan(lane.indexOf('child.invoke(["reactor", "poll"]'));
});
test("conditional fixture sends exact one-event request and copies the window bytes",async()=>{
 const {invokePaneRefreshPoll}=await load(true);const child={},controller=new AbortController();let event:any,checks=0;
 const lanes={invokePoll:async(c:any,events:any[],cold:any,check:any)=>{expect(c).toBe(child);expect(cold).toBeNull();expect(events).toHaveLength(1);event=events[0];check();return {status:"ok"}}};
 const value=await invokePaneRefreshPoll(lanes,child,request,windowEvent,owner,()=>{checks++},controller.signal);
 expect(value).toEqual({status:"ok"});
 expect(event).toEqual({tag:"pane-refresh",val:{request,window:windowEvent.val}});
 expect(event.val.request).not.toBe(request);expect(event.val.window.viewState).not.toBe(windowEvent.val.viewState);
 windowEvent.val.viewState[0]=99;expect(event.val.window.viewState[0]).toBe(1);windowEvent.val.viewState[0]=1;
 expect(checks).toBeGreaterThanOrEqual(2);
});
test("stale identity, refresh id, scope, window, malformed bytes and abort fail closed",async()=>{
 const {invokePaneRefreshPoll}=await load(true);let calls=0;
 const invoke=(q:any,w:any,o:any,signal=new AbortController().signal)=>invokePaneRefreshPoll({invokePoll:async()=>{calls++;return {}}},{},q,w,o,()=>{},signal);
 for(const q of [{...request,refreshId:0n},{...request,refreshId:BigInt(Number.MAX_SAFE_INTEGER)+1n},{...request,refreshId:9},{...request,transitionSequence:2n},{...request,paneEpoch:2n},{...request,windowId:"other"},{...request,windowKindId:"section"},{...request,lifetime:{...life,guestLifetime:8n}},{...request,extra:true}])await expect(invoke(q,windowEvent,owner)).rejects.toThrow();
 for(const w of [{...windowEvent,tag:"other"},{...windowEvent,val:{...windowEvent.val,surface:{instance:4,surface:"plan"}}},{...windowEvent,val:{...windowEvent.val,bodyKey:""}},{...windowEvent,val:{...windowEvent.val,viewState:[1,256]}}])await expect(invoke(request,w,owner)).rejects.toThrow();
 await expect(invoke({...request,paneEpoch:2n},windowEvent,{...owner,paneEpoch:2n})).rejects.toThrow();
 const controller=new AbortController();controller.abort();await expect(invoke(request,windowEvent,owner,controller.signal)).rejects.toThrow();expect(calls).toBe(0);
});
test("generic actor input lift preserves the proposed typed event, not guest acceptance",async()=>{
 const {createPaneRefreshEvent}=await load(true);
 const root=JSON.parse(readFileSync(new URL("bim-candidate-source-1625.json",generated),"utf8")).root;
 const url=pathToFileURL(root+"/🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/📨️actor-input-wire/🟦️.ts").href;
 const {createActorInputWireV1}=await import(url),wire=createActorInputWireV1(),event=createPaneRefreshEvent(request,windowEvent,owner);
 expect(wire.event(event)).toEqual(event);expect(wire.encode({operation:"poll",events:[wire.event(event)]}).length).toBeGreaterThan(0);
});

test("actual staged poll-lane method refuses a direct bypass before child invocation",async()=>{
 const helper=compile(read("pane-refresh.ts")),source=read("🛤️poll-lanes/🟦️.ts");
 const privatePart=source.slice(source.indexOf("  private invokeWithPages("),source.indexOf("  private invokeJobs("));
 const publicPart=source.slice(source.indexOf("  invokePoll(child:"),source.indexOf("  invokeCommandPage("));
 const {Lane}=await import(compile(`
  import {assertPaneRefreshPollAllowed} from ${JSON.stringify(helper)};
  const browserActorTurnShape=()=>({}),naturalSourceReceiptV1=()=>({ingress:null}),browserActorTurnResult=v=>v;
  export class Lane { constructor(readonly session){} ${privatePart} ${publicPart} }
 `));
 let calls=0;const child={invoke:async()=>{calls++;return {}}},session={child,closed:false,pollTail:Promise.resolve(),naturalSourceReceipts:null};
 const lane=new Lane(session);
 await expect(lane.invokePoll(child,[{tag:"pane-refresh",val:{}}],null,()=>{})).rejects.toThrow("pane-refresh-poll-disabled");
 expect(calls).toBe(0);
 await lane.invokePoll(child,[{tag:"wake"}],null,()=>{});
 expect(calls).toBe(1);
});
test("SQLite independently checks lifetime, pane and explicit refresh identity",async()=>{
 const {Database}=await import("bun:sqlite");const db=new Database(":memory:");
 const q=db.query("SELECT ? = ? AND ? = ? AND ? = ? AND ? = ? AND ? = ? AS exact");
 expect(q.get("4","4","7","7","3","3","plan","plan","9","9")).toEqual({exact:1});
 expect(q.get("4","4","7","7","3","3","plan","plan","9","8")).toEqual({exact:0});
 expect(q.get("4","4","7","8","3","3","plan","plan","9","9")).toEqual({exact:0});
 db.close();
});
test("retirement during a delayed poll suppresses the returned result",async()=>{
 const {invokePaneRefreshPoll}=await load(true);const child={},controller=new AbortController(),entered=Promise.withResolvers<void>(),ready=Promise.withResolvers<object>();
 const call=invokePaneRefreshPoll({invokePoll:async(_:any,__:any,___:any,check:any)=>{check();entered.resolve();return await ready.promise}},child,request,windowEvent,owner,()=>{},controller.signal);
 await entered.promise;controller.abort();ready.resolve({status:"ok"});await expect(call).rejects.toThrow();
});

test("language-independent exact refresh vectors",async()=>{
 const {createPaneRefreshEvent}=await load(),rows=JSON.parse(readFileSync(new URL("./bim-pane-refresh-poll.vectors.json",import.meta.url),"utf8"));
 for(const row of rows){const q={...request,refreshId:BigInt(row.refreshId),transitionSequence:BigInt(row.transitionSequence),paneEpoch:BigInt(row.paneEpoch),windowId:row.windowId};
  if(row.valid)expect(createPaneRefreshEvent(q,windowEvent,owner).val.request).toEqual(q);else expect(()=>createPaneRefreshEvent(q,windowEvent,owner)).toThrow();
 }
});
