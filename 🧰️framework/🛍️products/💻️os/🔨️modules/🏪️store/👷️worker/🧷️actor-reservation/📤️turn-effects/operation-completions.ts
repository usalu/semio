import { BROWSER_ACTOR_OPERATION_COMPLETIONS_MAXIMUM, browserActorActionOwnerMatchesV1, type BrowserActorActionOwnerV1, type BrowserActorActionResultV1, type BrowserActorOperationCompletionV1, type BrowserActorOperationStartV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import type { ActorMutationHoldV1 } from "../🛑️mutation-barrier/🟦️.ts";
import type { TypedOperationToken } from "@semio-tech/framework-actor/wire-turn/turn-result";

type Birth = { child: object; owner: BrowserActorActionOwnerV1; started: BrowserActorOperationStartV1; frontier: bigint; artifactSequence: number; posted: boolean; confirmed: boolean; emitted: boolean; token?: string; fault?: string; hold?: ActorMutationHoldV1; notify: boolean; reads?: AbortController };
type Acknowledgement = { birth: Birth; artifact?: TypedOperationToken };
const key = (operation: string, generation: string) => `${operation}:${generation}`;

/** 🏁️ Retains a terminal page until both its guest acknowledgement and action reply cross their owners. */
export class OperationCompletionRegistry {
  private readonly births = new Map<string, Birth>();
  private readonly frontiers = new Map<string, Birth>();
  private readonly acknowledgements = new WeakMap<object, Acknowledgement>();

  started(child: object, action: BrowserActorActionOwnerV1, started: BrowserActorOperationStartV1, hold?: ActorMutationHoldV1, notify = true): void {
    if (started.operationId === "0") return;
    const id = key(started.operationId, started.generation), previous = this.births.get(id);
    if (previous) {
      if (previous.child !== child || !browserActorActionOwnerMatchesV1(previous.owner, action)) throw Error("operation-completion-conflicting-owner");
      hold?.finish(false);
      return;
    }
    if (this.births.size >= BROWSER_ACTOR_OPERATION_COMPLETIONS_MAXIMUM) {
      const completed = [...this.births].find(([, birth]) => birth.emitted);
      if (!completed) throw Error("operation-completion-capacity");
      this.remove(completed[0], completed[1]);
    }
    const { scope, verifiedSurfaceId, appChannelVersion, activationGeneration, instanceId, surfaceRevision, actionSequence } = action;
    if (this.frontiers.has(id)) throw Error("operation-completion-conflicting-frontier");
    const birth = { child, owner: { scope: { ...scope }, verifiedSurfaceId, appChannelVersion, activationGeneration, instanceId, surfaceRevision, actionSequence }, started: { ...started }, frontier: BigInt(started.generation), artifactSequence: -1, posted: false, confirmed: false, emitted: false, hold, notify };
    this.births.set(id, birth);
    this.frontiers.set(id, birth);
  }

  /** 🔑 Lends read authority only while the matching issued operation has no terminal result. */
  captureDocumentRead(child: object, operation: bigint, generation: bigint) {
    const id = key(operation.toString(), generation.toString());
    const birth = this.births.get(id);
    if (!birth || birth.child !== child || birth.token !== undefined) return undefined;
    birth.reads ??= new AbortController();
    const { signal } = birth.reads;
    return {
      owner: birth.owner,
      signal,
      active: () => !signal.aborted && this.births.get(id) === birth && birth.token === undefined,
    };
  }

  observeArtifact(child: object, token: TypedOperationToken, acknowledgement: object, before: bigint): void {
    const birth = this.frontiers.get(key(token.operation.toString(), before.toString()));
    if (!birth || birth.child !== child || birth.owner.instanceId !== token.receiver || birth.token !== undefined || token.sequence <= birth.artifactSequence) return;
    this.acknowledgements.set(acknowledgement, { birth, artifact: token });
  }

  observe(child: object, token: TypedOperationToken, acknowledgement: object, guestFault?: string): boolean {
    const fault = guestFault === undefined ? undefined : Array.from(guestFault).slice(0, 4096).join("");
    const birth = this.frontiers.get(key(token.operation.toString(), token.generation.toString()));
    if (!birth || birth.child !== child || birth.owner.instanceId !== token.receiver || token.sequence <= birth.artifactSequence) return false;
    const identity = `${token.receiver}:${token.operation}:${token.generation}:${token.sequence}:${token.attempt}`;
    if (birth.token !== undefined && (birth.token !== identity || birth.fault !== fault)) throw Error("operation-completion-conflicting-terminal");
    birth.token = identity;
    birth.reads?.abort();
    birth.fault = fault;
    this.acknowledgements.set(acknowledgement, { birth });
    return birth.notify;
  }

  confirm(child: object, acknowledgement: object): BrowserActorOperationCompletionV1 | undefined {
    const observed = this.acknowledgements.get(acknowledgement);
    if (!observed || observed.birth.child !== child) return;
    const { birth, artifact } = observed;
    if (this.births.get(key(birth.started.operationId, birth.started.generation)) !== birth) return;
    this.acknowledgements.delete(acknowledgement);
    if (artifact !== undefined) {
      if (birth.token !== undefined || artifact.generation !== birth.frontier + 1n || artifact.sequence <= birth.artifactSequence) return;
      const next = key(birth.started.operationId, artifact.generation.toString());
      if (this.frontiers.has(next)) throw Error("operation-completion-conflicting-frontier");
      this.frontiers.delete(key(birth.started.operationId, birth.frontier.toString()));
      birth.frontier = artifact.generation;
      birth.artifactSequence = artifact.sequence;
      this.frontiers.set(next, birth);
      return;
    }
    birth.confirmed = true;
    return this.completion(birth);
  }

  markPosted(child: object, result: BrowserActorActionResultV1): BrowserActorOperationCompletionV1 | undefined {
    if (result.outcome !== "guest-applied") {
      for (const [id, birth] of this.births) {
        if (birth.child !== child || birth.posted || !browserActorActionOwnerMatchesV1(birth.owner, result)) continue;
        this.remove(id, birth);
        birth.reads?.abort();
        birth.hold?.finish(false);
      }
      return;
    }
    if (!result.started) return;
    const birth = this.births.get(key(result.started.operationId, result.started.generation));
    if (!birth || birth.child !== child || !browserActorActionOwnerMatchesV1(birth.owner, result)) return;
    birth.posted = true;
    return this.completion(birth);
  }

  private completion(birth: Birth): BrowserActorOperationCompletionV1 | undefined {
    if (!birth.posted || !birth.confirmed || birth.emitted) return;
    birth.emitted = true;
    birth.hold?.finish(true);
    if (!birth.notify) return;
    return { kind: "browser-actor-operation-completion", ...birth.owner, started: birth.started,
      ...(birth.artifactSequence < 0 ? {} : { artifactPublished: true }),
      ...(birth.fault === undefined ? {} : { fault: birth.fault }) };
  }

  private remove(id: string, birth: Birth): void {
    this.births.delete(id);
    this.frontiers.delete(key(birth.started.operationId, birth.frontier.toString()));
  }

  close(): void {
    for (const birth of this.births.values()) {
      birth.reads?.abort();
      if (!birth.emitted) birth.hold?.finish(false);
    }
    this.births.clear();
    this.frontiers.clear();
  }
}
