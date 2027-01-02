import {mkdir,readFile,writeFile} from "node:fs/promises";
import {join} from "node:path";
const generated=join(import.meta.dirname,"🗑️generated"),base=join(generated,"schedule-outline-disabled-post-epoch-coordinator"),retry=join(generated,"bim-challenge-reoffers-stage"),out=join(generated,"bim-challenge-reoffers-integration-stage");
const sha=(v:string|Uint8Array)=>Bun.SHA256.hash(v,"hex");
const bytes=await readFile(join(base,"review.json")),retryBytes=await readFile(join(retry,"review.json"));
if(sha(bytes)!=="1e09768d44f21c81bef36b30885747248473483d5eea75503484a7a2a811743a"||sha(retryBytes)!=="3cf25fab61d0c1f4a341e09a3ce8175cc3af71747cae6fbba6c2d21567b22a2f")throw Error("review changed");
const review=JSON.parse(bytes.toString()),changes:{path:string;before:string;after:string;source:string;stage:string}[]=[];
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("source anchor changed: "+a);return s.replace(a,b)};
await mkdir(out,{recursive:true});
async function edit(suffix:string,transform:(s:string)=>string){
 const row=review.changes.find((row:{path:string})=>row.path.endsWith(suffix));if(!row)throw Error("missing "+suffix);
 const original=await readFile(join(base,row.after),"utf8");if(sha(original)!==row.after)throw Error("source changed");
 const source=transform(original);new Bun.Transpiler({loader:"ts"}).transformSync(source);const after=sha(source);
 await writeFile(join(out,after),source);changes.push({path:row.path,before:row.after,after,source:"object",stage:"host"});
}
await edit("🧷️actor-reservation/🗃️state/🟦️.ts",source=>{
 source='import { MountChallengeReoffers } from "./challenge-reoffers.ts";\n'+source;
 source=replace(source,"type MountMessageV1, type MountPaintChallengeV1, type MountPaintChallengeAckV1","type MountMessageV1, type MountTransition, type MountPaintChallengeV1, type MountPaintChallengeAckV1");
 source=replace(source,'type InitialPaint = Omit<MountPaintChallengeV1, "kind" | "challenge">;', `type InitialPaint = Omit<MountPaintChallengeV1, "kind" | "challenge">;
const sameMountTransition = (a: MountTransition | null, b: MountTransition): boolean => !!a && a.session === b.session && a.sequence === b.sequence && a.type === b.type && a.windowId === b.windowId && a.kind === b.kind && a.incarnation === b.incarnation;`);
 source=replace(source,"  private mountPaintChallenges: MountPaintChallenges | null = null;", `  private mountPaintChallenges: MountPaintChallenges | null = null;
  private challengeReoffers: MountChallengeReoffers | null = null;
  private readonly acknowledgedMounts = new Map<string, MountTransition>();
  private readonly challengeRetryOwners = new Map<object, { child: object; mount: MountTransition; current: () => boolean }>();`);
 source=replace(source,"      this.mountPaintChallenges = null;", `      this.challengeReoffers?.close();
      this.challengeRetryOwners.clear();
      this.acknowledgedMounts.clear();
      this.mountPaintChallenges = null;`);
 source=replace(source,"    if (closing && receiver.current(closing.windowId) === null) this.mountPaintChallenges?.retire(closing);", `    if (closing && receiver.current(closing.windowId) === null) {
      this.acknowledgedMounts.delete(closing.windowId);
      this.challengeReoffers?.retire(child, closing);
      this.mountPaintChallenges?.retire(closing);
    }`);
 const anchor="  recordMountPatch(offer: BrowserActorUiPatchOfferV1, clientInstanceId: string, surface: string, revision: number): void {";
 source=replace(source,anchor,`  noteMountTransitionAcknowledged(request: MountMessageV1<"browser-actor-mount-transition">): void {
    const child = this.mountOwnerChild, mount = request.transition;
    if (!MOUNT_AUTHORITY_ENABLED || mount.type !== "mount" || child === null || !this.ownsCurrentChild(child) ||
        request.clientInstanceId !== this.artifact.openClientInstanceId || request.activationGeneration !== this.generation.toString() ||
        request.scope.spaceId !== this.scope.spaceId || request.scope.documentId !== this.scope.documentId ||
        !sameMountTransition(this.mountPaintReceiver()?.current(mount.windowId) ?? null, mount) ||
        !this.acknowledgedMounts.has(mount.windowId) && this.acknowledgedMounts.size >= 4096) return;
    this.acknowledgedMounts.set(mount.windowId, { ...mount });
  }

  mountTransitionAcknowledged(mount: MountTransition): boolean {
    return MOUNT_AUTHORITY_ENABLED && sameMountTransition(this.acknowledgedMounts.get(mount.windowId) ?? null, mount) &&
      sameMountTransition(this.mountPaintReceiver()?.current(mount.windowId) ?? null, mount);
  }

${anchor}`);
 source=replace(source,"  acknowledgeFirstPaint(ack: MountPaintChallengeAckV1) {\n    return MOUNT_AUTHORITY_ENABLED ? this.mountPaintChallenges?.acknowledge(ack) ?? null : null;\n  }", `  cancelFirstPaintReoffers(child: object, mount: MountTransition): void {
    if (child !== this.mountOwnerChild) return;
    this.challengeReoffers?.retire(child, mount);
  }

  startFirstPaintReoffers(child: object, token: object, mount: MountTransition, challenge: MountPaintChallengeV1, current: () => boolean): boolean {
    if (!MOUNT_AUTHORITY_ENABLED || child !== this.mountOwnerChild || !this.mountPaintChallenges ||
        !this.mountTransitionAcknowledged(mount) || !sameMountTransition(challenge.mount, mount) || !this.currentMountPatch(challenge)) return false;
    this.challengeReoffers ??= new MountChallengeReoffers(child, (owner, key, offer) => {
      const entry = this.challengeRetryOwners.get(key);
      return !!entry && entry.child === owner && this.mountTransitionAcknowledged(entry.mount) &&
        sameMountTransition(entry.mount, offer.mount) && entry.current() && this.currentMountPatch(offer);
    }, this.mountPaintChallenges, offer => post(offer), end => { this.challengeRetryOwners.delete(end.token); });
    this.challengeRetryOwners.set(token, { child, mount: { ...mount }, current });
    const started = this.challengeReoffers.start(child, token, challenge);
    if (!started) this.challengeRetryOwners.delete(token);
    return started;
  }

  acknowledgeFirstPaint(ack: MountPaintChallengeAckV1) {
    const child = this.mountOwnerChild;
    return MOUNT_AUTHORITY_ENABLED && child !== null ? this.challengeReoffers?.acknowledge(child, ack) ?? null : null;
  }`);
 return source;
});
await edit("🧷️actor-reservation/🖼️surface-rendering/🟦️.ts",source=>{
 source=replace(source,'    if (!MOUNT_AUTHORITY_ENABLED || !token || typeof token !== "object" ||\n        this.activeRefreshes.has(token) || !this.ownsPostEpoch(child, owner)) return null;',`    owner = Object.freeze({ ...owner, scope: Object.freeze({ ...owner.scope }), lifetime: Object.freeze({ ...owner.lifetime }), mount: Object.freeze({ ...owner.mount }) });
    if (!MOUNT_AUTHORITY_ENABLED || !token || typeof token !== "object" ||
        this.activeRefreshes.has(token) || !this.ownsPostEpoch(child, owner)) return null;`);
 source=replace(source,"        return binding ? this.session.offerFirstPaint(binding) : null;", `        if (!binding) return null;
        const challenge = this.session.offerFirstPaint(binding);
        if (!challenge) return null;
        this.session.cancelFirstPaintReoffers(child, owner.mount);
        if (!this.session.startFirstPaintReoffers(child, token, owner.mount, challenge, () => this.ownsPostEpoch(child, owner))) return null;
        return challenge;`);
 source=replace(source,"    return session.child === child && !!lifetime && !!mount && owner.paneEpoch === BigInt(mount.sequence) &&","    return session.child === child && !!lifetime && !!mount && session.mountTransitionAcknowledged(owner.mount) && owner.paneEpoch === BigInt(mount.sequence) &&");
 return source;
});
await edit("🧷️actor-reservation/🟦️.ts",source=>replace(source,'  receiveMountTransition(request: MountMessageV1<"browser-actor-mount-transition">): Promise<void> { return this.hub.session.receiveMountTransition(request); }','  receiveMountTransition(request: MountMessageV1<"browser-actor-mount-transition">): Promise<void> { return this.hub.session.receiveMountTransition(request); }\n  noteMountTransitionAcknowledged(request: MountMessageV1<"browser-actor-mount-transition">): void { this.hub.session.noteMountTransitionAcknowledged(request); }'));
await edit("🏪️store/👷️worker/🟦️.ts",source=>replace(source,'        post({ ...request, kind: "browser-actor-mount-transition-ack" });','        post({ ...request, kind: "browser-actor-mount-transition-ack" });\n        reservation.noteMountTransitionAcknowledged(request);'));
const result=JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256:sha(bytes),retryReviewSha256:sha(retryBytes),changes},null,2)+"\n";
await writeFile(join(out,"review.json"),result);console.log(JSON.stringify({reviewSha256:sha(result),changes}));
