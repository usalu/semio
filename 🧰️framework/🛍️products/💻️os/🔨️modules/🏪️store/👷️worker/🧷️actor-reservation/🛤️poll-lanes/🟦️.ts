import { FRAMEWORK_RESERVED_JOB_KIND } from "@semio-tech/framework-kernel";
import type { ReservationSession } from "../🗃️state/🟦️.ts";
import type { ReservationHub } from "../🧩️hub/🟦️.ts";
import type { BrowserActorChildValue } from "@semio-tech/framework-plugin/browser-bundle/child";
import { admitSegmentedDownloadChunk, admitSegmentedDownloadOperationId, type ShardCommandIngressPage } from "@semio-tech/framework-actor/shard-client";
import { childRecord } from "@semio-tech/framework/browser-bundle/child/schema";
import { driveSpawnedJob, spawnedJobCompletedEvent } from "@semio-tech/framework-actor/wire-turn";
import { naturalSourceReceiptV1 } from "../📥️natural-source/🟦️.ts";
import { browserActorTurnResult } from "../../🧩️actor-wire-helpers/🟦️.ts";
import { type BrowserActorSpawnedJob, type DocumentBrowserActorChild, browserActorTurnShape } from "../../🧩️actor-wire-helpers/🟦️.ts";

declare module "../🧩️hub/🟦️.ts" {
  interface ReservationCollaborators { lanes: ReservationPollLanes }
}

/** 🛤️ Serializes every guest `poll` and job crossing on the poll lane and every turn on the turn lane, so a closed or replaced child never receives late work. */
export class ReservationPollLanes {
  private readonly session: ReservationSession;
  constructor(hub: ReservationHub) { this.session = hub.session; }

  private invokeWithPages(child: DocumentBrowserActorChild, events: BrowserActorChildValue[], commandPage: ShardCommandIngressPage | null, coldPairPage: BrowserActorChildValue | null, assertCurrent: () => void, allowClosing = false): Promise<BrowserActorChildValue> {
    const work = this.session.pollTail.then(async () => {
      if ((!allowClosing && this.session.closed) || this.session.child !== child) throw new Error("document browser actor: closed poll lane");
      if (events.length > 1) throw new Error("document browser actor: a reactor turn admits at most one event");
      assertCurrent();
      if (commandPage) for (const staged of [commandPage, ...(commandPage.following ?? [])]) await child.invoke(["reactor", "stageCommandPage"], [staged.cursor as unknown as BrowserActorChildValue, staged.bytes as unknown as BrowserActorChildValue]);
      if (coldPairPage) await child.invoke(["reactor", "stageColdPairPage"], [coldPairPage]);
      const value = await child.invoke(["reactor", "poll"], [events, browserActorTurnShape()]);
      this.session.naturalSourceReceipts?.keep(naturalSourceReceiptV1(browserActorTurnResult(value).commandIngress, false).ingress);
      assertCurrent();
      return value;
    });
    this.session.pollTail = work.then(() => {}, () => {});
    return work;
  }

  private invokeJobs(child: DocumentBrowserActorChild, name: "startJob" | "stepJob" | "cancelJob" | "takeSegmentedDownloadChunk", args: BrowserActorChildValue[], assertCurrent: () => void): Promise<BrowserActorChildValue> {
    const work = this.session.pollTail.then(async () => {
      if ((this.session.closed && name !== "cancelJob") || this.session.child !== child) throw new Error("document browser actor: closed poll lane");
      assertCurrent();
      const value = await child.invoke(["jobs", name], args);
      assertCurrent();
      return value;
    });
    this.session.pollTail = work.then(() => {}, () => {});
    return work;
  }

  /** 📥️ Reads one bounded output page on this child's serialized jobs lane. */
  async invokeSegmentedDownloadChunk(child: DocumentBrowserActorChild, instanceId: number, operationId: bigint, assertCurrent: () => void): Promise<Uint8Array | undefined> {
    const operation = admitSegmentedDownloadOperationId(operationId, instanceId);
    const value: unknown = await this.invokeJobs(child, "takeSegmentedDownloadChunk", [instanceId, operation], () => {
      if (this.session.closed || this.session.child !== child) throw new Error("segmented-download-owner-retired");
      assertCurrent();
    });
    if (childRecord(value, ["tag"]) && value.tag === "none") return undefined;
    return admitSegmentedDownloadChunk(childRecord(value, ["tag", "val"]) && value.tag === "some" ? value.val : value);
  }

  /** 🧵️ Drives every spawned job to a terminal step through the shared {@link driveSpawnedJob} pump and returns the
   * `job-completed` events the guest is owed, in spawn order. Jobs run concurrently, each crossing queued on the poll lane (the child is single-threaded), so a slow job never holds up its siblings; the session abort or a sibling's failure stops every drive and cancels the guest jobs it leaves running (native: `cancel_job_funded`, `🧵️shard/🎬️shard-loop-frame-turns-and-job-control`). `onStep` reports each observed job step as progress. */
  async driveSpawnedJobs(child: DocumentBrowserActorChild, jobs: readonly BrowserActorSpawnedJob[], assertCurrent: () => void, onStep?: (step: { readonly job: bigint; readonly index: number; readonly status: string }) => void): Promise<BrowserActorChildValue[]> {
    const stop = new AbortController();
    const signal = AbortSignal.any([this.session.abort.signal, stop.signal]);
    let first: { readonly reason: unknown } | undefined;
    const settled = await Promise.allSettled(
      jobs.map(async (spawned) => {
        try {
          const completion = await driveSpawnedJob({
            ...spawned,
            signal,
            onStep,
            continueAfterAdmission: spawned.kind === FRAMEWORK_RESERVED_JOB_KIND ? async () => {
              await new Promise<void>((resume) => globalThis.setTimeout(resume, 0));
              assertCurrent();
            } : undefined,
            port: {
              startJob: async (job, kind, input) => void (await this.invokeJobs(child, "startJob", [job, kind, input], assertCurrent)),
              stepJob: (job, budget) => this.invokeJobs(child, "stepJob", [job, { deadlineMs: budget.deadlineMs }], assertCurrent),
              cancelJob: async (job) => void (await this.invokeJobs(child, "cancelJob", [job], assertCurrent)),
            },
          });
          const event = spawnedJobCompletedEvent(spawned.job, completion);
          return { tag: event.kind, val: event.payload } as unknown as BrowserActorChildValue;
        } catch (failure) {
          first ??= { reason: failure };
          stop.abort(failure);
          throw failure;
        }
      }),
    );
    if (first !== undefined) throw first.reason;
    return settled.map((outcome) => (outcome as PromiseFulfilledResult<BrowserActorChildValue>).value);
  }

  /** 🎟️ One guest turn serves at most one event (`reactor.wit` `poll`), so a batch is a host defect refused before it crosses the child boundary; callers queue and deliver one event per poll. */
  invokePoll(child: DocumentBrowserActorChild, events: BrowserActorChildValue[], coldPairPage: BrowserActorChildValue | null, assertCurrent: () => void, allowClosing = false): Promise<BrowserActorChildValue> {
    return this.invokeWithPages(child, events, null, coldPairPage, assertCurrent, allowClosing);
  }

  invokeCommandPage(child: DocumentBrowserActorChild, page: ShardCommandIngressPage | null, assertCurrent: () => void): Promise<BrowserActorChildValue> {
    return this.invokeWithPages(child, [], page, null, assertCurrent);
  }

  enqueueTurn<T>(work: () => Promise<T>, allowClosing = false): Promise<T> {
    const operation = this.session.turnTail.then(async () => {
      if (this.session.closed && !allowClosing) throw new Error("document browser actor: closed turn lane");
      return work();
    });
    this.session.turnTail = operation.then(() => {}, () => {});
    return operation;
  }
}
