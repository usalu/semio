import { driveInboundRequest, wireRespondAnswer, type WireVariant } from "@semio-tech/framework/actor/wire-turn";
import { CURRENT_BYTE_REFERENCE_CAPABILITY, type BrowserDocumentQueryOwner, type BrowserDocumentQueryRequest } from "@semio-tech/framework/browser-bundle/document-query";
import type { ReservationSession } from "../🗃️state/🟦️.ts";
import type { ReservationHub } from "../🧩️hub/🟦️.ts";
import { createShardCommandIngressPages } from "@semio-tech/framework-actor/shard-client";
import { browserActorActionOwnerMatchesV1, isReplayableOriginalMediaCompleteV1, createNaturalSourceReceiptsV1, parseBrowserActorHostEffectBytesV1, type BrowserActorMountedDownloadRequestV1, type BrowserActorActionRequestV1, type BrowserActorActionResultV1, parseBrowserActorActionRequestV1, BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION, parseBrowserActorHistoryPatchBytesV1, browserActorGuestRefusalReasonV1, browserActorAdmissionRefusalReasonV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import { documentActorRecoveryStepV1 } from "../../🚑️actor-recovery/🟦️.ts";
import type { ActorMutationHoldV1 } from "../🛑️mutation-barrier/🟦️.ts";
import { browserActorTurnResult, type BrowserActorActionPublication, BrowserActorGuestRefusalV1, browserActorActionDisposition, browserActorAppCommandV1, browserActorCommandIngressStatus, browserActorMountedDownloadAckV1, browserActorSettledRevisionRefusalV1, browserActorUiIntentV1 } from "../../🧩️actor-wire-helpers/🟦️.ts";
import { requestDocumentActorRecoveryV1 } from "../../📥️execution-target-read/🟦️.ts";
import { documentCatchingUpV1 } from "../../🛰️hub-relay/🟦️.ts";
import { decodeBrowserActorHostEffectsV1 } from "@semio-tech/framework/browser-bundle/action-handoff/publication";
import { confirmWindowSelectionAckV1 } from "../📥️window-selection/🟦️.ts";
import { parseSignedOriginalMediaLoan } from "@semio-tech/framework/browser-bundle/action-handoff";
import { registerPickerCustody } from "../📥️original-media/custody.ts";
import { admitNaturalSourceStepV1, crossActorNaturalSourceV1, naturalSourceReceiptV1, naturalSourceStepOpensV1 } from "../📥️natural-source/🟦️.ts";

import { observeMountedDocumentCheckpointV1 } from "../../🔍️checkpoint-observation/🟦️.ts";

const WINDOW_SELECTION_RECEIPT_TRANSPORT_READY = false;

type CommitWitnessCustody = { readonly receivers: ReturnType<ReservationSession["witnessReceivers"]>; readonly child: NonNullable<ReservationSession["child"]>; publication?: BrowserActorActionPublication };

type OriginalMediaCompleteReplay = {
  readonly request: BrowserActorActionRequestV1;
  readonly requestKey: string;
  readonly child: NonNullable<ReservationSession["child"]>;
  readonly bindingGeneration: ReservationSession["documentBindingGeneration"];
  readonly clientInstanceId: string;
  readonly result: Promise<BrowserActorActionResultV1>;
};

declare module "../🧩️hub/🟦️.ts" {
  interface ReservationCollaborators { actions: ReservationActionDispatch }
}

/** 🚫️ The refusal a subscriber reads when this guest or channel serves no commit witness. */
export const COMMIT_WITNESS_UNAVAILABLE = "action-witness-unavailable: the plugin does not support commit witnesses — das Plugin unterstützt keine Commit-Nachweise";

/** 🎯️ Applies one authenticated action in issue order on the turn lane. */
export class ReservationActionDispatch {
  private readonly session: ReservationSession;
  private readonly hub: ReservationHub;
  private originalMediaCompleteReplay: OriginalMediaCompleteReplay | undefined;
  private nextRangeQuery = (1n << 63n) | (1n << 62n);
  constructor(hub: ReservationHub) {this.hub=hub; this.session = hub.session; }

  /** ⏳️ Resolves once no patch offer awaits the main thread and no host view refresh is outstanding — poll-free, by
   * wrapping the promises those two already own. It MUST run outside the turn lane: `refreshHostView` settles by
   * running its own turn on that lane, so a turn that awaited `viewRefresh` from inside would wait on the turn
   * queued behind itself. A patch deadline rejects through here (the action falls to `action-refused: <why>`). */
  private async awaitUiQuiescence(signal?: AbortSignal): Promise<boolean> {
    while (!signal?.aborted) {
      const current = this.session.pendingUiPatch?.settled ?? this.session.viewRefresh;
      if (current === null) return true;
      if (!signal) { await current; continue; }
      const gate = Promise.withResolvers<void>();
      const abort = () => gate.resolve();
      signal.addEventListener("abort", abort, { once: true });
      try { await Promise.race([current, gate.promise]); }
      finally { signal.removeEventListener("abort", abort); }
    }
    return false;
  }

  /** 📦️ Drives one claimed source control, with the original child held until its exact receipt. */
  private async crossMountedDownload(request: BrowserActorActionRequestV1, input: BrowserActorMountedDownloadRequestV1, child: NonNullable<ReservationSession["child"]>, entered: () => void): Promise<BrowserActorActionResultV1> {
    this.session.claimedDownloads.require(child, input);
    const current = () => {
      this.hub.backbone.assertDocumentOwnerCurrent();
      if (this.session.child !== child || this.session.closed) throw new Error("claimed-download-owner-retired");
    };
    const { operationId, generation, offset, action, length } = input;
    const control = { operationId, generation, offset, action, length, instance: request.instanceId, activationGeneration: this.session.generation };
    let receipt: ReturnType<typeof browserActorMountedDownloadAckV1>;
    const observe = (value: unknown) => { receipt ??= browserActorMountedDownloadAckV1(value, control); };
    for (let turn = 0; turn < 1_024; turn++) {
      current();
      entered();
      const value = await this.hub.lanes.invokePoll(child, turn === 0 ? [{ tag: "mounted-download-control", val: control }] : [], null, current);
      await this.hub.patches.reconcileUiPatches(value, child, current, null, undefined, observe);
      current();
      if (receipt !== undefined) {
        if (receipt.sourceClosed) this.session.claimedDownloads.settle(child, input);
        return { ...browserActorActionDisposition(request, "guest-applied", 0, null), mountedDownloadReceipt: receipt };
      }
    }
    throw new Error("mounted-download-turn-stalled");
  }

  /** 🪪️ Whether the request names this activation's document, surface, channel and an unused place in issue order. */
  private addressesActivation(request: BrowserActorActionRequestV1, fields: ReturnType<ReservationSession["lease"]["fields"]>): boolean {
    return request.scope.spaceId === fields.scope.spaceId && request.scope.documentId === fields.scope.documentId && request.verifiedSurfaceId === fields.surface.surfaceId && request.appChannelVersion === BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION && request.activationGeneration === this.session.generation.toString() && request.instanceId === 0 && request.actionSequence > this.session.lastActionSequence;
  }

  /** 🎟️ Reserves witness custody in issue order, before the command queues, so its receiver can cancel it at any point. */
  private reserveCommitWitness(request: BrowserActorActionRequestV1): CommitWitnessCustody {
    this.hub.backbone.assertDocumentOwnerCurrent();
    if (!this.addressesActivation(request, this.session.lease.fields())) throw new Error("action-owner-mismatch");
    const child = this.session.child;
    if (child === null || !this.session.lease.browserActorCommitWitnessNegotiated(child)) throw new Error(COMMIT_WITNESS_UNAVAILABLE);
    const receivers = this.session.witnessReceivers();
    receivers.reserve(request, child);
    return { receivers, child };
  }

  /** 🔎️ Runs one read-only query on the exact painted document actor. */
  async queryDocument(request: BrowserDocumentQueryRequest, signal: AbortSignal): Promise<string | undefined> {
    if (!await this.awaitUiQuiescence(signal)) return undefined;
    const req = (1n << 63n) | BigInt(request.sequence);
    return this.hub.lanes.enqueueTurn(() => this.queryDocumentInTurn(request.owner, request.capability, request.payload, req, signal));
  }

  /** 📎 Reads the receipt on a turn already admitted by the bounded byte-range service. */
  queryRangeReceiptInTurn(owner: BrowserDocumentQueryOwner, payload: string, signal: AbortSignal): Promise<string | undefined> {
    if (this.nextRangeQuery > 0xffffffffffffffffn) return Promise.resolve(undefined);
    return this.queryDocumentInTurn(owner, CURRENT_BYTE_REFERENCE_CAPABILITY, payload, this.nextRangeQuery++, signal);
  }

  private captureDocumentQueryOwner(owner: BrowserDocumentQueryOwner) {
    const fields = this.session.lease.fields();
    const child = this.session.child;
    const binding = this.session.documentBinding;
    const bindingGeneration = this.session.documentBindingGeneration;
    const current = () => {
      this.hub.backbone.assertDocumentOwnerCurrent();
      if (this.session.closed || child === null || this.session.child !== child ||
          this.session.documentBinding !== binding || this.session.documentBindingGeneration !== bindingGeneration ||
          this.session.artifact.openClientInstanceId !== owner.clientInstanceId ||
          owner.spaceId !== fields.scope.spaceId || owner.documentId !== fields.scope.documentId ||
          owner.verifiedSurfaceId !== fields.surface.surfaceId ||
          owner.activationGeneration !== this.session.generation.toString() ||
          owner.surfaceRevision !== this.session.renderedSurfaceRevisions.get(owner.surfaceKey)) {
        throw new Error("document-query-owner-mismatch");
      }
    };
    current();
    return { child, current };
  }

  private documentQueryCatchingUp(): boolean {
    return documentCatchingUpV1({ bound: this.session.documentBinding !== null, backboneReady: this.session.documentBackboneReady, bootstrap: this.session.artifact.artifactBootstrap !== null, rebootstrap: this.session.artifact.artifactRebootstrapRequired, tail: this.session.artifact.requiredTailFrontier !== null, coldApplied: this.session.coldApplied !== null, coldTransfer: this.session.coldTransfer !== null });
  }

  /** 🪢️ Observes the mounted host checkpoint without handing route or session ownership to the guest. */
  async observeCheckpoint(request: BrowserDocumentQueryRequest, signal: AbortSignal) {
    if (request.payload !== "{}" || !await this.awaitUiQuiescence(signal)) return undefined;
    const { current } = this.captureDocumentQueryOwner(request.owner);
    if (this.documentQueryCatchingUp()) return undefined;
    return observeMountedDocumentCheckpointV1(this.session.artifact, request.owner, signal, () => {
      current();
      if (this.documentQueryCatchingUp() || this.session.pendingUiPatch !== null || this.session.viewRefresh !== null) throw new Error("checkpoint-observation.owner");
    });
  }

  private async queryDocumentInTurn(owner: BrowserDocumentQueryOwner, capability: string, payload: string, req: bigint, signal: AbortSignal): Promise<string | undefined> {
    if (signal.aborted) return undefined;
    const { child, current } = this.captureDocumentQueryOwner(owner);
    if (child === null || this.documentQueryCatchingUp()) return undefined;
    const answer = await driveInboundRequest({
      req, capability, payload: new TextEncoder().encode(payload), originInstanceId: 0, origin: { tag: "plugin-instance", val: 0 }, signal,
      submit: async events => {
        current();
        const captured: WireVariant[] = [];
        const raw = await this.hub.lanes.invokePoll(child, events.map(event => ({ tag: event.kind, val: event.payload })) as never, null, current);
        const settled = await this.hub.patches.reconcileUiPatches(raw, child, current, null, undefined, undefined, effect => {
          const wire = effect as unknown as WireVariant;
          if (wireRespondAnswer(wire).respond.req !== req) return false;
          captured.push(structuredClone(wire)); return true;
        });
        current();
        return { effects: captured, status: { tag: settled.moreWork ? "more-work" : "idle" } };
      },
    });
    current();
    if (signal.aborted || answer.status !== "answered" || !("ok" in answer.result) || answer.result.ok.byteLength > 2048) return undefined;
    return new TextDecoder("utf-8", { fatal: true }).decode(answer.result.ok);
  }

  /** 🧾️ Admit the action once and retain each dependent publication before releasing the turn. */
  async dispatchAction(raw: BrowserActorActionRequestV1, clientInstanceId?: string): Promise<BrowserActorActionResultV1> {
    const session = this.session;
    if (!isReplayableOriginalMediaCompleteV1(raw) || clientInstanceId === undefined) {
      return this.dispatchOnce(raw, clientInstanceId);
    }
    const request = parseBrowserActorActionRequestV1(raw);
    const child = session.child;
    if (session.closed || session.abort.signal.aborted || child === null || session.artifact.openClientInstanceId !== clientInstanceId) {
      return browserActorActionDisposition(request, "rejected", 0, null, [], "action-owner-mismatch");
    }
    const bindingGeneration = session.documentBindingGeneration;
    const requestKey = JSON.stringify(request.payload);
    const replay = this.originalMediaCompleteReplay;
    if (replay !== undefined && replay.child === child && replay.bindingGeneration === bindingGeneration &&
        replay.clientInstanceId === clientInstanceId && replay.request.actionSequence === request.actionSequence) {
      const refused = () => browserActorActionDisposition(request, "rejected", 0, null, [], "action-owner-mismatch");
      if (session.lastActionSequence > request.actionSequence || replay.requestKey !== requestKey ||
          !browserActorActionOwnerMatchesV1(replay.request, request)) return refused();
      const result = await replay.result;
      if (session.closed || session.abort.signal.aborted || session.child !== child ||
          session.documentBindingGeneration !== bindingGeneration || session.artifact.openClientInstanceId !== clientInstanceId ||
          session.lastActionSequence > request.actionSequence) return refused();
      try { this.hub.backbone.assertDocumentOwnerCurrent(); } catch { return refused(); }
      return result;
    }
    if (!this.addressesActivation(request, session.lease.fields())) {
      return browserActorActionDisposition(request, "rejected", 0, null, [], "action-owner-mismatch");
    }
    const hold = session.mutationBarrier.admit();
    if (hold === null) return browserActorActionDisposition(request, "rejected", 0, null, [], "action-busy");
    const result = this.dispatchHeld(request, clientInstanceId, hold);
    this.originalMediaCompleteReplay = { request, requestKey, child, bindingGeneration, clientInstanceId, result };
    return result;
  }

  private async dispatchOnce(raw: BrowserActorActionRequestV1, clientInstanceId: string | undefined): Promise<BrowserActorActionResultV1> {
    const hold = this.session.mutationBarrier.admit();
    if (hold === null) return browserActorActionDisposition(raw, "rejected", 0, null, [], "action-busy");
    return this.dispatchHeld(raw, clientInstanceId, hold);
  }

  private async dispatchHeld(raw: BrowserActorActionRequestV1, clientInstanceId: string | undefined, hold: ActorMutationHoldV1): Promise<BrowserActorActionResultV1> {
    let confirmed = false;
    const session = this.session;
    const child = raw.publicationReceipt ? session.child : null;
    try {
      const result = await this.dispatchAdmitted(raw, hold);
      if (result.outcome === "rejected" || result.reason !== undefined) {
        if (result.outcome !== "rejected" || result.reason === undefined || result.mutationCount !== 0 || result.commit !== null || result.started !== undefined || result.hostEffects.length !== 0 || result.historyPatches.length !== 0) session.mutationBarrier.invalidate();
      } else if (raw.publicationReceipt && !session.closed && !session.abort.signal.aborted) {
        try {
          const publication = hold.hold();
          if (child === null || session.child !== child || clientInstanceId === undefined || session.artifact.openClientInstanceId !== clientInstanceId) publication.finish(false);
          else session.publicationReceipts.begin(child, raw, clientInstanceId, publication);
        } catch { session.mutationBarrier.invalidate(); }
      }
      confirmed = true;
      return result;
    } finally { hold.finish(confirmed); }
  }

  /** 🎯️ Applies one authenticated action in issue order: the turn lane is the FIFO (L5 — an early input queues, it is
   * never refused as `action-busy`), a patch still being acknowledged is awaited rather than refused, and the
   * action is accepted against any revision this lifetime painted. */
  private async dispatchAdmitted(raw: BrowserActorActionRequestV1, hold: ActorMutationHoldV1): Promise<BrowserActorActionResultV1> {
    const request = parseBrowserActorActionRequestV1(raw);
    let invoked = false;
    const issuedPicker: {current:{child:object; sequence:number} | null} = {current:null};
    const registeredPicker={current:false};
    let witness: CommitWitnessCustody | null = null;
    const bindWitnessStart = () => { if (witness?.publication?.started !== undefined) witness.receivers.bindStarted(request, witness.child, witness.publication.started); };
    try {
      if (request.commitWitness) witness = this.reserveCommitWitness(request);
      await this.awaitUiQuiescence();
      const result = await this.hub.lanes.enqueueTurn(async () => {
        if (this.session.pendingUiPatch !== null) await this.session.pendingUiPatch.settled;
        if (!hold.current()) throw new Error("action-owner-mismatch");
        const fields = this.session.lease.fields();
        this.hub.backbone.assertDocumentOwnerCurrent();
        const payload = request.payload;
        const intent = payload.kind === "ui-intent" ? browserActorUiIntentV1(request) : null;
        const command = payload.kind === "app-command" ? browserActorAppCommandV1(request, fields, this.session.windowKeys) : null;
        const surfaceKey = intent?.surfaceKey ?? command?.surfaceKey ?? fields.surface.windowKindId;
        const painted = command?.secondaryKind !== undefined
          ? this.session.admitsPaintedSecondaryWindow(surfaceKey, command.secondaryKind, request.surfaceRevision)
          : request.surfaceRevision >= 1 && request.surfaceRevision <= (this.session.renderedSurfaceRevisions.get(surfaceKey) ?? 0);
        if (!this.addressesActivation(request, fields) || !painted) throw new Error("action-owner-mismatch");
        if (
          payload.kind !== "segmented-download" && payload.kind !== "mounted-download" && !(payload.kind === "original-media" && payload.frame.phase === "cancel") && !(payload.kind === "natural-source" && !naturalSourceStepOpensV1(payload)) && documentCatchingUpV1({
            bound: this.session.documentBinding !== null,
            backboneReady: this.session.documentBackboneReady,
            bootstrap: this.session.artifact.artifactBootstrap !== null,
            rebootstrap: this.session.artifact.artifactRebootstrapRequired,
            tail: this.session.artifact.requiredTailFrontier !== null,
            coldApplied: this.session.coldApplied !== null,
            coldTransfer: this.session.coldTransfer !== null,
          })
        ) throw new Error("action-catching-up");
        const child = this.session.child;
        if (child === null) throw new Error("action-child-unavailable");
        if (witness !== null && (witness.child !== child || !this.session.lease.browserActorCommitWitnessNegotiated(child))) throw new Error(COMMIT_WITNESS_UNAVAILABLE);
        if (request.windowSelectionReceipt) {
          if (!WINDOW_SELECTION_RECEIPT_TRANSPORT_READY || !command?.actionId || !this.session.windowSelectionReceiver().issue(child,request,{appId:fields.surface.appId,windowKindId:command.secondaryKind ?? command.surfaceKey,windowId:command.surfaceKey,actionId:command.actionId})) throw new Error("action-selection-receipt-unavailable");
        }
        if (command?.actionId) {
          const windowKindId=command.secondaryKind ?? command.surfaceKey;
          if (this.session.lease.browserActorPickerCustodyNegotiated(child,fields.surface.appId,windowKindId,command.actionId)) {
            this.session.pickerActions.issue(child,{activationGeneration:this.session.generation,sequence:request.actionSequence,instanceId:request.instanceId,documentId:fields.scope.documentId,surfaceId:fields.surface.surfaceId,appId:fields.surface.appId,windowKindId,windowId:command.surfaceKey,actionId:command.actionId});
            issuedPicker.current={child,sequence:request.actionSequence};
          }
        }
        this.session.lastActionSequence = request.actionSequence;
        if (this.originalMediaCompleteReplay !== undefined &&
            this.originalMediaCompleteReplay.request.actionSequence < request.actionSequence) this.originalMediaCompleteReplay = undefined;
        if (payload.kind === "natural-source") {
          const publication:BrowserActorActionPublication={kind:"ui-intent",sequence:request.actionSequence,frames:0,commit:null,refusals:[],hostEffects:[],historyPatches:[]};
          const current=()=>{this.hub.backbone.assertDocumentOwnerCurrent();if(this.session.child!==child||this.session.closed)throw new Error("natural-source.owner-retired")};
          const writable=()=>this.session.lease.fields().grant.write;
          admitNaturalSourceStepV1(payload,writable());
          invoked=true;
          if(naturalSourceStepOpensV1(payload))this.session.naturalSourceReceipts=createNaturalSourceReceiptsV1(BigInt(payload.seq));
          const value=await crossActorNaturalSourceV1(payload,{writable,invokeEvents:events=>this.hub.lanes.invokePoll(child,events,null,current),invokePages:page=>this.hub.lanes.invokeCommandPage(child,page,current)});
          const own=naturalSourceReceiptV1(browserActorTurnResult(value).commandIngress,browserActorCommandIngressStatus(value)==="backpressure");
          const mutations=await this.hub.patches.driveTurnResult(value,child,current,publication);
          if(publication.refusals.length)throw new BrowserActorGuestRefusalV1(publication.refusals[0]??null);
          if(mutations>0)await this.hub.surfaces.refreshDocumentSurfaces(child,current,true);
          const kept=this.session.naturalSourceReceipts?.take();
          const naturalSourceReceipt=kept?{ingress:kept}:own;
          return {...browserActorActionDisposition(request,"guest-applied",mutations,publication.commit,parseBrowserActorHostEffectBytesV1(publication.hostEffects),undefined,parseBrowserActorHistoryPatchBytesV1(publication.historyPatches)),naturalSourceReceipt};
        }
        if (payload.kind === "original-media") {
          const publication:BrowserActorActionPublication={kind:"ui-intent",sequence:request.actionSequence,frames:0,commit:null,refusals:[],hostEffects:[],historyPatches:[]};let mutations=0;
          const current=()=>{this.hub.backbone.assertDocumentOwnerCurrent();if(this.session.child!==child||this.session.closed)throw new Error("picker-custody.owner-retired")};
          const transferred=await this.session.originalMediaTransfer.advance(payload,async(crossing,observe)=>{current();invoked=true;const value=crossing?.page?await this.hub.lanes.invokeCommandPage(child,crossing.page,current):await this.hub.lanes.invokePoll(child,crossing?.events??[],null,current);mutations+=await this.hub.patches.driveTurnResult(value,child,current,publication,undefined,observe);current()});
          if(publication.refusals.length)throw new BrowserActorGuestRefusalV1(publication.refusals[0]??null);
          if(transferred.receipt.preview !== undefined && (mutations !== 0 || transferred.commit !== null || publication.commit !== null)) throw new Error("signed-original-media.preview-with-mutation");
          return {...browserActorActionDisposition(request,"guest-applied",mutations,transferred.commit,parseBrowserActorHostEffectBytesV1(publication.hostEffects),undefined,parseBrowserActorHistoryPatchBytesV1(publication.historyPatches)),originalMediaReceipt:transferred.receipt};
        }
        if (payload.kind === "mounted-download") {
          return await this.crossMountedDownload(request, payload, child, () => { invoked = true; });
        }
        if (payload.kind === "segmented-download") {
          const bytes = await this.hub.lanes.invokeSegmentedDownloadChunk(child, request.instanceId, BigInt(payload.operationId), () => this.hub.backbone.assertDocumentOwnerCurrent());
          return {
            ...browserActorActionDisposition(request, "guest-applied", 0, null),
            downloadChunk: { operationId: payload.operationId, bytes: bytes === undefined ? null : Array.from(bytes) },
          };
        }
        const publication: BrowserActorActionPublication = { accounting: hold, ...(request.operationCompletion === true ? { owner: request } : {}), selectionRequested: !!request.windowSelectionReceipt, kind: payload.kind, sequence: request.actionSequence, frames: 0, commit: null, refusals: [], hostEffects: [], historyPatches: [] };
        if (witness !== null) witness.publication = publication;
        let mutationCount = 0;
        if (intent !== null) {
          invoked = true;
          const result = await this.hub.lanes.invokePoll(child, [{ tag: "ui-intent", val: { instance: 0, intent: intent.bytes, origin: { activationGeneration: this.session.generation, actionSequence: BigInt(request.actionSequence) } } }], null, () => this.hub.backbone.assertDocumentOwnerCurrent());
          mutationCount = await this.hub.patches.driveTurnResult(result, child, () => this.hub.backbone.assertDocumentOwnerCurrent(), publication);
        } else {
          const pages = createShardCommandIngressPages({ owner: 0n, generation: this.session.generation, commandIndex: 0, commandCount: 1, instance: 0, seq: BigInt(request.actionSequence), command: command!.bytes, ...(witness?.receivers.has(request, child) && witness.receivers.markDispatched(request, child) ? {commitWitness:true as const} : {}), ...(request.windowSelectionReceipt ? {windowSelectionReceipt:true as const} : {}) });
          const lastPage = pages.at(-1)!.cursor;
          const requireCommandIngress = (terminal: string, result: Parameters<typeof browserActorSettledRevisionRefusalV1>[0]) => {
            if (terminal === "fault" && browserActorSettledRevisionRefusalV1(result, lastPage)) throw new BrowserActorGuestRefusalV1("staging.document-revision");
            if (terminal === "backpressure" || terminal === "fault") throw new Error("action-command-ingress-refused");
          };
          let terminal = "idle";
          for (const page of pages) {
            invoked = true;
            const result = await this.hub.lanes.invokeCommandPage(child, page, () => this.hub.backbone.assertDocumentOwnerCurrent());
            terminal = browserActorCommandIngressStatus(result);
            mutationCount += await this.hub.patches.driveTurnResult(result, child, () => this.hub.backbone.assertDocumentOwnerCurrent(), publication);
            requireCommandIngress(terminal, result);
          }
          for (let turn = 0; terminal !== "command-complete" && turn < 1_024; turn += 1) {
            const result = await this.hub.lanes.invokeCommandPage(child, null, () => this.hub.backbone.assertDocumentOwnerCurrent());
            terminal = browserActorCommandIngressStatus(result);
            mutationCount += await this.hub.patches.driveTurnResult(result, child, () => this.hub.backbone.assertDocumentOwnerCurrent(), publication);
            requireCommandIngress(terminal, result);
          }
          if (terminal !== "command-complete") throw new Error("action-command-ingress-unconfirmed");
        }
        if (publication.refusals.length !== 0) throw new BrowserActorGuestRefusalV1(publication.refusals[0] ?? null);
        if (publication.frames !== 1) throw new Error("action-publication-mismatch");
        const pickerCustody: NonNullable<BrowserActorActionResultV1["pickerCustody"]>[number][] = [];
        if (this.session.pickerActions.hasPending(child)) {
          const current=()=>{this.hub.backbone.assertDocumentOwnerCurrent();if(this.session.child!==child||this.session.closed)throw new Error("picker-custody.owner-retired")};
          for(const [effectIndex,effect] of decodeBrowserActorHostEffectsV1(publication.hostEffects).entries()){
            if(!("requestFileOpen" in effect))continue;
            const args=effect.requestFileOpen.args;if(!args||typeof args!=="object"||Array.isArray(args)||!("originalMedia" in args))continue;
            const action = await registerPickerCustody(args.originalMedia,fields.scope.documentId,child,BigInt(request.actionSequence),this.session.pickerActions,this.session.originalMedia,async(event,observe)=>{current();const value=await this.hub.lanes.invokePoll(child,event?[event]:[],null,current);mutationCount+=await this.hub.patches.driveTurnResult(value,child,current,publication,undefined,observe);current()});
            registeredPicker.current=true;
            const {sequence, activationGeneration, ...rest} = action;
            pickerCustody.push({effectIndex, issued:parseSignedOriginalMediaLoan(args.originalMedia,fields.scope.documentId), origin:{...rest,activationGeneration:String(activationGeneration),actionSequence:sequence}});
          }
        }
        if (publication.frames !== 1) throw new Error("action-publication-mismatch");
        let windowSelectionReceipt: readonly number[] | undefined;
        if(request.windowSelectionReceipt){
          const owner=this.session.windowSelectionReceiver();const current=()=>{try{this.hub.backbone.assertDocumentOwnerCurrent();return !this.session.closed&&!this.session.abort.signal.aborted&&this.session.child===child}catch{return false}};
          if(publication.started===undefined||!owner.bindStarted(child,publication.started))throw new Error("selection: operation start unavailable");
          for(let turn=0;owner.pending(child)===null&&turn<1024;turn++){if(!current())throw new Error("selection: owner retired");const value=await this.hub.lanes.invokePoll(child,[{tag:"wake"}],null,()=>this.hub.backbone.assertDocumentOwnerCurrent());mutationCount+=await this.hub.patches.driveTurnResult(value,child,()=>this.hub.backbone.assertDocumentOwnerCurrent(),publication)}
          const pending=owner.pending(child);if(!pending)throw new Error("selection: page unavailable");
          const receipt=await owner.settle(child,pending.page,async page=>confirmWindowSelectionAckV1(page,pending.receipt,current,async event=>{const value=await this.hub.lanes.invokePoll(child,[event as never],null,()=>this.hub.backbone.assertDocumentOwnerCurrent());const result=structuredClone(browserActorTurnResult(value).commandIngress);mutationCount+=await this.hub.patches.driveTurnResult(value,child,()=>this.hub.backbone.assertDocumentOwnerCurrent(),publication);return {commandIngress:result}}));
          if(receipt===null)throw new Error("selection: acknowledgement unconfirmed");windowSelectionReceipt=Array.from(pending.page.payload);owner.close();
        }
        if (publication.started !== undefined) this.session.claimedDownloads.started(child, request, publication.started);
        await this.hub.surfaces.refreshDocumentSurfaces(child, () => this.hub.backbone.assertDocumentOwnerCurrent(), command !== null || mutationCount > 0);
        this.session.artifact.actorRecovery = documentActorRecoveryStepV1(this.session.artifact.actorRecovery, { kind: "applied", atMs: Date.now() }).memory;
        return {...browserActorActionDisposition(request, "guest-applied", mutationCount, publication.commit, parseBrowserActorHostEffectBytesV1(publication.hostEffects), undefined, parseBrowserActorHistoryPatchBytesV1(publication.historyPatches), publication.started), ...(windowSelectionReceipt===undefined?{}:{windowSelectionReceipt}), ...(pickerCustody.length===0?{}:{pickerCustody})};
      });
      bindWitnessStart();
      witness?.receivers.start(result, witness.child);
      return result;
    } catch (error) {
      bindWitnessStart();
      if (error instanceof BrowserActorGuestRefusalV1) witness?.receivers.discard(request, witness.child);
      witness?.receivers.cancel(request);
      if (request.windowSelectionReceipt) this.session.closeWindowSelection();
      if (registeredPicker.current) this.session.originalMedia.retire();
      if (issuedPicker.current) this.session.pickerActions.revoke(issuedPicker.current.child,issuedPicker.current.sequence);
      const explicitRefusal = error instanceof BrowserActorGuestRefusalV1;
      if (invoked && !explicitRefusal) {
        this.hub.retirement.close();
        requestDocumentActorRecoveryV1(this.session.artifact, "action-unconfirmed");
      }
      const reason = explicitRefusal ? browserActorGuestRefusalReasonV1(error.detail) : invoked ? "action-state-unconfirmed" : error instanceof Error && /^(action-owner-mismatch|action-catching-up|action-child-unavailable|action-read-only)$/u.test(error.message) ? error.message : browserActorAdmissionRefusalReasonV1(error instanceof Error ? error.message : String(error));
      return browserActorActionDisposition(request, "rejected", 0, null, [], reason);
    }
  }
}
