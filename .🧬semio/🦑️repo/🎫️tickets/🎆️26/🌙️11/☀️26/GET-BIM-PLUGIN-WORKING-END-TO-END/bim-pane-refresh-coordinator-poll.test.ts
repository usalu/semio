import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {pathToFileURL} from "node:url";
const generated=new URL("./🗑️generated/",import.meta.url),dir=new URL("bim-pane-refresh-coordinator-poll-stage/",generated);
const read=(folder:string,suffix:string)=>{const d=new URL(folder+"/",generated),r=JSON.parse(readFileSync(new URL("review.json",d),"utf8")),row=r.changes.find((x:any)=>x.path.endsWith(suffix));expect(row).toBeDefined();const s=readFileSync(new URL(row.after,d),"utf8");expect(Bun.SHA256.hash(s,"hex")).toBe(row.after);return s};
const compile=(s:string)=>"data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(s)).toString("base64");
async function setup(pollEnabled:boolean,mountEnabled:boolean){
 const native=JSON.parse(readFileSync(new URL("bim-candidate-source-1625.json",generated),"utf8")).root;
 const patch=pathToFileURL(native+"/🧰️framework/🔨️modules/🌐️browser-bundle/🩹️patch-handoff/🟦️.ts").href;
 const receipt=pathToFileURL(native+"/🧰️framework/🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🩹️patch/🟦️.ts").href;
 const ledger=compile(read("schedule-outline-disabled-pane-refresh-poll","post-epoch-paint.ts").replace("@semio-tech/framework/browser-bundle/patch-handoff",patch).replace("../../../../../../../🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🩹️patch/🟦️.ts",receipt));
 const proof=compile(read("schedule-outline-disabled-pane-refresh-poll","pane-render-proof.ts").replace("../../../../../../../🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🩹️patch/🟦️.ts",receipt));
 let poll=read("schedule-outline-disabled-pane-refresh-poll","🛤️poll-lanes/pane-refresh.ts");
 if(pollEnabled)poll=poll.replace("const PANE_REFRESH_POLL_ENABLED = false;","const PANE_REFRESH_POLL_ENABLED = true;");
 const helper=compile(poll),surface=read("bim-pane-refresh-coordinator-poll-stage","🧷️actor-reservation/🖼️surface-rendering/🟦️.ts");
 const body=surface.slice(surface.indexOf("  private windowVisibleEvent("),surface.indexOf("  /** 🗂️ Re-projects"));
 const fields=surface.split("\n").filter((line:string)=>/private postEpoch:|private readonly activeRefreshes =/.test(line));
 const {Reader}=await import(compile(`
  import {PostEpochPaintLedger} from ${JSON.stringify(ledger)};
  import {readPaneRenderOutcome} from ${JSON.stringify(proof)};
  import {invokePaneRefreshPoll} from ${JSON.stringify(helper)};
  const MOUNT_AUTHORITY_ENABLED=${mountEnabled},windowViewContext=(v,id)=>v[id],projectBrowserActorWindowRosterV1=v=>v.roster;
  const browserActorInstanceSurfacesV1=(_,w)=>w,browserActorVisibleSurfacesV1=({windows})=>windows.map(({id})=>({context:"window",surface:id,bodyKey:"body"}));
  const encodePackValue=()=>new Uint8Array([1,2]),browserActorColdStatus=()=>({kind:"idle"}),wipeBrowserActorValue=()=>{};
  export class Reader{constructor(readonly session,readonly hub){} ${fields.join("\n")} ${body}}
 `));
 const child={},token={},mount={session:"session",sequence:3,type:"mount",windowId:"plan",kind:"plan",incarnation:"new"};
 const life={activationGeneration:4n,instanceId:3,guestLifetime:7n},scope={spaceId:"s",documentId:"d"};
 const owner={scope,clientInstanceId:"c",verifiedSurfaceId:"v",activationGeneration:"4",instanceId:3,lifetime:life,mount,paneEpoch:3n};
 const request={lifetime:life,transitionSequence:3n,paneEpoch:3n,refreshId:9n,windowId:"plan",windowKindId:"plan"};
 const frame={request,surface:{instance:3,surface:"plan"},revision:8n,patchReceipt:{lifetime:life,patchSequence:2n}};
 const offer={kind:"browser-actor-ui-patch",scope,verifiedSurfaceId:"v",activationGeneration:"4",instanceId:3,receipt:[4,3,7,2],patches:[{surface:"plan",baseRevision:0,revision:8,ops:[]}]};
 const ack={kind:"browser-actor-ui-patch-result",scope,clientInstanceId:"c",verifiedSurfaceId:"v",activationGeneration:"4",instanceId:3,receipt:offer.receipt,verdicts:[{surface:"plan",revision:8,outcome:"acknowledged"}]};
 const view={plan:{activeWindowKindId:"plan"},roster:[{id:"plan",windowKindId:"plan"}]},events:any[]=[],order:string[]=[];let marked=true;
 const session={child,lifetime:life,generation:4n,renderedViewState:view,artifact:{browserActorViewState:view,openClientInstanceId:"c"},closed:false,abort:new AbortController(),scope,windowKeys:new Set(["plan"]),
  lease:{renderSurfaces:()=>({windows:[]}),fields:()=>({surface:{surfaceId:"v"}})},mountPaintReceiver:()=>({current:()=>mount}),mountTransitionAcknowledged:()=>marked,
  offerFirstPaint:(b:any)=>{order.push("issue");return {...b,kind:"browser-actor-mount-paint-challenge",challenge:"1"}},
  cancelFirstPaintReoffers:()=>order.push("cancel"),startFirstPaintReoffers:()=>{order.push("post");return true}};
 const hub={lanes:{enqueueTurn:(f:any)=>f(),invokePoll:async(c:any,e:any[],cold:any,check:any)=>{check();events.push({c,e,cold});return {status:{tag:"idle"},paneRenderOutcome:{tag:"refreshed",val:frame}}}},
  patches:{driveTurnResult:async(result:any,_:any,check:any,_a:any,_b:any,_c:any,observer:any)=>{check();observer.offer({},offer);observer.feedback(offer,ack);observer.settled(result);return 0}}};
 return {reader:new Reader(session,hub),child,token,owner,request,events,order,session,hub,mark:(v:boolean)=>marked=v};
}
test("staged gates deny the coordinator before any guest poll",async()=>{
 const outer=await setup(false,false);expect(await outer.reader.refreshPostEpochPaint(outer.child,outer.token,outer.owner,9n)).toBeNull();expect(outer.events).toEqual([]);
 const inner=await setup(false,true);await expect(inner.reader.refreshPostEpochPaint(inner.child,inner.token,inner.owner,9n)).rejects.toThrow("pane-refresh-poll-disabled");expect(inner.events).toEqual([]);expect(inner.order).toEqual([]);
});
test("isolated enabled fixture emits exactly one dedicated event, then publishes challenge",async()=>{
 const f=await setup(true,true);f.mark(false);expect(await f.reader.refreshPostEpochPaint(f.child,f.token,f.owner,9n)).toBeNull();expect(f.events).toEqual([]);f.mark(true);
 const result=await f.reader.refreshPostEpochPaint(f.child,f.token,f.owner,9n);
 expect(f.events).toHaveLength(1);expect(f.events[0].c).toBe(f.child);expect(f.events[0].cold).toBeNull();
 expect(f.events[0].e).toEqual([{tag:"pane-refresh",val:{request:f.request,window:{surface:{instance:3,surface:"plan"},bodyKey:"body",viewState:new Uint8Array([1,2])}}}]);
 expect(result?.revision).toBe(8);expect(f.order).toEqual(["issue","cancel","post"]);
});
test("unsafe refresh identifiers are rejected before polling",async()=>{
 const f=await setup(true,true);
 for(const id of [0n,BigInt(Number.MAX_SAFE_INTEGER)+1n])expect(await f.reader.refreshPostEpochPaint(f.child,{},f.owner,id)).toBeNull();
 expect(f.events).toEqual([]);
 const source=read("bim-pane-refresh-coordinator-poll-stage","🧷️actor-reservation/🖼️surface-rendering/🟦️.ts");
 expect(source).not.toContain("render: (request:");expect(source).not.toContain("render: (window:");
});

test("pane retirement while poll is pending cannot publish a challenge",async()=>{
 const f=await setup(true,true),entered=Promise.withResolvers<void>(),ready=Promise.withResolvers<void>();
 const invoke=f.hub.lanes.invokePoll;f.hub.lanes.invokePoll=async(...args:any[])=>{const value=await invoke(...args);entered.resolve();await ready.promise;return value};
 const work=f.reader.refreshPostEpochPaint(f.child,f.token,f.owner,9n);await entered.promise;f.mark(false);ready.resolve();
 await expect(work).rejects.toThrow("stale pane refresh epoch");expect(f.order).toEqual([]);
});
