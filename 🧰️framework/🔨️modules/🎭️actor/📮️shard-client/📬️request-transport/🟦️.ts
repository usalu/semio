import type { ShardClientState } from "../🗃️state/🟦️.ts";
import type { ShardClientHubPort } from "../🧩️hub/🟦️.ts";
import { hopTraceEpochNowMs } from "../../../⏱️trace/🟦️.ts";
import type { OwnedActorTurnOutput } from "../../🪪️activation/🚪️instance/📥️output/🟦️.ts";
import { type ShardActivation, type ShardSlot, graftWorkerStack } from "../🔐️activation/🟦️.ts";
import { describeShardMessageError, describeShardWorkerError, formatShardWorkerFault, freshHeartbeatState } from "../💓️heartbeat/🟦️.ts";
import { type InboundMessage, type OutboundMessage, publishShardWorkerTurnSpans } from "../📨️messages/🟦️.ts";

/** 📬️ Spawns shard workers, posts correlated requests and settles them from the per-worker inbound messages. */
export class ShardRequestTransport {
  private readonly state: ShardClientState;
  private readonly hub: ShardClientHubPort;
  private readonly closingSources = new Set<bigint>();
  private readonly terminalActorFailures = new WeakMap<Error, ShardActivation>();
  private readonly reportedTerminalActors = new WeakSet<ShardActivation>();
  private readonly announcedTerminalActors = new WeakSet<ShardActivation>();
  private readonly unfinishedCommands = new Set<string>();
  constructor(hub: ShardClientHubPort) { this.hub = hub; this.state = hub.state; }

  /** 📍 Claims the first accounted terminal Poll failure of this live activation for host reporting. */
  takeTerminalActorFailure(error: unknown, activation: ShardActivation): boolean {
    if (!(error instanceof Error) || this.terminalActorFailures.get(error) !== activation ||
      this.reportedTerminalActors.has(activation) ||
      this.hub.activations.inboundActivation(activation.slot, activation.actorId, activation.generation) !== activation) return false;
    this.reportedTerminalActors.add(activation);
    return true;
  }

  spawnShard(index: number): ShardSlot {
    const worker = this.state.createWorker(index);
    const slot: ShardSlot = { index, worker, available: true, heartbeat: freshHeartbeatState(this.state.now()), pendingRequestIds: new Set(), actorIds: new Set() };
    worker.onmessage = (event) => this.handleMessage(slot, event.data as InboundMessage);
    worker.onerror = (error) => {
      if (this.state.shards[index] !== slot) return;
      const detail = describeShardWorkerError(error);
      this.loseShard(slot, `shard ${index} worker crashed: ${detail}`);
    };
    worker.onmessageerror = (event) => {
      if (this.state.shards[index] !== slot) return;
      const detail = describeShardMessageError(index, event);
      this.loseShard(slot, `shard ${index} worker crashed: ${detail}`);
    };
    if (this.state.heartbeatSabView) worker.postMessage({ kind: "attachHeartbeatSab", shardIndex: index, sab: this.state.heartbeatSabView.buffer });
    return slot;
  }

  /** 🧯️ A worker that died with actors on it is replaced and they are reported lost, like a silent one; an empty one only stops taking work. */
  private loseShard(slot: ShardSlot, detail: string): void {
    if (slot.actorIds.size === 0) return this.failShard(slot, new Error(detail));
    const actorIds = this.hub.routing.terminate(slot.index, detail);
    this.hub.routing.rebuild(slot.index);
    this.state.onShardLost?.(slot.index, actorIds);
  }

  /** 💬️ Per-worker inbound dispatch. `"frame"` is checked BEFORE the generic `pending`-lookup path
   * below (`"result"`'s implicit fallthrough) — mirroring `🟨️shard-worker.js`'s own `deliverEffectResult`
   * ordering note (🧪️ terra-web-bridges): an inbound `"frame"` carries no `requestId` of its own and is
   * never an answer this class is waiting on, so falling through to the generic path would look up a
   * `requestId` nothing ever registered and silently no-op, masking a real effect-request. */
  private handleMessage(slot: ShardSlot, message: InboundMessage): void {
    const answeredAtEpochMs = hopTraceEpochNowMs();
    if (!slot.available || this.state.shards[slot.index] !== slot) return;
    this.hub.watchdog.noteLiveness(slot, this.state.now());
    if (message.kind === "heartbeat") {
      this.hub.watchdog.recordHeartbeat(slot, message.turnSeq, this.state.now(), message.phase ?? null);
      return;
    }
    if (message.kind === "result" && message.beat && typeof message.beat.turnSeq === "number") this.hub.watchdog.recordHeartbeat(slot, message.beat.turnSeq, this.state.now(), message.beat.phase ?? null);
    if (message.kind === "worker-fault") {
      const detail = formatShardWorkerFault(slot.index, message);
      this.state.onActorTrap?.(message.actorId ?? "*", detail, message.fault);
      return;
    }
    if (message.kind === "guest-trace") {
      const traces = ((globalThis as { __semioGuestTraces?: Record<string, unknown[]> }).__semioGuestTraces ??= {});
      (traces[message.actorId] ??= []).push(message.trace);
      console.info(`[semio-guest-trace] actor ${message.actorId} generation ${message.activationGeneration}: globalThis.__semioGuestTraces[${JSON.stringify(message.actorId)}]`);
      return;
    }
    if (message.kind === "trap") {
      if ((message.actorId === "*" && message.activationGeneration === null) || this.hub.activations.inboundActivation(slot, message.actorId, message.activationGeneration)) {
        this.state.onActorTrap?.(message.actorId, message.message);
        const dead = message.actorId === "*" ? undefined : this.hub.activations.inboundActivation(slot, message.actorId, message.activationGeneration);
        if (dead) this.hub.activations.bury(dead);
        if (message.actorId !== "*") this.state.onActorDead?.(message.actorId, message.message);
      }
      return;
    }
    if (message.kind === "frame") {
      const activation = this.hub.activations.inboundActivation(slot, message.actorId, message.activationGeneration);
      if (activation) this.hub.effects.handleInboundFrame(activation, message.frame);
      return;
    }
    if (message.kind === "original-turn-receipt" || message.kind === "original-producer-held") {
      const operation = message.kind === "original-turn-receipt" ? message.receipt.input.operation : message.operation;
      const generation = message.kind === "original-turn-receipt" ? message.receipt.input.generation : message.generation;
      const original = this.state.originalClosures.get(operation) ?? this.state.actorActivations.get(message.actorId);
      if (!original || original.slot !== slot || original.actorId !== message.actorId || original.generation !== message.activationGeneration || original.originalAdmission.operation !== operation || original.originalAdmission.generation !== generation) return;
      const before = this.state.originalReturns.get(operation) ?? Promise.resolve();
      const returned = before.then(() => message.kind === "original-turn-receipt" ? this.state.originalWorkStock.receive(original.originalAdmission, message.receipt) : this.state.originalWorkStock.hold(original.originalAdmission, message.refusal));
      this.state.originalReturns.set(operation, returned);
      void returned.catch(refusal => slot.worker.postMessage({ kind: "original-root-refusal", actorId: original.actorId, activationGeneration: original.generation, refusal }));
      return;
    }
    if (message.kind === "original-succession-request") {
      const original = this.state.originalClosures.get(message.operation) ?? this.state.actorActivations.get(message.actorId);
      const known = original && original.slot === slot && original.actorId === message.actorId && original.generation === message.activationGeneration && original.originalAdmission.operation === message.operation && original.originalAdmission.generation === message.generation;
      const drawn = known ? this.state.originalWorkStock.succeed(original.originalAdmission) : Promise.reject(new Error("original-bootstrap.foreign-admission"));
      void drawn.then((admission) => slot.worker.postMessage({ kind: "original-succession-result", request: message.request, admission }), (refusal) => slot.worker.postMessage({ kind: "original-succession-result", request: message.request, refusal }));
      return;
    }
    if (message.kind === "core-module") {
      const activation = this.state.actorActivations.get(message.actorId);
      if (activation && activation.available && activation.slot === slot && activation.generation === message.activationGeneration) void this.state.coreModules.acquire(String(activation.generation), message.url, message.module, activation.memoryBytes);
      return;
    }
    if (message.kind === "original-activation-unadopted") {
      const original = this.state.originalClosures.get(message.operation);
      if (!original || original.slot !== slot || original.actorId !== message.actorId || original.generation !== message.activationGeneration || original.originalAdmission.operation !== message.operation || original.originalAdmission.generation !== message.generation || original.unadoptedRequestId !== message.requestId || original.activated || this.closingSources.has(message.operation)) return;
      this.closingSources.add(message.operation);
      void this.state.originalWorkStock.returnClosed(original.originalAdmission, true).then(() => {
        this.state.originalClosures.delete(message.operation);
        this.state.originalReturns.delete(message.operation);
        this.state.coreModules.release(String(original.generation));
        if (this.state.actorActivations.get(original.actorId) === original) {
          this.state.actorActivations.delete(original.actorId);
          if (this.state.actorShard.get(original.actorId) === slot.index) this.state.actorShard.delete(original.actorId);
          slot.actorIds.delete(original.actorId);
        }
        original.available = false;
        this.hub.routing.recycleIdle(slot, message.operation);
      }).catch(() => {}).finally(() => this.closingSources.delete(message.operation));
      return;
    }
    if (message.kind === "original-source-close") {
      const original = this.state.originalClosures.get(message.operation);
      if (!original || original.slot !== slot || original.actorId !== message.actorId || original.generation !== message.activationGeneration || original.originalAdmission.generation !== message.generation) return;
      if (message.sourceClosed !== true && !original.dead || this.closingSources.has(message.operation)) return;
      this.closingSources.add(message.operation);
      void (this.state.originalReturns.get(message.operation) ?? Promise.resolve()).then(() => this.state.originalWorkStock.returnClosed(original.originalAdmission, true)).then(() => { this.state.originalClosures.delete(message.operation); this.state.originalReturns.delete(message.operation); this.hub.routing.recycleIdle(slot, message.operation); }).catch(() => {}).finally(() => this.closingSources.delete(message.operation));
      return;
    }
    const entry = this.state.pending.get(message.requestId);
    if (!entry || entry.slot !== slot || this.state.shards[slot.index] !== slot) return;
    if (message.kind === "result" && message.ok && message.timings) publishShardWorkerTurnSpans(message.timings, answeredAtEpochMs, entry.actorId);
    if (entry.output && !entry.output.captureResponse(message)) { entry.reject(new Error("actor-output.response-refused")); return; }
    try {
      this.state.pending.delete(message.requestId);
      slot.pendingRequestIds.delete(message.requestId);
      if (entry.kind === "turn" && entry.actorId !== "") this.state.actorsPastFirstTurn.add(entry.actorId);
      this.recomputeOldestPending(slot);
      if (message.ok) {
        const last = Array.isArray(message.value) ? message.value.at(-1) : message.value;
        if (entry.kind === "turn" && (last as { status?: { tag?: string } } | undefined)?.status?.tag === "idle") this.unfinishedCommands.delete(entry.actorId);
        entry.resolve(message.value);
      }
      else {
        const error = graftWorkerStack(entry.actorId, message.error, message.stack, message.type, message.framesBytes, message.retryableLifecycle, message.fault);
        const terminal = message.terminalActor;
        if (terminal && !message.retryableLifecycle && typeof terminal.activationGeneration === "bigint" &&
          terminal.actorId === entry.actorId && terminal.activationGeneration === entry.activationGeneration) {
          const activation = this.hub.activations.inboundActivation(slot, terminal.actorId, terminal.activationGeneration);
          if (activation) this.terminalActorFailures.set(error, activation);
          if (activation && !this.announcedTerminalActors.has(activation)) {
            this.announcedTerminalActors.add(activation);
            this.state.onActorTerminal?.(terminal.actorId, error.message, this.unfinishedCommands.delete(terminal.actorId));
          }
        }
        entry.reject(error);
      }
    } catch (error) { entry.reject(error); }
  }

  private recomputeOldestPending(slot: ShardSlot): void {
    let oldest: number | null = null;
    for (const requestId of slot.pendingRequestIds) {
      const entry = this.state.pending.get(requestId);
      if (!entry) continue;
      if (oldest === null || entry.startedAtMs < oldest) oldest = entry.startedAtMs;
    }
    slot.heartbeat.oldestPendingStartedAtMs = oldest;
  }

  /** 🩹️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (T-P4 fix): before this, `failShard` rejected every
   * in-flight request but left `this.actorShard`/`slot.actorIds` untouched — verified by reading the
   * pre-fix source: only `pendingRequestIds` and `heartbeat.oldestPendingStartedAtMs` were cleared.
   * That meant a shard whose worker died via `onerror` (which calls `failShard` directly, WITHOUT
   * `terminate()`+`rebuild()` — see `spawnShard`'s `worker.onerror` below) kept every one of its
   * actors routed to it: a later `activate()`/`turn()` for the same `actorId` would `postMessage` into
   * the same dead worker and hang forever, undetectable until the heartbeat watchdog's own 3-strike
   * ladder eventually caught it. Clearing the routing here means a dead shard stops receiving newly
   * routed work immediately, not only after `rebuild()` runs. */
  failShard(slot: ShardSlot, error: Error): void {
    slot.available = false;
    for (const requestId of slot.pendingRequestIds) {
      const entry = this.state.pending.get(requestId);
      if (!entry) continue;
      this.state.pending.delete(requestId);
      entry.reject(error);
    }
    slot.pendingRequestIds.clear();
    slot.heartbeat.oldestPendingStartedAtMs = null;
    for (const actorId of slot.actorIds) {
      this.hub.effects.abortOutstandingEffects(actorId);
      const activation = this.state.actorActivations.get(actorId);
      if (activation?.slot === slot) {
        activation.available = false;
        this.state.coreModules.release(String(activation.generation));
        if (activation.instance) activation.instance.failure = "worker-lost";
      }
      this.state.actorShard.delete(actorId);
    }
    slot.actorIds.clear();
  }

  rejectActorPending(slot: ShardSlot, actorId: string, error: Error): void {
    for (const requestId of [...slot.pendingRequestIds]) {
      const entry = this.state.pending.get(requestId);
      if (entry?.actorId !== actorId) continue;
      this.state.pending.delete(requestId);
      slot.pendingRequestIds.delete(requestId);
      entry.reject(error);
    }
    this.recomputeOldestPending(slot);
  }

  nextRequestId(): string {
    if (this.state.requestSeq >= Number.MAX_SAFE_INTEGER) throw new Error("shard-request.sequence-exhausted");
    this.state.requestSeq += 1;
    return `r${this.state.requestSeq}`;
  }

  send<T>(slot: ShardSlot, message: OutboundMessage, requestId: string | null, posted?: () => void, output: OwnedActorTurnOutput | null = null): Promise<T> {
    if (requestId === null) {
      slot.worker.postMessage(message);
      posted?.();
      return Promise.resolve(undefined as T);
    }
    return new Promise<T>((resolve, reject) => {
      const startedAtMs = this.state.now();
      const actorId = "actorId" in message ? message.actorId : "";
      const firstTurn = message.kind === "turn" && actorId !== "" && !this.state.actorsPastFirstTurn.has(actorId);
      const activationGeneration = message.kind === "turn" || message.kind === "frame" ? message.activationGeneration : undefined;
      this.state.pending.set(requestId, { resolve: resolve as (value: unknown) => void, reject, slot, startedAtMs, actorId, activationGeneration, kind: message.kind, firstTurn, output });
      slot.pendingRequestIds.add(requestId);
      if (message.kind === "turn" && message.commandPage !== undefined) this.unfinishedCommands.add(actorId);
      if (slot.heartbeat.oldestPendingStartedAtMs === null) slot.heartbeat.oldestPendingStartedAtMs = startedAtMs;
      try { slot.worker.postMessage(message.kind === "turn" ? { ...message, postedAtEpochMs: hopTraceEpochNowMs() } : message); posted?.(); }
      catch (error) {
        this.state.pending.delete(requestId);
        slot.pendingRequestIds.delete(requestId);
        this.recomputeOldestPending(slot);
        reject(error);
      }
    });
  }
}
