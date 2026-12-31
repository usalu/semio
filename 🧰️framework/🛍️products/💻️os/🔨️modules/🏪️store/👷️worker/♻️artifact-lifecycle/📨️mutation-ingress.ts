/** 📨️ Owns the intake order and bounded waiting work of a document's local mutations. */
import { DOCUMENT_BACKBONE_RETENTION_LIMITS, type MutationEnvelope } from "@semio-tech/framework-replication";
import { PENDING_MUTATIONS_QUEUE_LIMIT } from "../⚙️constants/🟦️.ts";
import { artifacts, type ArtifactState } from "../🧾️document-state/🟦️.ts";

export type LocalMutationResult = readonly MutationEnvelope[] | null;
type Work = () => LocalMutationResult | Promise<LocalMutationResult>;
type Job = { bytes: number; rows: number; run: Work; resolve: (rows: LocalMutationResult) => void; reject: (failure: unknown) => void };
type Lane = { jobs: Set<Job>; bytes: number; messages: number; rows: number };
const lanes = new WeakMap<ArtifactState, Lane>();

export class LocalMutationIngressCapacityV1 extends Error {
  constructor() {
    super("document mutation ingress: outbox capacity");
  }
}

async function drain(state: ArtifactState, lane: Lane): Promise<void> {
  for (const job of lane.jobs) {
    lane.jobs.delete(job);
    lane.bytes -= job.bytes;
    lane.messages -= Number(job.bytes > 0);
    lane.rows -= job.rows;
    try {
      job.resolve(await job.run());
    } catch (error) {
      job.reject(error);
    }
  }
  lanes.delete(state);
}

/** 🪪️ Retains work until it can run under the exact document and write owner observed at intake. */
export function enqueueLocalMutation(state: ArtifactState, bytes: number, rows: number, work: Work, refuse?: (error: unknown) => void): Promise<LocalMutationResult> {
  const prior = lanes.get(state);
  const lane = prior ?? { jobs: new Set<Job>(), bytes: 0, messages: 0, rows: 0 };
  const result = Promise.withResolvers<LocalMutationResult>();
  const reject = (error: unknown) => {
    refuse?.(error);
    result.reject(error);
  };
  const limits = DOCUMENT_BACKBONE_RETENTION_LIMITS;
  if (prior && (lane.jobs.size >= limits.maximumMessages ||
      (bytes > 0 && (state.pendingDocumentBackboneBytes + lane.bytes + bytes > limits.maximumBytes ||
        state.pendingDocumentBackboneMessages + lane.messages + 1 > limits.maximumMessages)) ||
      (rows > 0 && state.pendingMutations.length + lane.rows + rows > PENDING_MUTATIONS_QUEUE_LIMIT))) {
    reject(new LocalMutationIngressCapacityV1());
    return result.promise;
  }
  const { openClientInstanceId, actor, executionTargetLease } = state;
  const run = () => {
    if (state.closed || state.docAbort.signal.aborted || artifacts.get(state.runtimeKey) !== state ||
        state.openClientInstanceId !== openClientInstanceId || state.actor !== actor ||
        state.executionTargetLease !== executionTargetLease) throw new Error("document mutation ingress: retired owner");
    return work();
  };
  lane.jobs.add({ bytes, rows, run, resolve: result.resolve, reject });
  lane.bytes += bytes;
  lane.messages += Number(bytes > 0);
  lane.rows += rows;
  if (!prior) {
    lanes.set(state, lane);
    void drain(state, lane);
  }
  return result.promise;
}

/** 🧹️ Retires queued work; the running receiver drains after the caller retires its source. */
export function cancelLocalMutationIngress(state: ArtifactState): void {
  const lane = lanes.get(state);
  if (!lane) return;
  for (const job of lane.jobs) job.reject(new Error("document mutation ingress: cancelled"));
  lane.jobs.clear();
  lane.bytes = 0;
  lane.messages = 0;
  lane.rows = 0;
}
