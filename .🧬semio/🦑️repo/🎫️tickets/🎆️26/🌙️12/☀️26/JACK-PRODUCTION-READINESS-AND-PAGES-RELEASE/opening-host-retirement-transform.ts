import assert from "node:assert/strict";

/** 🧪️ Applies the reviewed host changes to exact source bytes for a mapped test. */
export function openingHostRetirementV1(path:string,source:string):string{
 const one=(a:string,b:string)=>{assert.equal(source.split(a).length,2,"host anchor differs: "+path+" "+a.slice(0,80));source=source.replace(a,()=>b)};
 if(path.endsWith("/📨️messages/🟦️.ts")){
  one('readonly kind: "dispose"; readonly actorId: string; readonly activationGeneration: bigint }','readonly kind: "dispose"; readonly actorId: string; readonly activationGeneration: bigint; readonly closeAttempt?: number }');
  one('readonly generation: bigint; readonly sourceClosed: boolean }','readonly generation: bigint; readonly sourceClosed: boolean; readonly closeAttempt?: number }');
 }else if(path.endsWith("/🔐️activation/🟦️.ts")){
  one('export type ShardActivation = { readonly originalAdmission:', 'export type ShardUnpublishedRetirement = { readonly slot: ShardSlot; readonly worker: ShardWorkerLike; readonly admission: OriginalOperationAdmission; readonly actorId: string; readonly generation: bigint; attempt: number; phase: "pending" | "held" | "proved" | "returning"; proof?: "closed" | "unadopted" };\nexport type ShardActivation = { unpublishedRetirement?: ShardUnpublishedRetirement; readonly originalAdmission:');
 }else if(path.endsWith("/🧩️hub/🟦️.ts")){
  one('  nextRequestId(): string;','  nextRequestId(): string;\n  retryUnpublishedClose(activation: ShardActivation): void;');
 }else if(path.endsWith("/🪪️exact-activation/🟦️.ts")){
  one('const activation: ShardActivation = { originalAdmission, slot, actorId, generation, memoryBytes,','const activation: ShardActivation = { originalAdmission, unadoptedRequestId: requestId, slot, actorId, generation, memoryBytes,');
  one('    const shardIndex = this.state.actorShard.get(actorId);\n    if (shardIndex === undefined) return;','    const held = [...this.state.originalClosures.values()].filter(owner => owner.actorId === actorId && owner.unpublishedRetirement !== undefined);\n    if (held.length > 1) throw new Error("actor-close.ambiguous-unpublished-owner");\n    if (held.length === 1) { this.disposeActivation(held[0]!); return; }\n    const shardIndex = this.state.actorShard.get(actorId);\n    if (shardIndex === undefined) return;');
  one('    const { actorId, slot } = activation;\n    if ((!retry && !activation.available) || !slot.available || this.state.shards[slot.index] !== slot) throw new Error("actor-close.worker-lost");\n    const message = { kind: "dispose", actorId, activationGeneration: activation.generation } satisfies OutboundMessage;\n    if (retry) { slot.worker.postMessage(message); return; }\n    activation.operationsAllowed = false;\n    this.state.originalClosures.set(operation, activation);\n    slot.worker.postMessage(message);',
`    const { actorId, slot } = activation;
    const opening = activation.unpublishedRetirement;
    if (retry && opening) {
      if (opening.slot !== slot || opening.admission !== activation.originalAdmission || opening.actorId !== actorId || opening.generation !== activation.generation) throw new Error("actor-close.foreign-unpublished-owner");
      if (opening.phase === "proved" || opening.phase === "returning") { this.hub.transport.retryUnpublishedClose(activation); return; }
      if (opening.phase === "pending") return;
      if (!slot.available || this.state.shards[slot.index] !== slot || slot.worker !== opening.worker) throw new Error("actor-close.worker-lost");
      if (opening.attempt >= Number.MAX_SAFE_INTEGER) throw new Error("actor-close.attempt-exhausted");
      const previous = opening.attempt; opening.attempt++; opening.phase = "pending";
      try { opening.worker.postMessage({ kind: "dispose", actorId, activationGeneration: activation.generation, closeAttempt: opening.attempt }); }
      catch (error) { opening.attempt = previous; opening.phase = "held"; throw error; }
      return;
    }
    if ((!retry && !activation.available) || !slot.available || this.state.shards[slot.index] !== slot) throw new Error("actor-close.worker-lost");
    const message = { kind: "dispose", actorId, activationGeneration: activation.generation, ...!retry && !activation.activated ? { closeAttempt: 1 } : {} } satisfies OutboundMessage;
    if (retry) { slot.worker.postMessage(message); return; }
    const previousOperations = activation.operationsAllowed, previousClosure = this.state.originalClosures.get(operation);
    if (previousClosure !== undefined && previousClosure !== activation) throw new Error("actor-close.foreign-unpublished-owner");
    activation.operationsAllowed = false;
    this.state.originalClosures.set(operation, activation);
    if (!activation.activated) activation.unpublishedRetirement = { slot, worker: slot.worker, admission: activation.originalAdmission, actorId, generation: activation.generation, attempt: 1, phase: "pending" };
    try { slot.worker.postMessage(message); } catch (error) { activation.unpublishedRetirement = undefined; if (previousClosure === undefined && this.state.originalClosures.get(operation) === activation) this.state.originalClosures.delete(operation); activation.operationsAllowed = previousOperations; throw error; }`);
 }else if(path.endsWith("/📬️request-transport/🟦️.ts")){
  one('  /** 📍 Claims the first accounted terminal Poll failure of this live activation for host reporting. */',
`  /** 🪙️ Retries only the paid return of an already authenticated unpublished worker proof. */
  retryUnpublishedClose(original: ShardActivation): void {
    const held = original.unpublishedRetirement, operation = original.originalAdmission.operation;
    if (!held || held.phase !== "proved" || this.state.originalClosures.get(operation) !== original) return;
    if (held.slot !== original.slot || held.admission !== original.originalAdmission || held.actorId !== original.actorId || held.generation !== original.generation) throw new Error("actor-close.foreign-unpublished-owner");
    held.phase = "returning";
    void (this.state.originalReturns.get(operation) ?? Promise.resolve()).then(() => this.state.originalWorkStock.returnClosed(held.admission, true)).then(() => {
      if (this.state.originalClosures.get(operation) !== original || original.unpublishedRetirement !== held) return;
      this.state.originalClosures.delete(operation); this.state.originalReturns.delete(operation);
      if (held.proof === "unadopted") {
        this.state.coreModules.release(String(original.generation));
        if (this.state.actorActivations.get(original.actorId) === original) {
          this.state.actorActivations.delete(original.actorId);
          if (this.state.actorShard.get(original.actorId) === held.slot.index) this.state.actorShard.delete(original.actorId);
          held.slot.actorIds.delete(original.actorId);
        }
        original.available = false;
      }
      if (held.slot.available && this.state.shards[held.slot.index] === held.slot && held.slot.worker === held.worker) this.hub.routing.recycleIdle(held.slot, operation);
    }).catch(() => { if (this.state.originalClosures.get(operation) === original && original.unpublishedRetirement === held) held.phase = "proved"; });
  }

  /** 📍 Claims the first accounted terminal Poll failure of this live activation for host reporting. */`);
  one('      this.closingSources.add(message.operation);\n      void this.state.originalWorkStock.returnClosed(original.originalAdmission, true).then(() => {',
`      const held = original.unpublishedRetirement;
      if (held) {
        if (held.slot !== slot || held.worker !== slot.worker || held.admission !== original.originalAdmission || held.actorId !== message.actorId || held.generation !== message.activationGeneration || held.phase === "proved" || held.phase === "returning") return;
        held.proof = "unadopted"; held.phase = "proved"; this.retryUnpublishedClose(original); return;
      }
      this.closingSources.add(message.operation);
      void this.state.originalWorkStock.returnClosed(original.originalAdmission, true).then(() => {`);
  one('original.generation !== message.activationGeneration || original.originalAdmission.generation !== message.generation) return;', 'original.generation !== message.activationGeneration || original.originalAdmission.operation !== message.operation || original.originalAdmission.generation !== message.generation) return;');
  one('      if (message.sourceClosed !== true && !original.dead || this.closingSources.has(message.operation)) return;',
`      const held = original.unpublishedRetirement;
      if (held) {
        if (held.slot !== slot || held.worker !== slot.worker || held.admission !== original.originalAdmission || held.actorId !== message.actorId || held.generation !== message.activationGeneration || held.phase !== "pending" || !Number.isSafeInteger(message.closeAttempt) || message.closeAttempt !== held.attempt) return;
        if (message.sourceClosed === false) { held.phase = "held"; return; }
        if (message.sourceClosed !== true) return;
        held.proof = "closed"; held.phase = "proved"; this.retryUnpublishedClose(original); return;
      }
      if (message.closeAttempt !== undefined || message.sourceClosed !== true && !original.dead || this.closingSources.has(message.operation)) return;`);
 }else throw Error("unexpected mapped host source: "+path);
 return source;
}
