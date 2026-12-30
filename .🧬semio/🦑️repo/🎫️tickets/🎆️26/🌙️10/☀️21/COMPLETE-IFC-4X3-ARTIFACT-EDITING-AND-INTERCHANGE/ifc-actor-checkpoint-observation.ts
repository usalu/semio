import type { OpenedActorV1, OpenedArtifactV1, EditWitnessV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened/🟦️.ts";
import type { DocumentOpenCheckpointV1, DocumentScope } from "@semio-tech/framework/directory/schema";
import type { WireFrontierSummary } from "@semio-tech/framework-replication";
import { CANONICAL_CHECKPOINT_PAIR_MEDIA_TYPE_V1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🚪️io/🧱️binary/🪢️checkpoint-pair/🟦️.ts";
import { readIfcCheckpoint } from "./ifc-checkpoint-binding";

type Binding = Readonly<{ scope: DocumentScope; selection: DocumentOpenCheckpointV1; acknowledged: WireFrontierSummary }>;

/** 🔐 Actor-owned capability: no credential or arbitrary URL crosses the witness interface. */
export interface ActorCheckpointOwnerProposalV1 {
  readonly actor: OpenedActorV1;
  capture(signal: AbortSignal): Promise<Readonly<{ binding: Binding; assertCurrent(): void }>>;
  readPair(signal: AbortSignal): Promise<Response>;
}

/** 🪢 Reads one actor's independently selected checkpoint and returns only bounded verified evidence. */
export async function observeActorCheckpointV1(context: OpenedArtifactV1, actor: OpenedActorV1, owner: ActorCheckpointOwnerProposalV1) {
  const signal = AbortSignal.any([context.signal, AbortSignal.timeout(30_000)]);
  signal.throwIfAborted();
  if ((actor !== "a" && actor !== "b") || owner.actor !== actor || !context.spaceId.trim() || !context.documentId.trim()) throw Error("actor-checkpoint.scope");
  const held = await new Promise<Awaited<ReturnType<ActorCheckpointOwnerProposalV1["capture"]>>>((resolve, reject) => {
    const abort = () => { signal.removeEventListener("abort", abort); reject(signal.reason ?? Error("Cancelled")); };
    signal.addEventListener("abort", abort, { once: true });
    if (signal.aborted) abort();
    else void Promise.resolve().then(() => { signal.throwIfAborted(); return owner.capture(signal); }).then(resolve, reject).finally(() => signal.removeEventListener("abort", abort));
  });
  held.assertCurrent();
  signal.throwIfAborted();
  const binding = structuredClone(held.binding);
  if (binding.scope.spaceId !== context.spaceId || binding.scope.documentId !== context.documentId) throw Error("actor-checkpoint.scope");
  const path = `/spaces/${encodeURIComponent(context.spaceId)}/documents/${encodeURIComponent(context.documentId)}/active-checkpoint/pair`;
  const result = await readIfcCheckpoint(binding, signal, async (asked, media, signal) => {
    held.assertCurrent();
    if (asked !== path || media !== CANONICAL_CHECKPOINT_PAIR_MEDIA_TYPE_V1) throw Error("actor-checkpoint.route");
    const response = await owner.readPair(signal);
    try { held.assertCurrent(); signal.throwIfAborted(); return response; }
    catch (error) { void response.body?.cancel().catch(() => undefined); throw error; }
  });
  held.assertCurrent();
  signal.throwIfAborted();
  return result;
}

/** 👥 One retained witness adapter; supplied owners must come from the runner's two real actor sessions. */
export function actorCheckpointWitnessProposalV1(a: ActorCheckpointOwnerProposalV1, b: ActorCheckpointOwnerProposalV1): EditWitnessV1 {
  if (a === b || a.actor !== "a" || b.actor !== "b") throw Error("actor-checkpoint.distinct");
  return {
    id: "ifc-actor-checkpoint",
    async observe(_stage, context) {
      const stop = new AbortController();
      const scopedContext = { ...context, signal: AbortSignal.any([context.signal, stop.signal]) };
      try {
        const [left, right] = await Promise.all([observeActorCheckpointV1(scopedContext, "a", a), observeActorCheckpointV1(scopedContext, "b", b)]);
        if (left.checkpointId !== right.checkpointId || left.descriptorDigestV1 !== right.descriptorDigestV1 || left.head !== right.head || left.aggregateSha256 !== right.aggregateSha256) throw Error("actor-checkpoint.diverged");
        return { a: left, b: right };
      } finally { stop.abort(Error("actor checkpoint observation ended")); }
    },
  };
}
