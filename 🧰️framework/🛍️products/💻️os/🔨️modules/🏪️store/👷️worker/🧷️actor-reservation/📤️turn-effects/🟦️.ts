import { retainedDownloadMetadata, type DownloadDescriptor } from "./download-claims.ts";
import { parseDocumentBackboneTransportMessage } from "../../../../../../../🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import type { ReservationSession } from "../🗃️state/🟦️.ts";
import type { ReservationHub } from "../🧩️hub/🟦️.ts";
import { documentBackboneEffectV1 } from "@semio-tech/framework/backbone/binding";
import { type BrowserActorCommandBackboneEnvelopeV1, type BrowserActorCommandPublicationV1, encodeBrowserActorHostEffectV1, decodeBrowserActorIntentPublicationV1, decodeBrowserActorCommandPublicationV1, decodeBrowserActorUnsolicitedPublicationV1, requireBrowserActorCommandBackboneProjectionV1 } from "@semio-tech/framework/browser-bundle/action-handoff/publication";
import type { BrowserActorChildValue } from "@semio-tech/framework-plugin/browser-bundle/child";
import { wireSpawnJob, typedOperationResult, typedOperationPageAnswerV1, claimedDownloadMetadata, TYPED_OPERATION_LANE_COMMIT_WITNESS } from "@semio-tech/framework-actor/wire-turn";
import { TYPED_OPERATION_LANE_WINDOW_SELECTION, TYPED_OPERATION_LANE_TERMINAL, TYPED_OPERATION_LANE_FAULT, typedOperationArtifactReceipt } from "@semio-tech/framework-actor/wire-turn/turn-result";
import { faultDisplayMessage, decodePackValue } from "../../../../../🟦️";
import { BROWSER_ACTOR_ACTION_MUTATION_MAXIMUM, parseBrowserActorHostEffectBytesV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import { HISTORY_TRANSITION_DIFF_SCHEMA } from "@semio-tech/framework-replication";
import { decodeCurrentByteRange, type CurrentByteRange } from "@semio-tech/framework/browser-bundle/document-query";
import { type BrowserActorActionPublication, type BrowserActorSpawnedJob, browserActorBytes, browserActorRecord, browserActorTurnResult } from "../../🧩️actor-wire-helpers/🟦️.ts";

declare module "../🧩️hub/🟦️.ts" {
  interface ReservationCollaborators { effects: ReservationTurnEffects }
}

/** 📤️ Routes the WIT effects of one guest turn to the backbone port, the typed-operation and publication decoders and the job driver. */
export class ReservationTurnEffects {
  private readonly session: ReservationSession;
  private readonly hub: ReservationHub;
  constructor(hub: ReservationHub) {this.hub=hub; this.session = hub.session; }

  /** 🧭️ Routes one guest turn's WIT effects: backbone messages to the hub port, Shell messages to the typed-operation and
   * publication decoders, spawned jobs to the job driver, and only the closed host-intent set to the Shell. A
   * `publish-event` is the guest's own pub/sub publication and has no Shell consumer — the local shard lane's
   * `wireEffectToFriendly` yields nothing for it either — so it is neither forwarded nor fatal (a committed checkpoint
   * publishes one, and treating it as a foreign host effect closed the document child on every auto check-in:
   * `unsupported host effect publish-event`, hub 7800, ticket 26/09/23 C10). An app command's invocation projects the
   * OPERATION envelopes it sent; history transitions (undo, redo, checkpoint commit — `HISTORY_TRANSITION_DIFF_SCHEMA`)
   * are framework records no invocation projects, so a checkpoint's transition is routed without a projection. */
  async routeTurnEffects(value: BrowserActorChildValue, mode: "ordinary" | "control" | BrowserActorActionPublication = "ordinary", receiveReply?: (payload: Uint8Array) => boolean, source: boolean | { child: NonNullable<ReservationSession["child"]>; assertCurrent: () => void } = false, receiveRespond?: (effect: BrowserActorChildValue) => boolean): Promise<Readonly<{ receipts: readonly Uint8Array[]; mutations: number; publications: number; refusals: readonly string[]; hostEffects: readonly (readonly number[])[]; historyPatches: readonly (readonly number[])[]; jobs: readonly BrowserActorSpawnedJob[]; acknowledgements: readonly BrowserActorChildValue[]; controlOutbound: readonly Uint8Array[] }>> {
    const retiring = source === true;
    const result = browserActorTurnResult(value),
      effects = result.effects;
    if (effects !== undefined && !Array.isArray(effects)) throw new Error("document browser actor: invalid effects");
    const receipts: Uint8Array[] = [],
      hostEffects: (readonly number[])[] = [],
      jobs: BrowserActorSpawnedJob[] = [],
      historyPatches: (readonly number[])[] = [],
      acknowledgements: BrowserActorChildValue[] = [],
      messages: Readonly<{ payload: Uint8Array }>[] = [],
      controlOutbound: Uint8Array[] = [],
      commandEnvelopes: BrowserActorCommandBackboneEnvelopeV1[] = [];
    const refusals: string[] = [];
    const currentByteRanges: CurrentByteRange[] = [];
    const downloads: { token: NonNullable<ReturnType<typeof typedOperationResult>>["token"]; descriptor: DownloadDescriptor }[] = [];
    const artifactReceipts: { page: NonNullable<ReturnType<typeof typedOperationResult>>; acknowledgement: object }[] = [];
    const terminalPages: { page: NonNullable<ReturnType<typeof typedOperationResult>>; acknowledgement: object; fault?: string }[] = [];
    let mutations = 0,
      publications = 0,
      artifactPages = 0,
      commandPublication: Extract<BrowserActorCommandPublicationV1, { readonly kind: "invocation" }> | null = null;
    const completions: Extract<BrowserActorCommandPublicationV1, { readonly kind: "completion" }>[] = [];
    for (const raw of (effects ?? []) as BrowserActorChildValue[]) {
      const effect = browserActorRecord(raw, "document browser actor: invalid effect");
      if (effect.tag === "respond" && receiveRespond?.(raw)) continue;
      if (effect.tag === "publish-event") continue;
      if (effect.tag === "link-resolve") { this.hub.links.schedule(effect.val); continue; }
      if (effect.tag === "current-byte-range") {
        const request = decodeCurrentByteRange(effect.val);
        if (!request || currentByteRanges.length >= 4) throw Error("current-byte-range.invalid-request");
        currentByteRanges.push(request);
        continue;
      }
      if (typeof effect.tag === "string" && effect.tag.startsWith("document-original-")) {
        const receipt = effect.tag.startsWith("document-original-upload-") ? await this.hub.uploads.handle(raw, retiring) : await this.hub.originals.handle(raw, retiring);
        if (receipt === null) throw new Error("document browser actor: unknown original effect");
        acknowledgements.push(receipt);
        continue;
      }
      if (effect.tag === "spawn-job" && mode !== "control") {
        const { job, kind, input } = wireSpawnJob({ tag: effect.tag, val: effect.val }).spawnJob;
        jobs.push({ job, kind, input: input.slice() });
        continue;
      }
      if (effect.tag !== "send-message") {
        if (typeof mode === "string") throw new Error("document browser actor: unsupported effect");
        hostEffects.push(encodeBrowserActorHostEffectV1(effect));
        continue;
      }
      const body = browserActorRecord(effect.val, "document browser actor: invalid message effect"),
        target = browserActorRecord(body.target, "document browser actor: invalid message target"),
        payload = browserActorBytes(body.payload, "document browser actor: invalid message payload");
      const origin = body.origin == null ? null : browserActorRecord(body.origin, "document browser actor: invalid backbone origin");
      if (origin !== null && (target.tag !== "backbone" || typeof origin.operation !== "bigint" || typeof origin.admissionGeneration !== "bigint" || origin.operation < 0n || origin.operation > 0xffffffffffffffffn || origin.admissionGeneration < 0n || origin.admissionGeneration > 0xffffffffffffffffn || (origin.disposition !== "message" && origin.disposition !== "drained"))) throw new Error("document browser actor: invalid backbone origin");
      if (target.tag === "shell") {
        if (target.val !== 0) throw new Error("document browser actor: foreign shell effect");
        const page = typedOperationResult({ tag: "send-message", val: { target: { tag: "shell", val: target.val }, payload } });
        if (page?.lane === TYPED_OPERATION_LANE_WINDOW_SELECTION) {
          if (mode === "control" || typeof source !== "object" || source.child !== this.session.child) throw new Error("selection: guest delivery is not admitted");
          source.assertCurrent();
          if (!this.session.windowSelectionReceiver().offer(source.child,page)) throw new Error("selection: page custody refused");
          continue;
        }
        if (page?.lane === TYPED_OPERATION_LANE_COMMIT_WITNESS) {
          if (mode === "control" || typeof source !== "object" || source.child !== this.session.child || !this.session.lease.browserActorCommitWitnessNegotiated(source.child)) throw new Error("commit-witness: guest delivery is not admitted");
          source.assertCurrent();
          if (!this.session.witnessEscrow().hold(source.child, page)) throw new Error("commit-witness: page custody refused");
          this.session.wakeWitnessDelivery();
          continue;
        }
        if (receiveReply?.(payload)) continue;
        if (page !== null) {
          const retained = page.lane === 9 ? retainedDownloadMetadata(page.payload) : undefined;
          if (page.lane === 9) {
            const descriptor = retained ?? claimedDownloadMetadata(page.payload, page.token);
            if (descriptor !== null) downloads.push({ token: page.token, descriptor });
          }
          const answer = typedOperationPageAnswerV1(page);
          const fault = answer.refused ? new TextDecoder().decode(page.payload) : undefined;
          if (answer.artifact) artifactPages += 1;
          const acknowledgement = { tag: "message", val: { source: { tag: "shell", val: page.token.receiver }, payload: Uint8Array.from(answer.acknowledgement.payload.payload) } };
          acknowledgements.push(acknowledgement);
          if (answer.artifact) artifactReceipts.push({ page, acknowledgement });
          if (retained !== undefined || page.lane === TYPED_OPERATION_LANE_TERMINAL || page.lane === TYPED_OPERATION_LANE_FAULT) terminalPages.push({ page, acknowledgement, fault });
          else if (fault !== undefined) refusals.push(faultDisplayMessage(Array.from(page.payload), decodePackValue));
          continue;
        }
        if (mode === "control") receipts.push(payload);
        else if (typeof mode !== "string") {
          const publication = mode.kind === "ui-intent" ? decodeBrowserActorIntentPublicationV1(payload, mode.sequence) : decodeBrowserActorCommandPublicationV1(payload, mode.sequence);
          if (publication.kind === "ephemeral") {
            this.session.lastEphemeral = publication.snapshot;
            continue;
          }
          if (publication.kind === "merge-report") continue;
          if (publication.kind === "error") {
            refusals.push(publication.detail);
            continue;
          }
          if (publication.kind !== "emit" && publication.historyPatch !== null) historyPatches.push(publication.historyPatch);
          if (publication.kind === "operation-completed") {
            if (mode.commit !== null) throw new Error("action-publication-mismatch");
            mode.commit = { operation: publication.operation.toString(10), revision: publication.revision.toString(10) };
            continue;
          }
          if (publication.kind === "completion") {
            completions.push(publication);
            continue;
          }
          if (publication.kind === "invocation") {
            if (commandPublication !== null) throw new Error("action-publication-mismatch");
            commandPublication = publication;
          }
          publications += 1;
        } else {
          const publication = decodeBrowserActorUnsolicitedPublicationV1(payload);
          if (publication.kind === "ephemeral") this.session.lastEphemeral = publication.snapshot;
          if (publication.kind === "completion" || publication.kind === "operation-completed") {
            if (publication.historyPatch !== null) historyPatches.push(publication.historyPatch);
            if (publication.kind === "completion") completions.push(publication);
          }
        }
        continue;
      }
      if (target.tag !== "backbone" || typeof target.val !== "string") throw new Error("document browser actor: unsupported message target");
      if (origin?.disposition === "drained") {
        if (payload.length !== 0 || this.session.documentBinding === null || target.val !== this.session.documentBinding.port.uri) throw new Error("actor-document-port.invalid-fence");
        continue;
      }
      if (mode === "control") {
        if (this.session.documentBinding === null || target.val !== this.session.documentBinding.port.uri) throw new Error("actor-document-port.foreign-uri");
        controlOutbound.push(payload);
        continue;
      }
      if (!this.session.documentBackboneReady && !this.session.backboneDraining) throw new Error("actor-document-port.not-live");
      const binding = this.session.documentBinding;
      if (binding === null || target.val !== binding.port.uri) throw new Error("actor-document-port.foreign-uri");
      const kind = documentBackboneEffectV1(payload),
        parsed = kind === "mutations" ? parseDocumentBackboneTransportMessage(payload) : null,
        messageMutations = parsed?.kind === "batch" ? parsed.envelopes.length : 0;
      mutations += messageMutations;
      if (mutations > BROWSER_ACTOR_ACTION_MUTATION_MAXIMUM) throw new Error("document browser actor: mutation effect limit");
      if (typeof mode !== "string" && mode.kind === "app-command" && parsed?.kind === "batch") commandEnvelopes.push(...parsed.envelopes);
      messages.push({ payload });
    }
    if (typeof mode !== "string" && mode.kind === "app-command") {
      const projections = [...(commandPublication === null ? [] : [commandPublication]), ...completions],
        carrying = projections.filter((publication) => publication.projection.mutations.length !== 0);
      if (carrying.length > 1) throw new Error("action-publication-mismatch");
      const owner = carrying[0] ?? projections[0];
      if (carrying.length === 0 && artifactPages !== 0) {
        for (const publication of projections) requireBrowserActorCommandBackboneProjectionV1(publication, []);
      } else {
        const operationEnvelopes = commandEnvelopes.filter((envelope) => envelope.diff.schema !== HISTORY_TRANSITION_DIFF_SCHEMA);
        if (owner === undefined && operationEnvelopes.length !== 0) throw new Error("action-publication-unprojected");
        for (const publication of projections) requireBrowserActorCommandBackboneProjectionV1(publication, publication === owner ? operationEnvelopes : []);
      }
    }
    const started = commandPublication?.started;
    if (started !== undefined) {
      if (typeof mode === "string" || mode.started !== undefined || mode.frames !== 0 || refusals.length !== 0) throw new Error("action-publication-mismatch");
      if (typeof source !== "object" || source.child !== this.session.child) throw new Error("action-owner-mismatch");
      source.assertCurrent();
      mode.started = started;
      if (started.operationId !== "0") {
        const hold = mode.accounting?.hold();
        const owner = mode.owner ?? mode.accountingOwner;
        if (owner !== undefined) {
          try { this.session.operationCompletions.started(source.child, owner, started, hold, mode.owner !== undefined); }
          catch (error) { hold?.finish(false); throw error; }
        } else hold?.finish(false);
      }
      if(mode.selectionRequested && typeof source==="object" && this.session.windowSelectionReceiver().matches(source.child,mode.sequence) && !this.session.windowSelectionReceiver().bindStarted(source.child,started)) throw new Error("selection: operation start mismatch");
    }
    if (typeof source === "object" && source.child === this.session.child) {
      for (const { page, acknowledgement } of artifactReceipts) {
        source.assertCurrent();
        const receipt = typedOperationArtifactReceipt(page);
        if (receipt !== null) this.session.operationCompletions.observeArtifact(source.child, page.token, acknowledgement, receipt.before);
      }
    }
    for (const { page, acknowledgement, fault } of terminalPages) {
      const admitted = typeof source === "object" && source.child === this.session.child && (source.assertCurrent(), this.session.operationCompletions.observe(source.child, page.token, acknowledgement, fault));
      if (!admitted && fault !== undefined) refusals.push(faultDisplayMessage(Array.from(page.payload), decodePackValue));
    }
    if (currentByteRanges.length !== 0) {
      if (mode === "control" || typeof source !== "object" || source.child !== this.session.child) throw Error("current-byte-range.foreign-source");
      source.assertCurrent();
      for (const request of currentByteRanges) this.hub.currentByteRanges.schedule(source.child, request);
    }
    if (downloads.length !== 0) {
      if (typeof source !== "object" || source.child !== this.session.child) throw new Error("claimed-download-foreign-source");
      source.assertCurrent();
      for (const { token, descriptor } of downloads) {
        if (token.receiver !== 0) throw new Error("claimed-download-foreign-operation");
        if (typeof mode === "string" || mode.started?.operationId !== token.operation.toString() || mode.started.generation !== token.generation.toString()) {
          this.session.postClaimedDownloadOffer(source.child, this.session.claimedDownloads.late(source.child, token.operation, token.generation, descriptor));
          continue;
        }
        if (!this.session.claimedDownloads.publish(source.child, token.operation, token.generation, descriptor)) continue;
        const { filename, mimeType, data, encoding } = descriptor;
        hostEffects.push(encodeBrowserActorHostEffectV1({ tag: "download-media-export", val: { filename, mimeType, data, encoding } }));
        mode.claimedDownload = true;
      }
    }
    const retainedHostEffects = parseBrowserActorHostEffectBytesV1(hostEffects);
    if (retainedHostEffects.length > 1) throw new Error("document browser actor: host effect limit");
    for (const message of messages) {
      const binding = this.session.documentBinding;
      if (binding === null || !binding.port.send(binding.port.uri, message.payload)) throw new Error("actor-document-port.retired");
    }
    await this.session.localEffectTail;
    if (this.session.localEffectFailure !== null) throw this.session.localEffectFailure;
    return { receipts, mutations, publications, refusals, hostEffects: retainedHostEffects, historyPatches, jobs, acknowledgements, controlOutbound };
  }
}
