import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {pathToFileURL} from "node:url";
const generated=new URL("./🗑️generated/",import.meta.url),dir=new URL("bim-pane-patch-drain-stage/",generated);
const compile=(s:string)=>"data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(s)).toString("base64");
const load=async()=>{const r=JSON.parse(readFileSync(new URL("review.json",dir),"utf8")),row=r.changes[0],source=readFileSync(new URL(row.after,dir),"utf8");expect(Bun.SHA256.hash(source,"hex")).toBe(row.after);const root=JSON.parse(readFileSync(new URL("bim-candidate-source-1625.json",generated),"utf8")).root;const patch=pathToFileURL(root+"/🧰️framework/🔨️modules/🌐️browser-bundle/🩹️patch-handoff/🟦️.ts").href,receipt=pathToFileURL(root+"/🧰️framework/🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🩹️patch/🟦️.ts").href;return import(compile(source.replace("@semio-tech/framework/browser-bundle/patch-handoff",patch).replace("../../../../../../../🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🩹️patch/🟦️.ts",receipt)))};
const life={activationGeneration:4n,instanceId:3,guestLifetime:7n},scope={spaceId:"s",documentId:"d"},child={};
const owner={scope,clientInstanceId:"c",verifiedSurfaceId:"v",activationGeneration:"4",instanceId:3,lifetime:life};
const a={session:"session",sequence:1,type:"mount",windowId:"a",kind:"outline",incarnation:"one"},b={...a,windowId:"b"};
const offer=(seq:number,surfaces:string[])=>({kind:"browser-actor-ui-patch",scope,verifiedSurfaceId:"v",activationGeneration:"4",instanceId:3,receipt:[4,3,7,seq],patches:surfaces.map((surface,i)=>({surface,baseRevision:0,revision:7+i,ops:[]}))});
const result=(o:any,rejected:string[] = [])=>({clientInstanceId:"c",kind:"browser-actor-ui-patch-result",scope,verifiedSurfaceId:"v",activationGeneration:"4",instanceId:3,receipt:o.receipt,verdicts:o.patches.map((p:any)=>rejected.includes(p.surface)?{surface:p.surface,revision:0,outcome:"rejected",reason:"reject"}:{surface:p.surface,revision:p.revision,outcome:"acknowledged"})});
const feedback=(seq:number,surface:string,rev:number,rejected=false)=>({tag:rejected?"patch-rejected":"patch-ack",val:{receipt:{lifetime:life,patchSequence:BigInt(seq)},surface:{instance:3,surface},revision:BigInt(rev),...(rejected?{reason:"reject"}:{})}});
test("browser verdict and first feedback do not drain until all guest feedback and continuation settle",async()=>{
 const {PanePatchDrain}=await load(),tracker=new PanePatchDrain(child,owner,()=>[a,b],(s:string)=>s==="panel",()=>{},()=>{},()=>{});
 const turn=tracker.begin(child),o=offer(1,["a","b","panel"]),ticket=tracker.beforeOffer(child,turn,o),v=result(o,["b"]);
 expect(tracker.browserResult(child,turn,ticket,v)).toBe(true);
 let done=false;const wait=tracker.fence(child,a).then(()=>done=true);
 expect(done).toBe(false);expect(tracker.guestFeedback(child,turn,ticket,feedback(1,"a",7))).toBe(true);
 await Promise.resolve();expect(done).toBe(false);
 expect(tracker.guestFeedback(child,turn,ticket,feedback(1,"b",0,true))).toBe(true);
 expect(tracker.guestFeedback(child,turn,ticket,feedback(1,"panel",9))).toBe(true);
 await Promise.resolve();expect(done).toBe(false);
 expect(tracker.finish(child,turn,true)).toBe(true);await wait;expect(done).toBe(true);
 expect(tracker.completeFence(child,a)).toBe(true);
});
test("fence blocks new turns from target while pre-fence continuation remains held",async()=>{
 const {PanePatchDrain}=await load(),tracker=new PanePatchDrain(child,owner,()=>[a,b],()=>false,()=>{},()=>{},()=>{});
 const old=tracker.begin(child),wait=tracker.fence(child,a),newer=tracker.begin(child);
 expect(()=>tracker.beforeOffer(child,newer,offer(1,["a"]))).toThrow();
 const o=offer(2,["a"]),ticket=tracker.beforeOffer(child,old,o);
 expect(tracker.browserResult(child,old,ticket,result(o))).toBe(true);
 expect(tracker.guestFeedback(child,old,ticket,feedback(2,"a",7))).toBe(true);
 expect(tracker.finish(child,old,true)).toBe(true);await wait;
 expect(tracker.completeFence(child,a)).toBe(true);expect(tracker.finish(child,newer,false)).toBe(false);
});
test("mismatch, lost feedback or cancellation poison only exact captured pane epochs",async()=>{
 const {PanePatchDrain}=await load();let snapshot=[a];const tracker=new PanePatchDrain(child,owner,()=>snapshot,()=>false,()=>{},()=>{},()=>{});
 const turn=tracker.begin(child),o=offer(1,["a"]),ticket=tracker.beforeOffer(child,turn,o);
 expect(tracker.browserResult(child,turn,ticket,{...result(o),clientInstanceId:"wrong"})).toBe(false);
 expect(tracker.finish(child,turn,false)).toBe(false);
 await expect(tracker.fence(child,a)).rejects.toThrow();
 snapshot=[b];const other=tracker.begin(child);expect(tracker.finish(child,other,true)).toBe(true);await tracker.fence(child,b);expect(tracker.completeFence(child,b)).toBe(true);
});
test("same id new incarnation cannot pass old pane fence",async()=>{
 const {PanePatchDrain}=await load();let snapshot=[a];const tracker=new PanePatchDrain(child,owner,()=>snapshot,()=>false,()=>{},()=>{},()=>{});
 const first=tracker.begin(child),wait=tracker.fence(child,a);
 snapshot=[{...a,sequence:3,incarnation:"two"}];expect(()=>tracker.begin(child)).toThrow();
 expect(tracker.finish(child,first,true)).toBe(true);await wait;expect(tracker.completeFence(child,a)).toBe(true);
 const second=tracker.begin(child);expect(tracker.finish(child,second,true)).toBe(true);
});

test("exact close-control turn re-arms a drained fence without waiting on itself",async()=>{
 const {PanePatchDrain}=await load(),control={},tracker=new PanePatchDrain(child,owner,()=>[a,b],()=>false,()=>{},()=>{},(_m:any,t:any)=>{if(t!==control)throw Error("foreign control")});
 const old=tracker.begin(child),first=tracker.fence(child,a);
 expect(()=>tracker.beginControl(child,a,control)).toThrow();
 expect(tracker.finish(child,old,true)).toBe(true);await first;
 expect(()=>tracker.beginControl(child,a,{})).toThrow();
 const turn=tracker.beginControl(child,a,control),o=offer(1,["a"]),ticket=tracker.beforeOffer(child,turn,o);
 let drained=false;const second=tracker.fence(child,a).then(()=>drained=true);
 expect(tracker.completeFence(child,a)).toBe(false);
 expect(tracker.browserResult(child,turn,ticket,result(o))).toBe(true);
 expect(tracker.guestFeedback(child,turn,ticket,feedback(1,"a",7))).toBe(true);
 await Promise.resolve();expect(drained).toBe(false);
 expect(tracker.finish(child,turn,true)).toBe(true);await second;expect(drained).toBe(true);
 expect(tracker.completeFence(child,a)).toBe(true);
});
test("missing guest feedback and owner retirement fail closed; waiter cancellation preserves fence",async()=>{
 const {PanePatchDrain}=await load();let live=true;
 const tracker=new PanePatchDrain(child,owner,()=>[a],()=>false,()=>{if(!live)throw Error("retired")},()=>{},()=>{});
 const turn=tracker.begin(child),o=offer(1,["a"]),ticket=tracker.beforeOffer(child,turn,o);
 expect(tracker.browserResult(child,turn,ticket,result(o))).toBe(true);
 const signal=new AbortController(),cancelled=tracker.fence(child,a,signal.signal);signal.abort();await expect(cancelled).rejects.toThrow();
 expect(tracker.finish(child,turn,true)).toBe(false);await expect(tracker.fence(child,a)).rejects.toThrow();
 expect(tracker.completeFence(child,a)).toBe(false);
 live=false;expect(()=>tracker.begin(child)).toThrow();
});
test("scope collisions, new pane and capacity refuse before any publication",async()=>{
 const {PanePatchDrain}=await load();
 const collision=new PanePatchDrain(child,owner,()=>[a],()=>true,()=>{},()=>{},()=>{});
 expect(()=>collision.begin(child)).toThrow();
 const tracker=new PanePatchDrain(child,owner,()=>[a],()=>false,()=>{},()=>{},()=>{},1);
 const turn=tracker.begin(child);expect(()=>tracker.beforeOffer(child,turn,offer(1,["unknown"]))).toThrow();
 expect(tracker.finish(child,turn,true)).toBe(false);await expect(tracker.fence(child,a)).rejects.toThrow();
});

test("bounded retained references are released for later turns and epochs",async()=>{
 const {PanePatchDrain}=await load();let snapshot=[a,b];const tracker=new PanePatchDrain(child,owner,()=>snapshot,()=>false,()=>{},()=>{},()=>{},3);
 const first=tracker.begin(child);expect(()=>tracker.begin(child)).toThrow();expect(tracker.finish(child,first,true)).toBe(true);
 snapshot=[{...a,incarnation:"next"},b];const next=tracker.begin(child);expect(tracker.finish(child,next,true)).toBe(true);
});
test("neutral drain vectors match SQLite and the staged tracker",async()=>{
 const {Database}=await import("bun:sqlite"),db=new Database(),vectors=JSON.parse(readFileSync(new URL("bim-pane-patch-drain.vectors.json",import.meta.url),"utf8"));
 const sql=db.query("select (? = 1 and ? = 1) as drains"),{PanePatchDrain}=await load();
 for(const row of vectors){
  const tracker=new PanePatchDrain(child,owner,()=>[a],()=>false,()=>{},()=>{},()=>{}),turn=tracker.begin(child),o=offer(1,["a"]),ticket=tracker.beforeOffer(child,turn,o),rejected=row.verdict==="rejected";
  expect(tracker.browserResult(child,turn,ticket,result(o,rejected?["a"]:[]))).toBe(true);
  if(row.feedback)expect(tracker.guestFeedback(child,turn,ticket,feedback(1,"a",rejected?0:7,rejected))).toBe(true);
  expect(tracker.finish(child,turn,row.continuation)).toBe(row.drains);
  expect(Boolean((sql.get(+row.feedback,+row.continuation) as any).drains)).toBe(row.drains);
 }
 db.close();
});

test("staged turn hooks retain exact feedback across polls and reset continuation",async()=>{
 const {PanePatchDrain}=await load(),stage=new URL("bim-pane-patch-turn-hooks-stage/",generated),review=JSON.parse(readFileSync(new URL("review.json",stage),"utf8"));
 const row=review.changes.find((r:any)=>r.path.endsWith("pane-patch-turn-hooks.ts")),source=readFileSync(new URL(row.after,stage),"utf8");expect(Bun.SHA256.hash(source,"hex")).toBe(row.after);
 const {PanePatchTurnHooks}=await import(compile(source)),tracker=new PanePatchDrain(child,owner,()=>[a,b],()=>false,()=>{},()=>{},()=>{}),hooks=new PanePatchTurnHooks(tracker,child);
 hooks.pollStarting();const o=offer(1,["a","b"]),ticket=hooks.offer(o),events=[feedback(1,"a",7),feedback(1,"b",8)];hooks.result(ticket,result(o));hooks.queue(ticket,events);
 let drained=false;const wait=tracker.fence(child,a).then(()=>drained=true);hooks.pollStarting();hooks.delivered([events[0]]);hooks.complete();hooks.pollStarting();hooks.delivered([events[1]]);
 await Promise.resolve();expect(drained).toBe(false);hooks.complete();expect(hooks.finish(true)).toBe(true);await wait;expect(tracker.completeFence(child,a)).toBe(true);
});
test("unsettled continuation and mismatched feedback never release a mount",async()=>{
 const {PanePatchDrain}=await load(),stage=new URL("bim-pane-patch-turn-hooks-stage/",generated),review=JSON.parse(readFileSync(new URL("review.json",stage),"utf8")),row=review.changes.find((r:any)=>r.path.endsWith("pane-patch-turn-hooks.ts")),{PanePatchTurnHooks}=await import(compile(readFileSync(new URL(row.after,stage),"utf8")));
 const tracker=new PanePatchDrain(child,owner,()=>[a],()=>false,()=>{},()=>{},()=>{}),hooks=new PanePatchTurnHooks(tracker,child),o=offer(1,["a"]),ticket=hooks.offer(o),event=feedback(1,"a",8);
 hooks.result(ticket,result(o));hooks.queue(ticket,[event]);expect(()=>hooks.delivered([event])).toThrow();expect(hooks.finish(true)).toBe(false);await expect(tracker.fence(child,a)).rejects.toThrow();
});
test("staged Worker hooks remain hard-disabled and attach at owned boundaries",()=>{
 const stage=new URL("bim-pane-patch-turn-hooks-stage/",generated),review=JSON.parse(readFileSync(new URL("review.json",stage),"utf8"));
 const get=(suffix:string)=>{const r=review.changes.find((v:any)=>v.path.endsWith(suffix)),s=readFileSync(new URL(r.after,stage),"utf8");expect(Bun.SHA256.hash(s,"hex")).toBe(r.after);return s};
 const lanes=get("🛤️poll-lanes/🟦️.ts"),patch=get("🩹️ui-patch-reconciliation/🟦️.ts");
 expect(lanes).toContain("assertPaneLifecycleResultAllowed(result.paneLifecycleOutcome)");
 expect(lanes).toContain("pane-patch-turn-unavailable");
 expect(lanes).toContain("panePatchDrain(_child: DocumentBrowserActorChild): PanePatchDrain | null { return null; }");
 expect(lanes.indexOf("new PanePatchTurnHooks(drain, child)")).toBeLessThan(lanes.indexOf("await work()"));
 expect(lanes.indexOf("assertCurrent();\n      this.patchTurn?.delivered(events)")).toBeGreaterThan(lanes.indexOf("await child.invoke([\"reactor\", \"poll\"]"));
 expect(patch.indexOf("panePatchOffer(child, offer)")).toBeLessThan(patch.indexOf("await this.awaitUiPatchResult(offer)"));
 expect(patch).toContain("if (!settled.moreWork) this.hub.lanes.panePatchComplete()");
});

test("provider drain revalidates captured mount before any offer",async()=>{
 const dir=new URL("bim-pane-patch-provider-stage/",generated),review=JSON.parse(readFileSync(new URL("review.json",dir),"utf8")),row=review.changes.find((r:any)=>r.path.endsWith("pane-patch-drain.ts")),source=readFileSync(new URL(row.after,dir),"utf8");expect(Bun.SHA256.hash(source,"hex")).toBe(row.after);
 const root=JSON.parse(readFileSync(new URL("bim-candidate-source-1625.json",generated),"utf8")).root,patch=pathToFileURL(root+"/🧰️framework/🔨️modules/🌐️browser-bundle/🩹️patch-handoff/🟦️.ts").href,receipt=pathToFileURL(root+"/🧰️framework/🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🩹️patch/🟦️.ts").href;
 const {PanePatchDrain}=await import(compile(source.replace("@semio-tech/framework/browser-bundle/patch-handoff",patch).replace("../../../../../../../🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🩹️patch/🟦️.ts",receipt)));
 let current=a;const tracker=new PanePatchDrain(child,owner,()=>[current],()=>false,()=>{},()=>{},()=>{},4096,(m:any)=>{if(m.incarnation!==current.incarnation)throw Error("retired")});
 const turn=tracker.begin(child);current={...a,incarnation:"new"};expect(()=>tracker.beforeOffer(child,turn,offer(1,["a"]))).toThrow();expect(tracker.finish(child,turn,true)).toBe(false);await expect(tracker.fence(child,a)).rejects.toThrow();
});
test("roster and drain providers are independently false and close control denies",()=>{const dir=new URL("bim-pane-patch-provider-stage/",generated),r=JSON.parse(readFileSync(new URL("review.json",dir),"utf8")),row=r.changes.find((x:any)=>x.path.endsWith("🧷️actor-reservation/🗃️state/🟦️.ts")),s=readFileSync(new URL(row.after,dir),"utf8");expect(Bun.SHA256.hash(s,"hex")).toBe(row.after);expect(s).toContain("PANE_PATCH_PROVIDER_ENABLED: boolean = false");expect(s).toContain("PANE_PATCH_ROSTER_ENABLED: boolean = false");expect(s).toContain("pane-patch-close-control-unavailable");});
