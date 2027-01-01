import { BROWSER_ACTOR_OPERATION_COMPLETIONS_MAXIMUM } from "@semio-tech/framework/browser-bundle/action-handoff";
import { beginCurrentByteFileReadV1, CURRENT_BYTE_RANGE_MAXIMUM_BYTES, type BrowserDocumentQueryOwner, type CurrentByteRange } from "@semio-tech/framework/browser-bundle/document-query";
import { encodeFaultPack } from "@semio-tech/framework/packs";
import { browserBlobStore } from "../../🧱️blob-cache/🗄️store/🟦️.ts";
import { fetchWantedBlobBytes } from "../../🫧️blob-transfer/🙋️want/🟦️.ts";
import type { ReservationHub } from "../🧩️hub/🟦️.ts";
import type { ReservationSession } from "../🗃️state/🟦️.ts";

const maximumActiveRanges = 4;
const maximumRangeWait = 30_000;

let shared: ReturnType<typeof browserBlobStore> | undefined;
async function loadBlob(hash: string, signal: AbortSignal): Promise<Uint8Array | undefined> {
  const store = shared ??= browserBlobStore({ factory: globalThis.indexedDB });
  const local = async () => (await store.get(hash))?.bytes;
  return (await local()) ?? fetchWantedBlobBytes(hash, local, signal);
}

const rangeFault = (error: unknown) => encodeFaultPack({
  message: error instanceof Error ? error.message.slice(0, 256) : "current-byte-range.failed",
});

type Child = NonNullable<ReservationSession["child"]>;

declare module "../🧩️hub/🟦️.ts" {
  interface ReservationCollaborators { currentByteRanges: ReservationCurrentByteRanges }
}

/** 🪪 Answers a bounded source request on the exact signed operation that issued it. */
export class ReservationCurrentByteRanges {
  private readonly pending = new Set<bigint>();
  private activeRanges = 0;
  private readonly hub: ReservationHub;
  private readonly load: typeof loadBlob;

  constructor(hub: ReservationHub, load = loadBlob) {
    this.hub = hub;
    this.load = load;
  }

  schedule(child: Child, request: CurrentByteRange): void {
    const { session } = this.hub;
    if (this.pending.has(request.req)) throw Error("current-byte-range.duplicate");
    if (this.pending.size >= BROWSER_ACTOR_OPERATION_COMPLETIONS_MAXIMUM) throw Error("current-byte-range.request-limit");
    this.pending.add(request.req);
    const held = session.operationCompletions.captureDocumentRead(child, request.operation, request.generation);
    const admit = held !== undefined && this.activeRanges < maximumActiveRanges;
    if (admit) this.activeRanges++;
    const binding = session.documentBinding;
    const generation = session.documentBindingGeneration;
    const clientInstanceId = session.artifact.openClientInstanceId;
    const activation = session.generation;
    const sourceCurrent = () => {
      this.hub.backbone.assertDocumentOwnerCurrent();
      if (session.closed || session.abort.signal.aborted || session.child !== child ||
          session.documentBinding !== binding || session.documentBindingGeneration !== generation ||
          session.artifact.openClientInstanceId !== clientInstanceId || session.generation !== activation) {
        throw Error("current-byte-range.retired");
      }
    };
    const deadline = new AbortController();
    const timer = setTimeout(() => deadline.abort(), maximumRangeWait);
    const signal = AbortSignal.any(held === undefined
      ? [session.abort.signal, deadline.signal]
      : [session.abort.signal, held.signal, deadline.signal]);
    let inTurn = false;

    const work = async () => {
      sourceCurrent();
      if (binding === null || !clientInstanceId || !held?.active()) throw Error("current-byte-range.unowned");
      if (!admit) throw Error("current-byte-range.capacity");
      const surfaceKey = session.windowKindId;
      const surfaceRevision = session.renderedSurfaceRevisions.get(surfaceKey);
      if (surfaceRevision === undefined) throw Error("current-byte-range.surface-unavailable");
      const { scope, verifiedSurfaceId, activationGeneration } = held.owner;
      const queryOwner: BrowserDocumentQueryOwner = { ...scope, clientInstanceId, verifiedSurfaceId, activationGeneration, surfaceKey, surfaceRevision };
      const read = await beginCurrentByteFileReadV1((payload, querySignal) => {
        sourceCurrent();
        const ask = () => this.hub.actions.queryRangeReceiptInTurn(queryOwner, payload, querySignal);
        return inTurn ? ask() : this.hub.lanes.enqueueTurn(ask);
      }, this.load, { signal, active: held.active }, request.revision);
      const bytes = await read.readRange(request.url, request.from, request.to, CURRENT_BYTE_RANGE_MAXIMUM_BYTES);
      return { read, bytes };
    };

    const complete = async () => {
      let result: Awaited<ReturnType<typeof work>> | undefined;
      let error: unknown;
      try { result = await work(); }
      catch (refusal) { error = refusal; }
      try {
        await this.hub.lanes.enqueueTurn(async () => {
          sourceCurrent();
          if (held?.signal.aborted) return;
          if (result !== undefined) {
            inTurn = true;
            try { await result.read.assertCurrent(request.url); }
            catch (refusal) { error = refusal; }
            finally { inTurn = false; }
          }
          sourceCurrent();
          if (held?.signal.aborted) return;
          const outcome = result !== undefined && error === undefined
            ? { tag: "ok", val: result.bytes }
            : { tag: "fault", val: rangeFault(error) };
          const turn = await this.hub.lanes.invokePoll(child, [{ tag: "completed", val: { req: request.req, outcome } }], null, sourceCurrent);
          await this.hub.patches.driveTurnResult(turn, child, sourceCurrent);
        });
      } finally {
        if (admit) this.activeRanges--;
        result?.bytes.fill(0);
      }
    };

    void complete().catch(() => {
      try { sourceCurrent(); }
      catch { return; }
      this.hub.retirement.close();
    }).finally(() => {
      clearTimeout(timer);
      this.pending.delete(request.req);
    });
  }
}
