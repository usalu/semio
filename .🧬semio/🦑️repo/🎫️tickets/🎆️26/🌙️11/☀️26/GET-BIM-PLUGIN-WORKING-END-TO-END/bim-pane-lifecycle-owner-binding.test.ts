import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
const generated=new URL("./🗑️generated/",import.meta.url),dir=new URL("bim-pane-lifecycle-owner-binding-stage/",generated);
const read=(suffix:string)=>{const r=JSON.parse(readFileSync(new URL("review.json",dir),"utf8")),row=r.changes.find((x:any)=>x.path.endsWith(suffix));expect(row).toBeDefined();const s=readFileSync(new URL(row.after,dir),"utf8");expect(Bun.SHA256.hash(s,"hex")).toBe(row.after);return s};
const compile=(s:string)=>"data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(s)).toString("base64");
test("production owner binds transition callbacks, rejects missing drain and remains guarded",()=>{
 const state=read("🧷️actor-reservation/🗃️state/🟦️.ts"),hub=read("🧷️actor-reservation/🟦️.ts");
 expect(state).toContain("this.mountActions?.receiver.hasPendingTransition(capturedMount, capturedTransition)");
 expect(state).toContain("this.lifetime !== lifetime");
 expect(state).toContain("this.artifact.openClientInstanceId !== clientInstanceId");
 expect(state).toContain("if (!MOUNT_AUTHORITY_ENABLED");
 expect(state).toContain("mount => this.invokePaneLifecycleTransition(child, mount, mount)");
 expect(state).toContain("(mount, close) => this.invokePaneLifecycleTransition(child, mount, close)");
 expect(hub).toContain("pane-lifecycle-publication-drain-unavailable");
 expect(hub).toContain("session.setPaneLifecycleTransition(");
});
test("receiver admits only the exact currently running pending transition",async()=>{
 const source=read("🧱️worker-wire/🪟️mount/🟦️.ts");
 const root=JSON.parse(readFileSync(new URL("bim-candidate-source-1625.json",generated),"utf8")).root;
 const {pathToFileURL}=await import("node:url");
 const patch=pathToFileURL(root+"/🧰️framework/🔨️modules/🌐️browser-bundle/🩹️patch-handoff/🟦️.ts").href;
 const {MountReceiver}=await import(compile(source.replace("../../../🌐️browser-bundle/🩹️patch-handoff/🟦️.ts",patch)));
 const entered=Promise.withResolvers<void>(),ready=Promise.withResolvers<void>();
 const mount={session:"session",sequence:1,type:"mount",windowId:"w",kind:"outline",incarnation:"one"},close={...mount,type:"close",sequence:2};
 const receiver=new MountReceiver("session",async()=>{entered.resolve();await ready.promise},4096,async()=>{});
 await receiver.receive(mount);
 const work=receiver.receive(close);await entered.promise;
 expect(receiver.current("w")).toBeNull();
 expect(receiver.hasPendingTransition(mount,close)).toBe(true);
 expect(receiver.hasPendingTransition({...mount,incarnation:"other"},close)).toBe(false);
 expect(receiver.hasPendingTransition(mount,{...close,sequence:3})).toBe(false);
 ready.resolve();await work;
 expect(receiver.hasPendingTransition(mount,close)).toBe(false);
});

async function modules(){
 const {pathToFileURL}=await import("node:url"),root=JSON.parse(readFileSync(new URL("bim-candidate-source-1625.json",generated),"utf8")).root;
 const patch=pathToFileURL(root+"/🧰️framework/🔨️modules/🌐️browser-bundle/🩹️patch-handoff/🟦️.ts").href;
 const wire=compile(read("🧱️worker-wire/🪟️mount/🟦️.ts").replace("../../../🌐️browser-bundle/🩹️patch-handoff/🟦️.ts",patch));
 const base=new URL("schedule-outline-disabled-pane-refresh-coordinator/",generated),review=JSON.parse(readFileSync(new URL("review.json",base),"utf8"));
 const source=(suffix:string)=>{const row=review.changes.find((x:any)=>x.path.endsWith(suffix));const value=readFileSync(new URL(row.after,base),"utf8");expect(Bun.SHA256.hash(value,"hex")).toBe(row.after);return value};
 const actions=compile(source("mount-action-reservations.ts").replace("../../../../../../../🔨️modules/🛰️backbone/🧱️worker-wire/🪟️mount/🟦️.ts",wire));
 const settlement=compile(source("pane-lifecycle-settlement.ts"));
 const pdir=new URL("bim-pane-lifecycle-poll-port-stage/",generated),prev=JSON.parse(readFileSync(new URL("review.json",pdir),"utf8")),pr=prev.changes.find((x:any)=>x.path.endsWith("pane-lifecycle.ts"));
 const portSource=readFileSync(new URL(pr.after,pdir),"utf8");expect(Bun.SHA256.hash(portSource,"hex")).toBe(pr.after);
 const port=compile(portSource.replace("const PANE_LIFECYCLE_POLL_ENABLED = false;","const PANE_LIFECYCLE_POLL_ENABLED = true;"));
 const owner=compile(read("pane-lifecycle-owner.ts").replace("./pane-lifecycle-settlement.ts",settlement).replace("../🛤️poll-lanes/pane-lifecycle.ts",port));
 return {...await import(wire),...await import(actions),...await import(owner)};
}
test("owner retries exact pending terminal without repolling and holds same-ID reopen",async()=>{
 const {ActionReservations,WorkerPaneLifecycleOwner}=await modules(),child={},lifetime={activationGeneration:4n,instanceId:3,guestLifetime:7n};
 const mount={session:"session",sequence:1,type:"mount",windowId:"w",kind:"outline",incarnation:"one"},close={...mount,type:"close",sequence:2},next={...mount,sequence:3,incarnation:"two"};
 let receiver:any,polls=0,drains=0,fail=true;const closeEntered=Promise.withResolvers<void>(),closeRelease=Promise.withResolvers<void>();
 const session:any={child,lifetime,abort:new AbortController(),scope:{spaceId:"s",documentId:"d"},client:"c",generation:4n,
  capturePaneLifecycleOwner(c:any,m:any,t:any){const life=this.lifetime,client=this.client,gen=this.generation;const current=()=>{if(c!==this.child||this.lifetime!==life||this.client!==client||this.generation!==gen||!receiver.hasPendingTransition(m,t))throw Error("retired")};current();return {owner:{child:c,scope:this.scope,clientInstanceId:client,activationGeneration:String(gen),instanceId:life.instanceId,lifetime:life,mount:m},lifetime:life,assertCurrent:current}}
 };
 const lanes={enqueueTurn:(f:any)=>f(),invokePoll:async(_:any,events:any[],_cold:any,check:any)=>{check();polls++;return {status:{tag:"idle"},paneLifecycleOutcome:{tag:"applied",val:events[0].val}}}};
 const patches={driveTurnResult:async(v:any,_c:any,check:any,_a:any,_b:any,_d:any,observer:any)=>{check();observer.settled(v);return 0}};
 const driver=new WorkerPaneLifecycleOwner(session,lanes,patches,async(_:any,input:any)=>{drains++;if(fail){fail=false;throw Error("drain unavailable")}if(input.kind==="retired"){closeEntered.resolve();await closeRelease.promise}});
 const actions=new ActionReservations("session",child,(m:any,c:any)=>driver.transition(child,m,c),async()=>{},(m:any)=>driver.transition(child,m,m));receiver=actions.receiver;
 await expect(receiver.receive(mount)).rejects.toThrow("drain unavailable");expect(polls).toBe(1);expect(receiver.current("w")).toBeNull();
 await receiver.receive(mount);expect(polls).toBe(1);expect(receiver.current("w")).toEqual(mount);
 const first=receiver.receive(close),duplicate=receiver.receive(close);await closeEntered.promise;
 expect(receiver.current("w")).toBeNull();expect(receiver.hasPendingTransition(mount,close)).toBe(true);
 await expect(receiver.receive(next)).rejects.toThrow();expect(polls).toBe(2);
 closeRelease.resolve();await Promise.all([first,duplicate]);await receiver.receive(next);
 expect(polls).toBe(3);expect(receiver.current("w")).toEqual(next);expect(drains).toBe(4);
 driver.close();
});
test("actual staged Session capture denies replaced client, child and generation during pending mount",async()=>{
 const {MountReceiver}=await modules(),source=read("🧷️actor-reservation/🗃️state/🟦️.ts");
 const body=source.slice(source.indexOf("  capturePaneLifecycleOwner("),source.indexOf("  noteMountTransitionAcknowledged("));
 const {Session}=await import(compile(`const MOUNT_AUTHORITY_ENABLED=true;export class Session {constructor(readonly child,readonly lifetime,readonly mountActions){this.mountOwnerChild=child;this.scope={spaceId:"s",documentId:"d"};this.generation=4n;this.artifact={openClientInstanceId:"c"};this.observedWindows=new Map([["w","outline"]]);this.windowKeys=new Set(["outline"]);} ownsCurrentChild(c){return c===this.child} ${body} }`));
 const child={},life={activationGeneration:4n,instanceId:3,guestLifetime:7n},entered=Promise.withResolvers<any>(),release=Promise.withResolvers<void>();
 const mount={session:"session",sequence:1,type:"mount",windowId:"w",kind:"outline",incarnation:"one"};
 let session:any;const receiver=new MountReceiver("session",async()=>{},4096,async(m:any)=>{entered.resolve(session.capturePaneLifecycleOwner(child,m,m));await release.promise});
 session=new Session(child,life,{receiver});
 const work=receiver.receive(mount),capture=await entered.promise;expect(capture.owner.instanceId).toBe(3);expect(()=>capture.assertCurrent()).not.toThrow();
 session.artifact.openClientInstanceId="other";expect(()=>capture.assertCurrent()).toThrow();session.artifact.openClientInstanceId="c";
 session.lifetime={...life};expect(()=>capture.assertCurrent()).toThrow();session.lifetime=life;
 session.child={};expect(()=>capture.assertCurrent()).toThrow();session.child=child;
 session.observedWindows=new Map();expect(()=>capture.assertCurrent()).toThrow();session.observedWindows=new Map([["w","outline"]]);expect(()=>capture.assertCurrent()).toThrow();
 release.resolve();await work;expect(()=>capture.assertCurrent()).toThrow();
});

test("revoked close remains provable after roster removal but not after receiver completes",async()=>{
 const {MountReceiver}=await modules(),source=read("🧷️actor-reservation/🗃️state/🟦️.ts");
 const body=source.slice(source.indexOf("  capturePaneLifecycleOwner("),source.indexOf("  noteMountTransitionAcknowledged("));
 const {Session}=await import(compile(`const MOUNT_AUTHORITY_ENABLED=true;export class Session {constructor(readonly child,readonly lifetime,readonly mountActions){this.mountOwnerChild=child;this.scope={spaceId:"s",documentId:"d"};this.generation=4n;this.artifact={openClientInstanceId:"c"};this.observedWindows=new Map();this.windowKeys=new Set(["outline"]);} ownsCurrentChild(c){return c===this.child} ${body} }`));
 const child={},life={activationGeneration:4n,instanceId:3,guestLifetime:7n},entered=Promise.withResolvers<any>(),release=Promise.withResolvers<void>();
 const mount={session:"session",sequence:1,type:"mount",windowId:"w",kind:"outline",incarnation:"one"},close={...mount,type:"close",sequence:2};
 let session:any;const receiver=new MountReceiver("session",async(m:any,c:any)=>{entered.resolve(session.capturePaneLifecycleOwner(child,m,c));await release.promise});
 session=new Session(child,life,{receiver});await receiver.receive(mount);
 const work=receiver.receive(close),capture=await entered.promise;
 expect(receiver.current("w")).toBeNull();expect(()=>capture.assertCurrent()).not.toThrow();
 expect(()=>session.capturePaneLifecycleOwner(child,{...mount,incarnation:"old"},close)).toThrow();
 release.resolve();await work;expect(()=>capture.assertCurrent()).toThrow();
});
test("owner does not reuse settlement for a replaced generation",async()=>{
 const {WorkerPaneLifecycleOwner}=await modules(),first={},second={},life={activationGeneration:4n,instanceId:3,guestLifetime:7n},nextLife={activationGeneration:5n,instanceId:3,guestLifetime:8n};
 const mount={session:"session",sequence:1,type:"mount",windowId:"w",kind:"outline",incarnation:"one"};let polls=0;
 const session:any={child:first,lifetime:life,abort:new AbortController(),capturePaneLifecycleOwner(c:any,m:any,_t:any){const l=this.lifetime;return {owner:{child:c,scope:{spaceId:"s",documentId:"d"},clientInstanceId:"c",activationGeneration:String(l.activationGeneration),instanceId:l.instanceId,lifetime:l,mount:m},lifetime:l,assertCurrent:()=>{if(this.child!==c||this.lifetime!==l)throw Error("retired")}}}};
 const lanes={enqueueTurn:(f:any)=>f(),invokePoll:async(_:any,e:any)=>{polls++;return {status:{tag:"idle"},paneLifecycleOutcome:{tag:"applied",val:e[0].val}}}};
 const patches={driveTurnResult:async(v:any,_c:any,_x:any,_a:any,_b:any,_d:any,observer:any)=>{observer.settled(v);return 0}};
 const driver=new WorkerPaneLifecycleOwner(session,lanes,patches,async()=>{});
 await driver.transition(first,mount,mount);expect(polls).toBe(1);
 session.child=second;session.lifetime=nextLife;
 await expect(driver.transition(second,mount,mount)).rejects.toThrow("pane-lifecycle-owner-retired");
 expect(polls).toBe(1);driver.close();
});
