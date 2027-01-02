import { expect,test } from "bun:test";
import { readFileSync } from "node:fs";
const base=new URL("./🗑️generated/bim-challenge-reoffers-integration-stage/",import.meta.url);
const read=(suffix:string)=>{
  const review=JSON.parse(readFileSync(new URL("review.json",base),"utf8"));
  const row=review.changes.find((row:{path:string})=>row.path.endsWith(suffix));
  expect(row).toBeDefined();
  const source=readFileSync(new URL(row.after,base),"utf8");
  expect(Bun.SHA256.hash(source,"hex")).toBe(row.after);
  return source;
};
test("worker posts exact mount acknowledgement before enabling the pane refresh",()=>{
  const worker=read("🏪️store/👷️worker/🟦️.ts");
  const section=worker.slice(worker.indexOf('case "browser-actor-mount-transition":'),worker.indexOf('case "browser-actor-mount-paint-challenge-ack":'));
  expect(section.indexOf("if (!MOUNT_AUTHORITY_ENABLED) break;")).toBeGreaterThan(-1);
  expect(section.indexOf('post({ ...request, kind: "browser-actor-mount-transition-ack" })')).toBeLessThan(section.indexOf("reservation.noteMountTransitionAcknowledged(request)"));
  const surface=read("🧷️actor-reservation/🖼️surface-rendering/🟦️.ts");
  expect(surface).toContain("session.mountTransitionAcknowledged(owner.mount)");
  expect(surface.indexOf("ledger.commit(child, token, outcome)")).toBeLessThan(surface.indexOf("this.session.startFirstPaintReoffers("));
  expect(surface.indexOf("this.session.startFirstPaintReoffers(")).toBeGreaterThan(surface.indexOf("await this.hub.patches.driveTurnResult("));
});
test("session retries guarded current patch and retires on close and abort",()=>{
  const state=read("🧷️actor-reservation/🗃️state/🟦️.ts");
  expect(state).toContain("this.challengeReoffers?.close()");
  expect(state).toContain("this.challengeReoffers?.retire(child, closing)");
  expect(state).toContain("this.acknowledgedMounts.delete(closing.windowId)");
  expect(state).toContain("this.currentMountPatch(offer)");
  expect(state).toContain("this.mountTransitionAcknowledged(entry.mount)");
  expect(state).toContain("entry.current()");
  expect(state).toContain("this.challengeReoffers?.acknowledge(child, ack)");
  const facade=read("🧷️actor-reservation/🟦️.ts");
  expect(facade).toContain("noteMountTransitionAcknowledged(");
});

test("extracted session methods gate on actual mount ack and revoke on close",async()=>{
  const {pathToFileURL}=await import("node:url");
  const generated=new URL("./🗑️generated/",import.meta.url),native=JSON.parse(readFileSync(new URL("bim-candidate-source-1625.json",generated),"utf8")).root;
  const patch=pathToFileURL(native+"/🧰️framework/🔨️modules/🌐️browser-bundle/🩹️patch-handoff/🟦️.ts").href;
  const source=(folder:string,suffix:string)=>{const dir=new URL(folder+"/",generated),r=JSON.parse(readFileSync(new URL("review.json",dir),"utf8")),row=r.changes.find((x:any)=>x.path.endsWith(suffix));return readFileSync(new URL(row.after,dir),"utf8")};
  const compile=(s:string)=>"data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(s)).toString("base64");
  const wire=compile(source("schedule-outline-disabled-post-epoch-coordinator","🧱️worker-wire/🪟️mount/🟦️.ts").replace("../../../🌐️browser-bundle/🩹️patch-handoff/🟦️.ts",patch));
  const retries=compile(source("bim-challenge-reoffers-stage","challenge-reoffers.ts").replace("../../../../../../../🔨️modules/🛰️backbone/🧱️worker-wire/🪟️mount/🟦️.ts",wire));
  const state=read("🧷️actor-reservation/🗃️state/🟦️.ts");
  const helper=state.slice(state.indexOf("const sameMountTransition ="),state.indexOf("\n",state.indexOf("const sameMountTransition =")));
  const receive=state.slice(state.indexOf("  async receiveMountTransition("),state.indexOf("  recordMountPatch("));
  const paint=state.slice(state.indexOf("  private currentMountPatch("),state.indexOf("  mountPaintReceiver():"));
  const module=await import(compile(`
    import {MountReceiver,MountPaintChallenges,MountAdmissionError,mountAdmission} from ${JSON.stringify(wire)};
    import {MountChallengeReoffers} from ${JSON.stringify(retries)};
    const MOUNT_AUTHORITY_ENABLED=true;
    const sent=[];const post=x=>sent.push(x);
    ${helper}
    export {MountReceiver,sent};
    export class Session {
      mountPaintChallenges=null;challengeReoffers=null;acknowledgedMounts=new Map();challengeRetryOwners=new Map();
      acknowledgedMountPatches=new Map();renderedSurfaceRevisions=new Map();
      closed=false;abort=new AbortController();generation=1n;scope={spaceId:"s",documentId:"d"};
      artifact={openClientInstanceId:"c"};observedWindows=new Map([["w","outline"]]);windowKeys=new Set(["outline"]);
      constructor(child,receiver){this.child=child;this.mountOwnerChild=child;this.mountActions={receiver}}
      ownsCurrentChild(child){return child===this.child&&!this.closed&&!this.abort.signal.aborted}
      mountPaintReceiver(){return this.mountActions.receiver}
      ${receive}
      ${paint}
    }`));
  const child={},receiver=new module.MountReceiver("session",async()=>{});
  const mount={session:"session",sequence:1,type:"mount",windowId:"w",kind:"outline",incarnation:"one"};
  await receiver.receive(mount);
  const session=new module.Session(child,receiver),request={kind:"browser-actor-mount-transition",scope:session.scope,clientInstanceId:"c",activationGeneration:"1",transition:mount};
  const binding={scope:session.scope,clientInstanceId:"c",verifiedSurfaceId:"v",activationGeneration:"1",instanceId:3,receipt:[1,3,7,1],mount,surface:"w",revision:7};
  session.acknowledgedMountPatches.set("w",binding);session.renderedSurfaceRevisions.set("w",7);
  const challenge=session.offerFirstPaint(binding),token={};
  expect(session.startFirstPaintReoffers(child,token,mount,challenge,()=>true)).toBe(false);
  session.noteMountTransitionAcknowledged({...request,clientInstanceId:"foreign"});
  expect(session.mountTransitionAcknowledged(mount)).toBe(false);
  session.noteMountTransitionAcknowledged(request);
  expect(session.startFirstPaintReoffers(child,token,mount,challenge,()=>true)).toBe(true);
  expect(module.sent).toEqual([challenge]);
  const ack={...challenge,kind:"browser-actor-mount-paint-challenge-ack"};
  expect(session.acknowledgeFirstPaint(ack)?.kind).toBe("browser-actor-mount-paint-challenge-confirmed");
  expect(session.acknowledgeFirstPaint(ack)?.kind).toBe("browser-actor-mount-paint-challenge-confirmed");
  await session.receiveMountTransition({...request,transition:{...mount,sequence:2,type:"close"}});
  expect(session.mountTransitionAcknowledged(mount)).toBe(false);
  expect(session.acknowledgeFirstPaint(ack)).toBeNull();
  session.challengeReoffers.close();
});

test("extracted refresh coordinator starts reoffers only after mount ack and settled exact patch",async()=>{
  const {pathToFileURL}=await import("node:url"),generated=new URL("./🗑️generated/",import.meta.url);
  const native=JSON.parse(readFileSync(new URL("bim-candidate-source-1625.json",generated),"utf8")).root;
  const patch=pathToFileURL(native+"/🧰️framework/🔨️modules/🌐️browser-bundle/🩹️patch-handoff/🟦️.ts").href;
  const receipt=pathToFileURL(native+"/🧰️framework/🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🩹️patch/🟦️.ts").href;
  const dir=new URL("bim-post-epoch-provenance-stage/",generated),review=JSON.parse(readFileSync(new URL("review.json",dir),"utf8"));
  const text=readFileSync(new URL(review.changes[0].after,dir),"utf8").replace("@semio-tech/framework/browser-bundle/patch-handoff",patch).replace("../../../../../../../🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🩹️patch/🟦️.ts",receipt);
  const compile=(s:string)=>"data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(s)).toString("base64");
  const ledger=compile(text),surface=read("🧷️actor-reservation/🖼️surface-rendering/🟦️.ts");
  const body=surface.slice(surface.indexOf("  private windowVisibleEvent("),surface.indexOf("  /** 🗂️ Re-projects"));
  const fields=surface.split("\n").filter((line:string)=>/private postEpoch:|private readonly activeRefreshes =/.test(line));
  const {Reader}=await import(compile(`
    import {PostEpochPaintLedger} from ${JSON.stringify(ledger)};
    const MOUNT_AUTHORITY_ENABLED=true,windowViewContext=(v,id)=>v[id],projectBrowserActorWindowRosterV1=v=>v.roster;
    const browserActorInstanceSurfacesV1=(_,w)=>w,browserActorVisibleSurfacesV1=({windows})=>windows.map(({id})=>({context:"window",surface:id,bodyKey:"body"}));
    const encodePackValue=x=>x,browserActorColdStatus=()=>({kind:"idle"}),wipeBrowserActorValue=()=>{};
    export class Reader{constructor(readonly session,readonly hub){} ${fields.join("\n")} ${body}}
  `));
  const child={},token={},mount={session:"session",sequence:1,type:"mount",windowId:"w",kind:"outline",incarnation:"one"};
  const life={activationGeneration:1n,instanceId:3,guestLifetime:7n},scope={spaceId:"s",documentId:"d"};
  const owner={scope,clientInstanceId:"c",verifiedSurfaceId:"v",activationGeneration:"1",instanceId:3,lifetime:life,mount,paneEpoch:1n};
  const offer={kind:"browser-actor-ui-patch",scope,verifiedSurfaceId:"v",activationGeneration:"1",instanceId:3,receipt:[1,3,7,1],patches:[{surface:"w",baseRevision:0,revision:7,ops:[]}]};
  const ack={kind:"browser-actor-ui-patch-result",scope,clientInstanceId:"c",verifiedSurfaceId:"v",activationGeneration:"1",instanceId:3,receipt:offer.receipt,verdicts:[{surface:"w",revision:7,outcome:"acknowledged"}]};
  const fresh={kind:"fresh",lifetime:life,mount,paneEpoch:1n,surface:"w",receipt:offer.receipt,revision:7};
  const view={w:{activeWindowKindId:"outline"},roster:[{id:"w",windowKindId:"outline"}]},order:string[]=[];
  let marked=false,issued=true;
  const session={child,lifetime:life,generation:1n,renderedViewState:view,artifact:{browserActorViewState:view,openClientInstanceId:"c"},closed:false,abort:new AbortController(),scope,windowKeys:new Set(["outline"]),
    lease:{renderSurfaces:()=>({windows:[]}),fields:()=>({surface:{surfaceId:"v"}})},mountPaintReceiver:()=>({current:()=>mount}),mountTransitionAcknowledged:()=>marked,
    offerFirstPaint:(b:any)=>{order.push("issue");return issued?{...b,kind:"browser-actor-mount-paint-challenge",challenge:"1"}:null},
    cancelFirstPaintReoffers:()=>order.push("cancel"),startFirstPaintReoffers:()=>{order.push("post");return true}};
  const entered=Promise.withResolvers<void>(),hold=Promise.withResolvers<void>();
  const hub={lanes:{enqueueTurn:(f:any)=>f()},patches:{driveTurnResult:async(_:any,__:any,check:any,_a:any,_b:any,_c:any,observer:any)=>{observer.offer({},offer);observer.feedback(offer,ack);observer.settled(fresh);entered.resolve();await hold.promise;check();return 0}}};
  const reader=new Reader(session,hub),render=async()=>({});
  expect(await reader.refreshPostEpochPaint(child,token,owner,render,()=>fresh)).toBeNull();
  marked=true;
  const pending=reader.refreshPostEpochPaint(child,token,owner,render,()=>fresh);
  await entered.promise;expect(order).toEqual([]);
  hold.resolve();expect((await pending)?.challenge).toBe("1");
  expect(order).toEqual(["issue","cancel","post"]);
  order.length=0;issued=false;
  expect(await reader.refreshPostEpochPaint(child,{},owner,render,()=>fresh)).toBeNull();
  expect(order).toEqual(["issue"]);
});
