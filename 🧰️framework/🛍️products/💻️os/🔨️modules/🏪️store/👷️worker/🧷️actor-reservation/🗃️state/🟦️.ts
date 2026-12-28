import type { ActorInstanceLifetime } from "../../../../../../../🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🟦️.ts";
import type { NaturalSourceReceiptsV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import type { BrowserActorUiPatchOfferV1, BrowserActorUiPatchResultV1 } from "@semio-tech/framework/browser-bundle/patch-handoff";
import type { ResolvedPluginViewState } from "@semio-tech/framework-manifest";
import type { ActorDocumentBindingV1 } from "@semio-tech/framework/backbone/binding";
import type { BrowserActorEphemeralSnapshotV1 } from "@semio-tech/framework/browser-bundle/action-handoff/publication";
import type { BrowserActorActionResultV1, BrowserActorClaimedDownloadOfferV1, BrowserActorOperationCompletionV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import { BROWSER_ACTOR_VISIBLE_SURFACES_V1 } from "../../🪟️visible-surfaces/🟦️.ts";
import type {BrowserActorWindowRosterV1} from "../../🪟️visible-surfaces/🪪️roster/🟦️.ts";
import type { DocumentBrowserActorChild, DocumentBrowserActorGrant } from "../../🧩️actor-wire-helpers/🟦️.ts";
import type { VerifiedColdDocumentPair } from "../../🧊️cold-pair/🟦️.ts";
import type { ArtifactState } from "../../🧾️document-state/🟦️.ts";
import type { DocumentExecutionTargetLease } from "../../🪪️execution-lease/🟦️.ts";
import { WorkerWitnessReceiversV1, WorkerWitnessEscrowV1 } from "../📥️commit-witness/🟦️.ts";
import { WorkerWitnessControlV1 } from "../📥️commit-witness/🛑️control/🟦️.ts";
import { WorkerWitnessExchangeV1 } from "../📥️commit-witness/🔀️exchange/🟦️.ts";
import { WorkerWindowSelectionReceiverV1 } from "../📥️window-selection/🟦️.ts";
import { SignedOriginalMediaOwner } from "../📥️original-media/🟦️.ts";
import { PickerActionRegistry } from "../📥️original-media/action-owner.ts";
import { SignedOriginalMediaTransfer } from "../📥️original-media/crossing.ts";
import { ClaimedDownloadRegistry } from "../📤️turn-effects/download-claims.ts";
import { OperationCompletionRegistry } from "../📤️turn-effects/operation-completions.ts";
import { ActorMutationBarrierV1 } from "../🛑️mutation-barrier/🟦️.ts";
import { ActorPublicationReceiptsV1 } from "../📤️turn-effects/publication-receipts.ts";
import { post } from "../../🧾️document-state/🟦️.ts";

/** 🗃️ The single private session object of one {@link DocumentBrowserActorReservation}: the artifact state, the lease and grant it answers to and every mutable lane, ledger and flag of the child; the facade and its collaborators share it instead of holding many private fields. */
export class ReservationSession {
  readonly generation: bigint;
  readonly scope: Readonly<{ spaceId: string; documentId: string }>;
  readonly windowKindId: string;
  /** 🪟️ Every window kind of the verified app; an app command is admitted in any of them. */
  readonly windowKeys: ReadonlySet<string>;
  /** 🪟️ The window and panel bodies this child renders, by the key the shell's stores and the guest's surface refs share. */
  readonly surfaceKeys: ReadonlySet<string>;
  readonly abort = new AbortController();
  readonly claimedDownloads = new ClaimedDownloadRegistry();
  readonly operationCompletions = new OperationCompletionRegistry();
  readonly mutationBarrier = new ActorMutationBarrierV1(65_536);
  readonly publicationReceipts = new ActorPublicationReceiptsV1(4_096);
  readonly pickerActions: PickerActionRegistry;
  readonly originalMedia: SignedOriginalMediaOwner;
  readonly originalMediaTransfer: SignedOriginalMediaTransfer;
  child: DocumentBrowserActorChild | null = null;
  activation: Promise<void> | null = null;
  lifetime: ActorInstanceLifetime | null = null;
  coldOwner: VerifiedColdDocumentPair | null = null;
  coldApplied: VerifiedColdDocumentPair | null = null;
  coldTransfer: Promise<void> | null = null;
  socket: WebSocket | null = null;
  linkSuspended = false;
  /** 🎟️ The receipts of the running natural source transfer, kept from every guest turn until its driver takes them. */
  naturalSourceReceipts: NaturalSourceReceiptsV1 | null = null;
  /** 🩹️ The one patch offer awaiting the main thread; `settled` mirrors its outcome so a queued action can wait on it without owning it. */
  pendingUiPatch: { readonly offer: BrowserActorUiPatchOfferV1; readonly resolve: (result: BrowserActorUiPatchResultV1) => void; readonly reject: (error: Error) => void; readonly timer: ReturnType<typeof setTimeout>; readonly settled: Promise<void> } | null = null;
  renderedUiPatch = false;
  /** 🩹️ The last revision the shell acknowledged per rendered surface; an intent is admitted against its own surface's. */
  readonly renderedSurfaceRevisions = new Map<string, number>();
  acknowledgedUiRevision = 0;
  mountedUiRevision = 0;
  renderedViewState: ResolvedPluginViewState | null = null;
  renderedWindowRoster: BrowserActorWindowRosterV1 | null = null;
  announcedWindowRoster: BrowserActorWindowRosterV1 | null = null;
  paintingWindowRoster: BrowserActorWindowRosterV1 | null = null;
  readonly paintingWindowRevisions = new Map<string, number>();
  readonly paintedWindowRevisions = new Map<string, number>();
  private readonly retiredWindowIds = new Set<string>();
  private observedWindows = new Map<string, string>();
  private windowHistoryExhausted = false;
  viewRefresh: Promise<void> | null = null;
  documentBinding: ActorDocumentBindingV1 | null = null;
  documentBindingGeneration = 0n;
  documentBackboneReady = false;
  backboneDraining = false;
  pendingBackboneBeforeBinding: Uint8Array[] = [];
  pendingBackboneBeforeBindingBytes = 0;
  pollTail: Promise<void> = Promise.resolve();
  turnTail: Promise<void> = Promise.resolve();
  localEffectTail: Promise<void> = Promise.resolve();
  localEffectFailure: Error | null = null;
  lastActionSequence = 0;
  lastEphemeral: BrowserActorEphemeralSnapshotV1 | null = null;
  retirement: Promise<"retired" | "unconfirmed"> | null = null;
  closed = false;
  private receivers: WorkerWitnessReceiversV1 | null = null;
  private escrow: WorkerWitnessEscrowV1 | null = null;
  private control: WorkerWitnessControlV1 | null = null;
  private exchange: WorkerWitnessExchangeV1 | null = null;
  private selectionReceiver: WorkerWindowSelectionReceiverV1 | null = null;
  private deliveryWake: (() => void) | null = null;
  private retirementWake: ((owner: Parameters<WorkerWitnessReceiversV1["cancel"]>[0], child: object) => void) | null = null;
  readonly artifact: ArtifactState;readonly lease: DocumentExecutionTargetLease;public grant: DocumentBrowserActorGrant;readonly retire: () => void;
  constructor(artifact: ArtifactState, lease: DocumentExecutionTargetLease, grant: DocumentBrowserActorGrant, retire: () => void, nextGeneration: () => bigint) {
    this.artifact = artifact;
    this.lease = lease;
    this.grant = grant;
    this.retire = retire;
    const fields = lease.fields();
    this.scope = Object.freeze({ ...fields.scope });
    this.windowKindId = fields.surface.windowKindId;
    this.windowKeys = new Set(lease.renderSurfaces().windows.map(({ key }) => key));
    this.surfaceKeys = new Set([...this.windowKeys, ...lease.renderSurfaces().panels.map(({ key }) => key), ...BROWSER_ACTOR_VISIBLE_SURFACES_V1.sections.map(({ bodyKey }) => bodyKey)]);
    this.generation = nextGeneration();
    this.pickerActions = new PickerActionRegistry(
      () => ({ child: this.child, activationGeneration: this.generation, closed: this.closed || this.abort.signal.aborted }),
      (child, action) => this.child === child && this.lease.browserActorPickerCustodyNegotiated(this.child, action.appId, action.windowKindId, action.actionId),
    );
    this.originalMedia = new SignedOriginalMediaOwner(this.scope.documentId, () => {
      const child = this.child;
      return { child, bindingGeneration: this.documentBindingGeneration, closed: child === null || !this.ownsCurrentChild(child) };
    });
    this.originalMediaTransfer = new SignedOriginalMediaTransfer(this.originalMedia);
    this.observeHostWindowRoster();
    this.abort.signal.addEventListener("abort", () => {
      this.control?.close();
      this.exchange?.close();
      this.receivers?.close();
      this.selectionReceiver?.close();
      this.claimedDownloads.close();
      this.operationCompletions.close();
      this.publicationReceipts.close();
      this.mutationBarrier.close();
      this.pickerActions.retire();
      this.originalMediaTransfer.retire();
    }, { once: true });
  }

  private ownsCurrentChild(child: DocumentBrowserActorChild): boolean {
    if (this.closed || this.abort.signal.aborted || this.child !== child) return false;
    try { this.lease.assertBrowserActorCurrent(); return true; } catch { return false; }
  }

  markPublicationReplyPosted(result: BrowserActorActionResultV1, clientInstanceId: string): void {
    const child = this.child;
    if (child !== null && this.ownsCurrentChild(child)) this.publicationReceipts.posted(child, result, clientInstanceId);
  }

  receivePublicationReceipt(receipt: import("@semio-tech/framework/browser-bundle/action-handoff").BrowserActorPublicationReceiptV1 & { readonly clientInstanceId: string }): boolean {
    const child = this.child;
    return child !== null && this.ownsCurrentChild(child) && this.artifact.openClientInstanceId === receipt.clientInstanceId && this.publicationReceipts.receive(child, receipt);
  }

  windowSelectionReceiver(): WorkerWindowSelectionReceiverV1 {
    return this.selectionReceiver ??= new WorkerWindowSelectionReceiverV1(this.lease, child => this.ownsCurrentChild(child));
  }

  closeWindowSelection(): void {
    this.selectionReceiver?.close();
  }

  postClaimedDownloadOffer(child: DocumentBrowserActorChild, offer: BrowserActorClaimedDownloadOfferV1 | undefined): void {
    if (offer !== undefined && this.ownsCurrentChild(child)) post({ ...offer, clientInstanceId: this.artifact.openClientInstanceId });
  }

  markClaimedDownloadReplyPosted(result: BrowserActorActionResultV1): void {
    const child = this.child;
    if (child !== null && this.ownsCurrentChild(child)) this.postClaimedDownloadOffer(child, this.claimedDownloads.markPosted(child, result));
  }

  postOperationCompletion(child: DocumentBrowserActorChild, completion: BrowserActorOperationCompletionV1 | undefined): void {
    if (completion !== undefined && this.ownsCurrentChild(child)) post({ ...completion, clientInstanceId: this.artifact.openClientInstanceId });
  }

  markOperationReplyPosted(result: BrowserActorActionResultV1): void {
    const child = this.child;
    if (child !== null && this.ownsCurrentChild(child)) this.postOperationCompletion(child, this.operationCompletions.markPosted(child, result));
  }

  witnessReceivers(): WorkerWitnessReceiversV1 {
    if (this.abort.signal.aborted) throw Error("worker witness: session closed");
    return this.receivers ??= new WorkerWitnessReceiversV1(8, 30000, (owner, child) => this.retirementWake?.(owner, child));
  }
  witnessEscrow(): WorkerWitnessEscrowV1 { const receivers = this.witnessReceivers(); return this.escrow ??= new WorkerWitnessEscrowV1(receivers); }
  witnessExchange(): WorkerWitnessExchangeV1 {
    if (this.abort.signal.aborted) throw Error("worker witness: session closed");
    return this.exchange ??= new WorkerWitnessExchangeV1();
  }
  witnessControl(): WorkerWitnessControlV1 {
    if (this.abort.signal.aborted || !this.receivers) throw Error("worker witness: no live custody");
    return this.control ??= new WorkerWitnessControlV1(this.receivers, child => !this.abort.signal.aborted && this.child === child, (owner, child, birth, token) => this.witnessEscrow().retireSettled(owner, child, birth, token));
  }
  setWitnessDeliveryWake(wake: () => void): void { this.deliveryWake = wake; }
  setWitnessRetirementWake(wake: (owner: Parameters<WorkerWitnessReceiversV1["cancel"]>[0], child: object) => void): void { this.retirementWake = wake; }
  wakeWitnessDelivery(): void { this.deliveryWake?.(); }
  markWitnessReplyPosted(result: Parameters<WorkerWitnessReceiversV1["markPosted"]>[0]): boolean { const posted = !!this.child && !!this.receivers?.markPosted(result, this.child); if (posted) this.deliveryWake?.(); return posted; }
  witnessRetirementIdentity(owner: Parameters<WorkerWitnessReceiversV1["retirementIdentity"]>[0], child: object) { return this.receivers?.retirementIdentity(owner, child) ?? null; }
  nextWitnessDelivery(child: object) { return this.escrow?.next(child) ?? null; }
  cancelWitnessReceiver(owner: Parameters<WorkerWitnessReceiversV1["cancel"]>[0]): void { this.receivers?.cancel(owner); this.exchange?.cancel(owner); }
  settleWitnessAnswer(answer: unknown): boolean { return this.exchange?.answer(answer) ?? false; }
  async offerWitnessPage(owner: Parameters<WorkerWitnessReceiversV1["offer"]>[0], child: object, birth: Parameters<WorkerWitnessReceiversV1["offer"]>[2], page: Parameters<WorkerWitnessReceiversV1["offer"]>[3], terminal = false) {
    if (this.child !== child || this.abort.signal.aborted) return null;
    return this.witnessReceivers().offer(owner, child, birth, page, async bytes => {
      const accepted = await this.witnessExchange().offer(this.artifact.openClientInstanceId, owner, bytes, post);
      try { this.lease.assertBrowserActorCurrent(); return accepted && this.child === child && !this.abort.signal.aborted; } catch { return false; }
    }, terminal);
  }
  async acknowledgeWitnessPage(owner: Parameters<WorkerWitnessEscrowV1["acknowledge"]>[0], child: object, confirm: Parameters<WorkerWitnessEscrowV1["acknowledge"]>[2]): Promise<boolean> {
    return this.witnessEscrow().acknowledge(owner, child, async ack => { const accepted = await confirm(ack); try { this.lease.assertBrowserActorCurrent(); return accepted && this.child === child && !this.abort.signal.aborted; } catch { return false; } });
  }

  get renderedUiRevision(): number {
    return this.renderedSurfaceRevisions.get(this.windowKindId) ?? 0;
  }

  /** 🪟️ Returns host roster data only while its rendered view and actor generation remain current. */
  currentWindowRoster(): BrowserActorWindowRosterV1 | null {
    const roster = this.renderedWindowRoster;
    if (this.closed || this.abort.signal.aborted || roster?.generation !== this.generation || roster.view !== this.artifact.browserActorViewState) return null;
    try { this.lease.assertBrowserActorCurrent(); return roster; } catch { return null; }
  }

  /** 🎨️ A revision witnessed by an acknowledgement in the current rendered host-view turn. */
  paintedWindowRevision(id: string): number | null {
    return this.currentWindowRoster()?.windows.some(window => window.id === id) ? this.paintedWindowRevisions.get(id) ?? null : null;
  }

  /** 🪪️ Retires identities removed or rebound during this actor activation, including updates between turns. */
  observeHostWindowRoster(): void {
    const next = new Map((this.artifact.browserActorViewState?.windowInstances ?? []).map(window => [window.id, window.windowKindId] as const));
    for (const [id, kind] of this.observedWindows) if (next.get(id) !== kind) {
      if (this.retiredWindowIds.size >= 4096 && !this.retiredWindowIds.has(id)) this.windowHistoryExhausted = true;
      else this.retiredWindowIds.add(id);
    }
    this.observedWindows = next;
  }

  /** 🛂️ Requires a current exact paint and an instance identity never retired in this activation. */
  admitsPaintedSecondaryWindow(id: string, kind: string, revision: number): boolean {
    if (this.windowHistoryExhausted || this.retiredWindowIds.has(id) || this.observedWindows.get(id) !== kind) return false;
    const roster = this.currentWindowRoster();
    return !!roster?.windows.some(window => window.id === id && window.windowKindId === kind) && this.paintedWindowRevision(id) === revision && revision >= 1;
  }

  /** 🩹️ Records an already validated patch acknowledgement only for its still-current render turn. */
  recordAcknowledgedWindow(id: string, revision: number): void {
    const roster = this.paintingWindowRoster;
    if (roster && roster.generation === this.generation && roster.view === this.artifact.browserActorViewState && roster.windows.some(window => window.id === id)) this.paintingWindowRevisions.set(id, revision);
    else if (!roster && this.currentWindowRoster()?.windows.some(window => window.id === id)) this.paintedWindowRevisions.set(id, revision);
  }
}
