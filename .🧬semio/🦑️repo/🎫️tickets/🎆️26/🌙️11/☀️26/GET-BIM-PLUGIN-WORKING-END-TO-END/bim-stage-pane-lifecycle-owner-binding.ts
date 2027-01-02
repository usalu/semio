import {mkdir,readFile,writeFile,access} from "node:fs/promises";
import {join,dirname} from "node:path";
const generated=join(import.meta.dirname,"🗑️generated"),base=join(generated,"schedule-outline-disabled-pane-refresh-coordinator"),port=join(generated,"bim-pane-lifecycle-poll-port-stage"),out=join(generated,"bim-pane-lifecycle-owner-binding-stage");
const sha=(v:string|Uint8Array)=>Bun.SHA256.hash(v,"hex");
const bytes=await readFile(join(base,"review.json")),portBytes=await readFile(join(port,"review.json"));
if(sha(bytes)!=="8d777d8c1795d24e119f3f9d7c7e2f238da5fb1fc4dcec9eb75ef5a2222ec692"||sha(portBytes)!=="155bb2e60d1d1ebaa2156bccfd4b5ad64dac6f954df70a52feac0fd5362e960e")throw Error("review changed");
const native=JSON.parse(await readFile(join(generated,"bim-candidate-source-1625.json"),"utf8")),review=JSON.parse(bytes.toString()),changes:{path:string;before:string|null;after:string;source:string;stage:string}[]=[];
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("source anchor changed: "+a);return s.replace(a,b)};
await mkdir(out,{recursive:true});
async function edit(suffix:string,transform:(s:string)=>string){const row=review.changes.find((r:{path:string})=>r.path.endsWith(suffix));if(!row)throw Error("missing "+suffix);const original=await readFile(join(base,row.after),"utf8");if(sha(original)!==row.after)throw Error("object changed");const source=transform(original);new Bun.Transpiler({loader:"ts"}).transformSync(source);const after=sha(source);await writeFile(join(out,after),source);changes.push({path:row.path,before:row.after,after,source:"object",stage:"host"})}
await edit("🧱️worker-wire/🪟️mount/🟦️.ts",source=>replace(source,"  current(windowId: string): MountTransition | null { return this.windows.get(windowId)?.current ?? null; }",`  current(windowId: string): MountTransition | null { return this.windows.get(windowId)?.current ?? null; }

  /** 🧷 Confirms one exact in-flight mount or revoked-but-pending close. */
  hasPendingTransition(mount: MountTransition, transition: MountTransition): boolean {
    const state = this.windows.get(mount.windowId), pending = state?.pending;
    return !!pending && pending.running !== null && state?.current === null && same(pending.event, transition) &&
      (pending.closingMount !== null ? same(pending.closingMount, mount) : transition.type === "mount" && same(pending.event, mount));
  }`));
await edit("🧷️actor-reservation/🗃️state/🟦️.ts",source=>{
 source='import type { BoundPaneLifecycleOwner } from "../🛤️poll-lanes/pane-lifecycle.ts";\n'+source;
 source=replace(source,"  private mountOwnerChild: DocumentBrowserActorChild | null = null;",`  private mountOwnerChild: DocumentBrowserActorChild | null = null;
  private paneLifecycleTransition: ((child: DocumentBrowserActorChild, mount: MountTransition, transition: MountTransition) => Promise<void>) | null = null;`);
 source=replace(source,"      this.mountActions?.close();",`      this.mountActions?.close();
      this.paneLifecycleTransition = null;`);
 source=replace(source,`      this.mountActions = new ActionReservations(request.transition.session, child,
        async () => { throw Error("guest mount settlement unavailable"); },
        (owner, operation) => this.operationCompletions.waitForSettlement(operation.child, owner, operation.started, this.abort.signal));`,
`      this.mountActions = new ActionReservations(request.transition.session, child,
        (mount, close) => this.invokePaneLifecycleTransition(child, mount, close),
        (owner, operation) => this.operationCompletions.waitForSettlement(operation.child, owner, operation.started, this.abort.signal),
        mount => this.invokePaneLifecycleTransition(child, mount, mount));`);
 const anchor='  noteMountTransitionAcknowledged(request: MountMessageV1<"browser-actor-mount-transition">): void {';
 source=replace(source,anchor,`  setPaneLifecycleTransition(run: (child: DocumentBrowserActorChild, mount: MountTransition, transition: MountTransition) => Promise<void>): void {
    if (this.paneLifecycleTransition !== null || this.abort.signal.aborted) throw Error("pane-lifecycle-owner-unavailable");
    this.paneLifecycleTransition = run;
  }

  private invokePaneLifecycleTransition(child: DocumentBrowserActorChild, mount: MountTransition, transition: MountTransition): Promise<void> {
    if (!MOUNT_AUTHORITY_ENABLED || !this.paneLifecycleTransition) return Promise.reject(Error("pane-lifecycle-owner-unavailable"));
    return this.paneLifecycleTransition(child, mount, transition);
  }

  capturePaneLifecycleOwner(child: DocumentBrowserActorChild, mount: MountTransition, transition: MountTransition): Readonly<{ owner: BoundPaneLifecycleOwner<DocumentBrowserActorChild>; lifetime: ActorInstanceLifetime; assertCurrent: () => void }> {
    const lifetime = this.lifetime, clientInstanceId = this.artifact.openClientInstanceId, observedWindows = this.observedWindows;
    if (lifetime === null || typeof clientInstanceId !== "string" || clientInstanceId.length === 0) throw Error("pane-lifecycle-owner-unavailable");
    const capturedMount = Object.freeze({ ...mount }), capturedTransition = Object.freeze({ ...transition });
    const assertCurrent = () => {
      if (!MOUNT_AUTHORITY_ENABLED || !this.ownsCurrentChild(child) || this.mountOwnerChild !== child || this.lifetime !== lifetime ||
          this.generation !== lifetime.activationGeneration || this.artifact.openClientInstanceId !== clientInstanceId ||
          capturedTransition.type === "mount" && (this.observedWindows !== observedWindows || this.observedWindows.get(capturedMount.windowId) !== capturedMount.kind || !this.windowKeys.has(capturedMount.kind)) ||
          !this.mountActions?.receiver.hasPendingTransition(capturedMount, capturedTransition)) throw Error("pane-lifecycle-owner-retired");
    };
    assertCurrent();
    return { owner: { child, scope: { ...this.scope }, clientInstanceId, activationGeneration: this.generation.toString(),
      instanceId: lifetime.instanceId, lifetime, mount: capturedMount }, lifetime, assertCurrent };
  }

${anchor}`);
 return source;
});
await edit("🧷️actor-reservation/🟦️.ts",source=>{
 source='import { WorkerPaneLifecycleOwner } from "./🗃️state/pane-lifecycle-owner.ts";\n'+source;
 return replace(source,"    const retirement = new WitnessRetirementScheduler(session, this.witnessTransport), delivery = new WitnessPageDelivery(session, this.witnessTransport);",`    const paneLifecycle = new WorkerPaneLifecycleOwner(session, this.lanes, this.patches, async () => { throw Error("pane-lifecycle-publication-drain-unavailable"); });
    session.setPaneLifecycleTransition((child, mount, transition) => paneLifecycle.transition(child, mount, transition));
    const retirement = new WitnessRetirementScheduler(session, this.witnessTransport), delivery = new WitnessPageDelivery(session, this.witnessTransport);`);
});
const stateRow=review.changes.find((r:{path:string})=>r.path.endsWith("🧷️actor-reservation/🗃️state/🟦️.ts")),newPath=join(dirname(stateRow.path),"pane-lifecycle-owner.ts");
if(review.changes.some((r:{path:string})=>r.path===newPath))throw Error("owner already staged");
try{await access(join(native.root,newPath));throw Error("owner exists")}catch(e){if((e as NodeJS.ErrnoException).code!=="ENOENT")throw e}
const owner=await readFile(join(import.meta.dirname,"bim-pane-lifecycle-owner-binding.ts"),"utf8");new Bun.Transpiler({loader:"ts"}).transformSync(owner);const after=sha(owner);await writeFile(join(out,after),owner);changes.push({path:newPath,before:null,after,source:"object",stage:"host"});
const manifest=JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256:sha(bytes),pollReviewSha256:sha(portBytes),changes},null,2)+"\n";
await writeFile(join(out,"review.json"),manifest);console.log(JSON.stringify({reviewSha256:sha(manifest),changes}));
