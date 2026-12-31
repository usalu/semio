import type { ActorMutationBarrierV1 } from "./🟦️.ts";

/** 🪪️ The captured owner of one internal mutation preparation. */
export type ActorMutationPreparationAddressV1 = Readonly<{ scope: Readonly<{ spaceId: string; documentId: string }>; clientInstanceId: string; activationGeneration: string; requestId: string }>;
export type ActorMutationIngressCoverageV1 = Readonly<{ actorAction: boolean; legacySend: boolean; childFollowup: boolean; cancellation: boolean }>;
export type ActorMutationPreparationResultV1 = Readonly<{ status: "ready"; revision: bigint }> | Readonly<{ status: "refused" | "stale" | "cancelled" | "failed" }>;
type Entry = { address: ActorMutationPreparationAddressV1; lease: NonNullable<ReturnType<ActorMutationBarrierV1["pause"]>>; controller: AbortController; ready: boolean; detach(): void };
const id = (value: unknown): value is string => typeof value === "string" && value.length > 0 && new TextEncoder().encode(value).length <= 256 && !/[\u0000-\u001f\u007f]/u.test(value);
const exact = (value: unknown, fields: string): value is Record<string, unknown> => typeof value === "object" && value !== null && !Array.isArray(value) && Object.keys(value).sort().join(",") === fields;
function address(value: unknown): ActorMutationPreparationAddressV1 | null {
  if (!exact(value, "activationGeneration,clientInstanceId,requestId,scope") || !exact(value.scope, "documentId,spaceId")) return null;
  const { clientInstanceId, activationGeneration, requestId } = value, { spaceId, documentId } = value.scope;
  if (!id(spaceId) || !id(documentId) || typeof clientInstanceId !== "string" || !/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/u.test(clientInstanceId)
    || typeof requestId !== "string" || !/^(?!0{32}$)[0-9a-f]{32}$/u.test(requestId)
    || typeof activationGeneration !== "string" || !/^[1-9][0-9]{0,19}$/u.test(activationGeneration) || BigInt(activationGeneration) > 0xffffffffffffffffn) return null;
  return { scope: { spaceId, documentId }, clientInstanceId, activationGeneration, requestId };
}
const same = (left: ActorMutationPreparationAddressV1, right: ActorMutationPreparationAddressV1): boolean => left.scope.spaceId === right.scope.spaceId && left.scope.documentId === right.scope.documentId && left.clientInstanceId === right.clientInstanceId && left.activationGeneration === right.activationGeneration && left.requestId === right.requestId;

/** 🚧️ Internal proof-controlled coordinator; it is not an exposed worker ready endpoint. */
export class ActorMutationPreparationV1 {
  private entry: Entry | null = null;
  private readonly ports: Readonly<{ barrier: ActorMutationBarrierV1; current(owner: ActorMutationPreparationAddressV1): boolean; coverage(): ActorMutationIngressCoverageV1; readRevision(signal: AbortSignal): Promise<bigint> }>;
  private readonly timeoutMs: number;
  constructor(ports: Readonly<{ barrier: ActorMutationBarrierV1; current(owner: ActorMutationPreparationAddressV1): boolean; coverage(): ActorMutationIngressCoverageV1; readRevision(signal: AbortSignal): Promise<bigint> }>, timeoutMs = 30_000) {
    this.ports = ports;
    this.timeoutMs = timeoutMs;
    if (!Number.isSafeInteger(timeoutMs) || timeoutMs < 1 || timeoutMs > 300_000) throw Error("actor-mutation-prepare.invalid-timeout");
  }
  private held(entry: Entry): boolean { try { return this.entry === entry && entry.lease.current() && this.ports.current(entry.address); } catch { return false; } }
  private covered(): boolean { try { const c = this.ports.coverage(); return c.actorAction === true && c.legacySend === true && c.childFollowup === true && c.cancellation === true; } catch { return false; } }
  private release(entry: Entry): void { if (this.entry !== entry) return; this.entry = null; entry.controller.abort(); entry.lease.release(); entry.detach(); }
  current(value: unknown): boolean {
    const parsed = address(value), entry = this.entry;
    return parsed !== null && entry !== null && entry.ready && same(parsed, entry.address) && this.held(entry) && this.covered();
  }
  cancel(value: unknown): boolean {
    const parsed = address(value), entry = this.entry;
    if (parsed === null || entry === null || !same(parsed, entry.address)) return false;
    this.release(entry);
    return true;
  }
  async prepare(value: unknown, signal: AbortSignal): Promise<ActorMutationPreparationResultV1> {
    const parsed = address(value);
    if (signal.aborted) return { status: "cancelled" };
    if (parsed === null || this.entry !== null || !this.covered()) return { status: "refused" };
    try { if (!this.ports.current(parsed)) return { status: "stale" }; } catch { return { status: "stale" }; }
    const lease = this.ports.barrier.pause();
    if (lease === null) return { status: "refused" };
    const controller = new AbortController();
    let entry!: Entry;
    const cancel = (): void => this.release(entry);
    const timer = setTimeout(cancel, this.timeoutMs);
    entry = { address: parsed, lease, controller, ready: false, detach: () => { clearTimeout(timer); signal.removeEventListener("abort", cancel); } };
    this.entry = entry;
    signal.addEventListener("abort", cancel, { once: true });
    if (signal.aborted) cancel();
    let ready = false;
    try {
      if (!await lease.wait(controller.signal)) return { status: controller.signal.aborted ? "cancelled" : "refused" };
      if (!this.held(entry)) return { status: "stale" };
      if (!this.covered()) return { status: "refused" };
      const stopped = new Promise<never>((_, reject) => {
        if (controller.signal.aborted) reject(Error("actor-mutation-prepare.cancelled"));
        else controller.signal.addEventListener("abort", () => reject(Error("actor-mutation-prepare.cancelled")), { once: true });
      });
      const revision = await Promise.race([this.ports.readRevision(controller.signal), stopped]);
      if (controller.signal.aborted) return { status: "cancelled" };
      if (!this.held(entry)) return { status: "stale" };
      if (!this.covered()) return { status: "refused" };
      if (typeof revision !== "bigint" || revision < 0n || revision > 0xffffffffffffffffn) return { status: "failed" };
      entry.ready = true;
      ready = true;
      return { status: "ready", revision };
    } catch { return { status: controller.signal.aborted ? "cancelled" : "failed" }; }
    finally { if (!ready) this.release(entry); }
  }
}
