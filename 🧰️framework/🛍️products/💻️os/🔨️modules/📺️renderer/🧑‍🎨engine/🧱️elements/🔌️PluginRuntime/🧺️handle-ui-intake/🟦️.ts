import { markInstanceLifecycleTurnV1, markRetirementV1 } from "./🔍️retirement-trace/🟦️.ts";
/** 🧺️ Phase 4 of `loadPluginModule`: retained-UI patch intake, surface projection and the instance close ladder of one plugin handle.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | PluginRuntime}, which re-exports every public name below so import specifiers stay unchanged.
 */

import { type PluginUiRefreshRequest, type PluginUiRefreshResponse, type PluginUiRefreshSectionResponse, type UiRefreshSectionKey } from "@semio-tech/framework";
import { type BuiltNode } from "@semio-tech/framework";
import { SemioFaultError } from "@semio-tech/framework";
import { DEFAULT_UI_DOCUMENT_LIMITS } from "../../📃️UiDocumentStore/🟦️.tsx";
import { OwnedUiPatchIntake } from "../../📃️UiDocumentStore/📥️intake/🟦️.ts";
import { type OwnedUiPatchAcknowledgementEntry } from "@semio-tech/framework/actor/shard-client/ui-patch";
import { type ShardInstanceLifecycleLease } from "@semio-tech/framework/actor/shard-client/activation";
import { OwnedUiInstance, type OwnedUiInstanceRetirement, type OwnedUiInstanceSurface, type OwnedUiPatchAcknowledgement } from "@semio-tech/ui-contract/retained/instance";
import type { RetainedUiNodeRecord } from "@semio-tech/ui-contract/retained/wire/typed";
import { hostContinuations } from "@semio-tech/framework/async/continuation";
import { hopTrace } from "@semio-tech/framework-trace";
import { retainedSurfaceId, wirePatchSurfaceId, type WireTurnResult, type WireVariant } from "../🪝️wire-codec/🟦️.ts";
import { markPluginInstanceRetiredV1 } from "../🪦️instance-retirement/🟦️.ts";
import { ownedUiComponentToBuilt } from "../🪟️retained-ui-patch/🟦️.ts";
import { serializePerActor, submitPluginLifecycleTurn } from "../🧵️turn-dispatch/🟦️.ts";
import { createRetainedUiCloseLadderV1, PLUGIN_UI_CONTINUATION_LIMIT, PLUGIN_UI_INTAKE_STEP_CEILING, type PluginPatchAcceptance, createUiIntakeSliceV1, uiPatchAdmissionRoundsV1 } from "../🔁️turn-settle/🟦️.ts";
import { yieldPluginUiContinuation } from "../⏩️continuation-yield/🟦️.ts";
import { retainedUiRefreshEffects, sectionValueFromBuiltNode, uiRefreshSectionTargets, uiRefreshSectionUnchanged } from "../🖼️surface-refresh/🟦️.ts";
import { createInstanceTable, type PluginHandleScope } from "../🪢️handle-scope/🟦️.ts";
import {createAcknowledgedUiSurfaceLeases} from './lease.ts';
import { renderFaultNodeV1, renderFaultOfV1, takeSurfaceAnewV1 } from "./render-fault.ts";
import { announcePluginUiRefusedV1, createPluginUiIntakeRejectionLedgerV1, PluginUiIntakeRejectedError, pluginUiIntakeRejectionNoticeV1, pluginUiIntakeRejectionV1 } from './rejection.ts';
import { localizedTextsV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { collectUiAcknowledgementTurnsV1 } from "./acknowledgement-order.ts";

const UI_INTAKE_GRANT=Object.freeze({maxItems:256,maxBytes:65536});


//#region 🔖️plugin-runtime
/** 🧺️ Phase 4a of {@link loadPluginModule}: retained-UI patch admission — the per-instance intake lane, the round-wise
 * admission and acknowledgement of a turn's patch page, surface installation and publication announcements. */
function createUiPatchAdmission(scope: PluginHandleScope, instances: ReturnType<typeof createInstanceTable>, reads:ReturnType<typeof createAcknowledgedUiSurfaceLeases>) {
  const { pluginId, lifecycleByInstance, uiOwnerByInstance, uiSurfaceByInstance, uiIntakesByInstance } = scope;
  const { requireActorId } = instances;
  const rejections = createPluginUiIntakeRejectionLedgerV1((error) => {
    console.error(`[os-shell] ${pluginId}#${error.origin}: guest UI patch refused`, error.rejection);
    announcePluginUiRefusedV1(`${pluginId}:${error.origin.split(":", 1)[0]}`);
  });
  const ownsUi = (instanceId: number, lease: ShardInstanceLifecycleLease, owner: OwnedUiInstance) =>
    !scope.state.disposing && !scope.closingInstances.has(instanceId) && lifecycleByInstance.get(instanceId) === lease &&
    uiOwnerByInstance.get(instanceId) === owner && scope.actorIdByInstance.get(instanceId) === lease.activation.actorId;
  /** 🩺️ When each retained surface last became CURRENT — the instant its newest patch finished
   * installing. The projection that first carries that surface onward closes `patch.paint` against it,
   * which is what makes "the guest published it" → "the shell holds it" a measured interval rather
   * than an inference from whichever refresh happened to be in flight. */
  const uiSurfaceInstalledAtMs = new Map<string, number>();
  /** 📣️ Listeners for {@link announceSurfacePublications} — the host's own "this surface is current
   * now" door, answered by a projection-only pass that crosses to no guest. */
  const surfacePublicationListeners = new Set<(instanceId: number, surfaceIds: readonly string[]) => void>();
  /** 📣️ Says that a patch has finished installing and its surface is now CURRENT in the host's own
   * retained store.
   *
   * 🐛️ Without this door a published surface reached the DOM only when the shell NEXT asked for a
   * refresh, because the projection that paints it is request-driven and the patch that makes it
   * current arrives on whatever turn the guest happened to finish it on — a drain turn, a job
   * completion, a later continuation of somebody else's settle. A peer measured the consequence on a
   * live tool run (ticket 26/09/13/INTERACTIVE-TOOLS-VISIBLE-PROCESS phase 8): the shell asked every
   * 100–400 ms, the world patch cost ~30 ms of intake, and it landed 250–800 ms after the request
   * that wanted it — about one scene update per second. The publication is the event; the refresh
   * request is not. Announced AFTER the whole batch is installed and dispatched through the host's one
   * {@link hostContinuations} scheduler, so a listener can never re-enter the turn loop that is still
   * running. */
  const announceSurfacePublications = (instanceId: number, surfaceIds: readonly string[]): void => {
    if (surfaceIds.length === 0 || surfacePublicationListeners.size === 0) return;
    const announced = [...surfaceIds];
    hostContinuations.schedule(() => {
      for (const listener of surfacePublicationListeners) {
        try {
          listener(instanceId, announced);
        } catch (error) {
        }
      }
    }, 0);
  };
  /** 🎟️ Per-step intake slice. One item per step made the 4 096-step continuation budget a hard
   * 4 096-item ceiling on a single surface patch (a 180-object world scene exhausts it); 256 items /
   * 64 KiB per step keeps each slice sub-millisecond while the budget bounds a patch at ~1 M items. */
  const uiGrant = UI_INTAKE_GRANT;
  /** 🚦 The instance's ONE owning intake. Every path that accepts UI patches for an instance — the
   * `settlePluginTurn` accept callback of a command turn, the owed/drain settle, the ShellHost progress
   * subscription's refresh, a job completion, the hot-swap close — enters through here, so a patch
   * offered while another is open WAITS instead of meeting a busy surface cell. Keyed by the
   * plugin-qualified instance id (never reused) so a hot swap that replaces the handle keeps the same
   * queue, and backed by the file's own bounded {@link serializePerActor} rather than a second
   * mechanism. The recursion over each round's acknowledgement turn deliberately does NOT re-enter:
   * it is already inside this queue's one admission. */
  const serializeInstanceUiIntake = <T,>(instanceId: number, run: () => Promise<T>): Promise<T> => serializePerActor(`ui-intake:${pluginId}#${instanceId}`, run);
  const closeIntake = async (instanceId: number, intake: OwnedUiPatchIntake): Promise<void> => {
    intake.beginClose();
    const slice = createUiIntakeSliceV1();
    for (let step = 1; !intake.terminalIsEmpty(); step += 1) {
      if (step > PLUGIN_UI_CONTINUATION_LIMIT) throw new Error("plugin-ui.intake-close-budget-exhausted");
      const current = intake.closeStep(uiGrant);
      if (current.kind === "blocked" || current.kind === "rejected") throw new Error(`plugin-ui.intake-close-${current.kind}:${current.phase}`);
      if (slice.owes(step)) await yieldPluginUiContinuation();
    }
    uiIntakesByInstance.get(instanceId)?.delete(intake);
  };
  type AdmittedUiPatch = { readonly surfaceId: string; readonly intake: OwnedUiPatchIntake; readonly entry: OwnedUiPatchAcknowledgementEntry; readonly startedMs: number };
  /** 🧺️ Installs each admitted surface after its patch acknowledgement and returns every actor crossing in submission order. */
  const installUiPatchRound = async (instanceId: number, lease: ShardInstanceLifecycleLease, owner:OwnedUiInstance, admitted: readonly AdmittedUiPatch[]): Promise<readonly WireTurnResult[]> => {
    const acknowledged = await submitPluginLifecycleTurn(lease, { kind: "issued-ui-acks", entries: admitted.map(({ entry }) => entry) }, "Interactive");
    if (!acknowledged.submissions || acknowledged.submissions.length !== admitted.length) throw new Error("plugin-ui.acknowledgement-refused");
    const installed: string[] = [];
    for (const [index, { surfaceId, intake, startedMs, entry }] of admitted.entries()) {
      if (!intake.acceptAcknowledgement(acknowledged.submissions[index]!)) throw new Error("plugin-ui.acknowledgement-refused");
      const slice = createUiIntakeSliceV1();
      for (let step = 1; ; step += 1) {
        if (step > PLUGIN_UI_INTAKE_STEP_CEILING) throw new Error(`plugin-ui.publication-close-budget-exhausted:${surfaceId}:${PLUGIN_UI_INTAKE_STEP_CEILING}`);
        const current = intake.advance(uiGrant);
        if (current.kind === "ready") break;
        if (current.kind === "blocked" || current.kind === "rejected") throw new Error(`plugin-ui.intake-${current.kind}:${current.phase}`);
        if (slice.owes(step)) await yieldPluginUiContinuation();
      }
      const surface = intake.takeSurface();
      if (!surface) throw new Error("plugin-ui.surface-missing");
      if (ownsUi(instanceId, lease, owner)) {
        const surfaces=uiSurfaceByInstance.get(instanceId)??new Map<string,OwnedUiInstanceSurface>(),previous=surfaces.get(surfaceId);surfaces.set(surfaceId,surface);uiSurfaceByInstance.set(instanceId,surfaces);
        if (reads.install(instanceId, surfaceId, surface, intake)) {
          rejections.clear(instanceId, surfaceId);
          const installedAtMs = performance.now();
          const { baseRevision, revision, receipt } = entry.source.value;
          uiSurfaceInstalledAtMs.set(`${instanceId}:${surfaceId}`, installedAtMs);
          hopTrace.record("patch.install", startedMs, installedAtMs - startedMs, { instanceId, surfaceId, baseRevision, revision, patchSequence: receipt.patchSequence.toString() });
          installed.push(surfaceId);
        } else if (uiSurfaceByInstance.get(instanceId) === surfaces && surfaces.get(surfaceId) === surface) {
          if (previous) surfaces.set(surfaceId, previous);
          else surfaces.delete(surfaceId);
        }
      }
      await closeIntake(instanceId, intake);
    }
    announceSurfacePublications(instanceId, installed);
    return acknowledged.turns;
  };
  /** 🧯️ Retires patches this round already admitted when a LATER one in the same round failed: their
   * acknowledgement still crosses (a subset is a legal batch) so every cell they hold is released. One
   * admission fault can therefore never leave a surface with an open wire, input page or receipt outbox —
   * the state that made `beginPatch` answer busy for the rest of the instance's life. */
  const retireAdmittedUiPatches = async (instanceId: number, lease: ShardInstanceLifecycleLease, owner:OwnedUiInstance, admitted: readonly AdmittedUiPatch[]): Promise<void> => {
    if (admitted.length === 0) return;
    try {
      await installUiPatchRound(instanceId, lease, owner, admitted);
    } catch (error) {
      console.error(`plugin-ui.intake-retirement-failed: instance ${instanceId} could not retire ${admitted.length} admitted patch(es) (${admitted.map(({ surfaceId }) => surfaceId).join(", ")})`, error);
    }
  };
  const acceptUiPatches = async (instanceId: number, turn: WireTurnResult): Promise<PluginPatchAcceptance> => {
    if (turn.uiPatches.length === 0) return { acknowledgements: [], turns: [] };
    return serializeInstanceUiIntake(instanceId, async () => ({
      acknowledgements: [],
      turns: await collectUiAcknowledgementTurnsV1(turn, PLUGIN_UI_CONTINUATION_LIMIT, next => installOwnedUiPatchTurn(instanceId, next)),
    }));
  };
  /** 📥️ Installs one whole patch page inside the per-instance intake and returns its issued acknowledgements in order. */
  const installOwnedUiPatchTurn = async (instanceId: number, turn: WireTurnResult): Promise<readonly WireTurnResult[]> => {
    if (turn.uiPatches.length === 0) return [];
    requireActorId(instanceId);
    const lease = lifecycleByInstance.get(instanceId);
    const owner = uiOwnerByInstance.get(instanceId);
    if (!lease || !owner || !turn.original || !turn.uiPatchReceipt) throw new Error("plugin-ui.native-owner-required");
    const surfaceIds = turn.uiPatches.map(wirePatchSurfaceId);
    const supplemental: WireTurnResult[] = [];
    for (const round of uiPatchAdmissionRoundsV1(surfaceIds)) {
      const admitted: AdmittedUiPatch[] = [];
      let pending: OwnedUiPatchIntake | null = null;
      try {
        for (const index of round) {
          const surfaceId = surfaceIds[index];
          if (!surfaceId) throw new Error("plugin-ui.projection-surface-required");
          const source = lease.captureUiPatchAuthority(turn.original, index);
          const startedMs = performance.now();
          const intake = new OwnedUiPatchIntake(owner, source);
          reads.beginPatch(instanceId,surfaceId,intake);
          pending = intake;
          const intakes = uiIntakesByInstance.get(instanceId) ?? new Set<OwnedUiPatchIntake>();
          intakes.add(intake); uiIntakesByInstance.set(instanceId, intakes);
          let token: OwnedUiPatchAcknowledgement | null = null;
          let refused = false;
          const slice = createUiIntakeSliceV1();
          for (let step = 1; token === null && !refused; step += 1) {
            if (step > PLUGIN_UI_INTAKE_STEP_CEILING) throw new Error(`plugin-ui.intake-budget-exhausted:${surfaceId}:${PLUGIN_UI_INTAKE_STEP_CEILING}`);
            const current = intake.advance(uiGrant);
            token = intake.peekAcknowledgement();
            if (current.kind === "rejected") {
              const error = rejections.record(instanceId, pluginUiIntakeRejectionV1(surfaceId, current.phase, intake.failure), !ownsUi(instanceId, lease, owner));
              if (!(error instanceof PluginUiIntakeRejectedError)) throw error;
              refused = true;
            } else if (current.kind === "blocked" && token === null) throw new Error(`plugin-ui.intake-blocked:${current.phase}`);
            if (slice.owes(step)) await yieldPluginUiContinuation();
          }
          if (token === null || refused) await closeIntake(instanceId, intake);
          else admitted.push({ surfaceId, intake, entry: { source, token }, startedMs });
          pending = null;
        }
      } catch (error) {
        if (pending) await closeIntake(instanceId, pending).catch((closeError) => console.error(`plugin-ui.intake-retirement-failed: instance ${instanceId} could not close the intake that faulted`, closeError));
        await retireAdmittedUiPatches(instanceId, lease, owner, admitted);
        throw error;
      }
      if (admitted.length === 0) continue;
      const acknowledgedTurns = await installUiPatchRound(instanceId, lease, owner, admitted);
      supplemental.push(...acknowledgedTurns);
    }
    return supplemental;
  };
  return { uiGrant, uiSurfaceInstalledAtMs, serializeInstanceUiIntake, closeIntake, acceptUiPatches, rejections };
}

/** 🧺️ Phase 4b of {@link loadPluginModule}: reads the retained surfaces back as built nodes and answers a refresh request. */
function createUiSurfaceProjection(scope: PluginHandleScope, admission: ReturnType<typeof createUiPatchAdmission>,reads:ReturnType<typeof createAcknowledgedUiSurfaceLeases>) {
  const { state, actorIdByInstance, closingInstances, lifecycleByInstance, uiOwnerByInstance, uiSurfaceByInstance, uiReadsByInstance, turnOutcomes } = scope;
  const { uiGrant, uiSurfaceInstalledAtMs } = admission;
  const advanceUiMaintenance = async (owner: OwnedUiInstance, budget: { steps: number }, phase: string): Promise<void> => {
    const slice = createUiIntakeSliceV1();
    while (owner.maintenancePending) {
      if (++budget.steps > DEFAULT_UI_DOCUMENT_LIMITS.maxNodes * 64) throw new Error(`plugin-ui.${phase}-budget-exhausted`);
      const current = owner.advanceMaintenance(uiGrant);
      if (current.kind === "blocked" || current.kind === "rejected") throw new Error(`plugin-ui.${phase}-${current.kind}:${current.phase}`);
      if (slice.owes(budget.steps)) await yieldPluginUiContinuation();
    }
  };
  const projectOwnedUiSurface = async (instanceId: number, actorId: string, lease: ShardInstanceLifecycleLease, owner: OwnedUiInstance, surface: OwnedUiInstanceSurface): Promise<{ readonly hash: string; readonly value: BuiltNode } | null> => {
    const current = () => !state.disposing && !closingInstances.has(instanceId) && actorIdByInstance.get(instanceId) === actorId && lifecycleByInstance.get(instanceId) === lease && uiOwnerByInstance.get(instanceId) === owner;
    const view = surface.view;
    if (view.root === null) return null;
    if (!view.hash) throw new Error("plugin-ui.surface-hash-required");
    const visited = new Set<number>();
    const budget = { steps: 0 };
    const build = async (id: number, depth: number): Promise<BuiltNode> => {
      if (!current()) throw markPluginInstanceRetiredV1(new Error("plugin-ui.read-stale"));
      if (depth > DEFAULT_UI_DOCUMENT_LIMITS.maxDepth || visited.size >= DEFAULT_UI_DOCUMENT_LIMITS.maxNodes || visited.has(id)) throw new Error("plugin-ui.read-graph-invalid");
      visited.add(id);
      const subscription = surface.subscribeNode(id, () => {});
      let record: RetainedUiNodeRecord | null = null;
      try {
        await advanceUiMaintenance(owner, budget, "read");
        if (!current()) throw markPluginInstanceRetiredV1(new Error("plugin-ui.read-stale"));
        const snapshot = subscription.snapshot;
        if (!snapshot || snapshot.version !== view.revision || !snapshot.record) throw new Error("plugin-ui.read-snapshot-missing");
        record = snapshot.record;
        surface.acknowledgeRead(subscription, snapshot);
      } finally {
        surface.unsubscribeNode(subscription);
        await advanceUiMaintenance(owner, budget, "read-retirement");
      }
      if (!record) throw new Error("plugin-ui.read-snapshot-missing");
      const children: BuiltNode[] = [];
      for (const child of record.children) children.push(await build(child, depth + 1));
      return { key: record.key, component: ownedUiComponentToBuilt(record.component), layout: record.layout, style: record.style, activity: record.activity, disabled: record.disabled, accessibility: record.accessibility, bindings: record.bindings, menu: record.menu, children };
    };
    const value = await build(view.root, 1);
    if (!current()) throw markPluginInstanceRetiredV1(new Error("plugin-ui.read-stale"));
    if (surface.view !== view) throw new Error("plugin-ui.read-stale");
    return { hash: view.hash, value };
  };
  const faulted = new Map<string, { readonly view: OwnedUiInstanceSurface["view"] | undefined; readonly reason: string; readonly turn: boolean }>();
  const failures = new Map<string, number>();
  const ownedUiRefreshResponse = async (instanceId: number, actorId: string, request: PluginUiRefreshRequest, effects: readonly WireVariant[], turnFault?: { readonly reason: string; readonly surfaces?: readonly string[] }): Promise<PluginUiRefreshResponse> => {
    const lease = lifecycleByInstance.get(instanceId);
    const owner = uiOwnerByInstance.get(instanceId);
    const surfaces = uiSurfaceByInstance.get(instanceId);
    if (!lease || !owner || !surfaces) throw new Error("plugin-ui.native-owner-required");
    const bodies = [...(request.windows ?? []), ...(request.panels ?? [])].map((target) => ({ key: target.key, surfaceId: retainedSurfaceId(instanceId, target.key) }));
    for (const { key, surfaceId } of bodies) {
      const anew = takeSurfaceAnewV1(key);
      if (anew) admission.rejections.clear(instanceId, surfaceId);
      if (anew || faulted.get(surfaceId)?.turn) faulted.delete(surfaceId);
    }
    const mark = (surfaceId: string, reason: string, turn: boolean): void => {
      if (!faulted.has(surfaceId)) failures.set(surfaceId, (failures.get(surfaceId) ?? 0) + 1);
      faulted.set(surfaceId, { view: surfaces.get(surfaceId)?.view, reason, turn });
    };
    const markTurn = (reason: string, surfaceIds?: readonly string[]): void => {
      for (const { surfaceId } of bodies) if (surfaceIds?.includes(surfaceId) !== false) mark(surfaceId, reason, true);
    };
    if (turnFault) markTurn(turnFault.reason, turnFault.surfaces);
    const notePaint = (surfaceId: string, key: string): void => {
      const installedAtMs = uiSurfaceInstalledAtMs.get(`${instanceId}:${surfaceId}`);
      if (installedAtMs === undefined) return;
      uiSurfaceInstalledAtMs.delete(`${instanceId}:${surfaceId}`);
      hopTrace.record("patch.paint", installedAtMs, performance.now() - installedAtMs, { instanceId, surfaceId, key });
    };
    const project = async (targets: PluginUiRefreshRequest["windows"]): Promise<PluginUiRefreshSectionResponse[]> => {
      const result: PluginUiRefreshSectionResponse[] = [];
      for (const target of targets ?? []) {
        const surfaceId=retainedSurfaceId(instanceId,target.key),surface=surfaces.get(surfaceId),view=surface?.view;
        if (surface && view&&uiRefreshSectionUnchanged(target.hash, view)) {
          const response={key:target.key,hash:target.hash!};reads.issueTarget(instanceId,surfaceId,response,view);result.push(response);
          continue;
        }
        if (!surface) {
          console.error(`refreshUi dropped requested body ${JSON.stringify(target.key)}: no retained surface on instance ${instanceId}`);
          continue;
        }
        const projected = await projectOwnedUiSurface(instanceId, actorId, lease, owner, surface);
        if (projected&&view) { notePaint(surfaceId, target.key);const response={key:target.key,...projected};reads.issueTarget(instanceId,surfaceId,response,view);result.push(response); }
        else console.error(`refreshUi dropped requested body ${JSON.stringify(target.key)}: retained surface has no root on instance ${instanceId}`);
      }
      return result;
    };
    const projectSections = async (): Promise<{ [key in UiRefreshSectionKey]?: PluginUiRefreshSectionResponse }> => {
      const sections: { [key in UiRefreshSectionKey]?: PluginUiRefreshSectionResponse } = {};
      for (const section of uiRefreshSectionTargets(request)) {
        const surfaceId=retainedSurfaceId(instanceId,section.bodyKey),surface=surfaces.get(surfaceId),view=surface?.view;
        if (!surface) continue;
        const cached = request[section.key]?.hash;
        if (view&&uiRefreshSectionUnchanged(cached, view)) {
          const response={key:section.key,hash:cached!};reads.issueTarget(instanceId,surfaceId,response,view);sections[section.key]=response;
          continue;
        }
        const projected = await projectOwnedUiSurface(instanceId, actorId, lease, owner, surface);
        if (projected&&view) { notePaint(surfaceId, section.key);const response={key:section.key,hash:projected.hash,value:sectionValueFromBuiltNode(section.bodyKey,projected.value,`${actorId} instance ${instanceId}`)};reads.issueTarget(instanceId,surfaceId,response,view);sections[section.key]=response; }
      }
      return sections;
    };
    const read = (async () => ({ windows: await project(request.windows), panels: await project(request.panels), forms:await project(request.forms), ...(await projectSections()) }))();
    const inflight = uiReadsByInstance.get(instanceId) ?? new Set<Promise<unknown>>();
    inflight.add(read); uiReadsByInstance.set(instanceId, inflight);
    try {
      const projected = await read;
      let requestedEffects: ReturnType<typeof retainedUiRefreshEffects> = [];
      try {
        requestedEffects = retainedUiRefreshEffects(instanceId, effects, (frames) => turnOutcomes.push({ instanceId, frames }), (message) => {
          const fault = renderFaultOfV1(message);
          if (fault) mark(fault.surfaceId, fault.reason, false);
        });
      } catch (error) {
        if (!(error instanceof SemioFaultError)) throw error;
        markTurn(error.message);
      }
      const locale = request.viewState.locale ?? "";
      const noticed = (targets: PluginUiRefreshRequest["windows"], responses: PluginUiRefreshSectionResponse[]): PluginUiRefreshSectionResponse[] =>
        (targets ?? []).flatMap((target) => {
          const surfaceId = retainedSurfaceId(instanceId, target.key), fault = faulted.get(surfaceId);
          const rejection = admission.rejections.read(instanceId, surfaceId);
          if (rejection) {
            const { en, de } = pluginUiIntakeRejectionNoticeV1(rejection);
            const { reason } = localizedTextsV1<"reason">({ en: { reason: en }, de: { reason: de } }, locale);
            const hash = `intake-refused:${locale}:${reason}`;
            return [target.hash === hash ? { key: target.key, hash } : { key: target.key, hash, value: renderFaultNodeV1(locale, reason, target.key) }];
          }
          if (fault && surfaces.get(surfaceId)?.view !== fault.view) faulted.delete(surfaceId);
          const current = faulted.get(surfaceId);
          if (!current) {
            failures.delete(surfaceId);
            return responses.filter((response) => response.key === target.key);
          }
          const count = failures.get(surfaceId) ?? 1;
          const hash = `render-fault:${locale}:${count < 2 ? 1 : 2}:${current.reason}`;
          return [target.hash === hash ? { key: target.key, hash } : { key: target.key, hash, value: renderFaultNodeV1(locale, current.reason, target.key, count) }];
        });
      return { ...projected, windows: noticed(request.windows, projected.windows), panels: noticed(request.panels, projected.panels), requestedEffects };
    } finally {
      inflight.delete(read);
    }
  };
  return { ownedUiRefreshResponse };
}

/** 🧺️ Phase 4c of {@link loadPluginModule}: retires one instance — its UI owner behind the intake queue, then its lifecycle lease.
 * `SEMIO_RUNTIME_DIAGNOSTICS_INSTANCE_RETIREMENT=1` enables the bounded lifecycle completion witness without enabling other runtime diagnostics. */
function createUiInstanceClose(scope: PluginHandleScope, admission: ReturnType<typeof createUiPatchAdmission>,reads:ReturnType<typeof createAcknowledgedUiSurfaceLeases>) {
  const { uiRetirementByInstance, uiSurfaceByInstance, uiIntakesByInstance, uiReadsByInstance } = scope;
  const { uiGrant, serializeInstanceUiIntake, closeIntake, rejections } = admission;
  const closeUiOwner = (instanceId: number, owner: OwnedUiInstance): Promise<OwnedUiInstanceRetirement> => serializeInstanceUiIntake(instanceId, () => closeOwnedUiInstance(instanceId, owner));
  /** 🧹 Runs inside {@link serializeInstanceUiIntake}: a hot swap can never tear an instance's surfaces
   * down while one of its patches is mid-admission. */
  const closeOwnedUiInstance = async (instanceId: number, owner: OwnedUiInstance): Promise<OwnedUiInstanceRetirement> => {
    const retained = uiRetirementByInstance.get(instanceId);
    if (retained) return retained;
    for (const intake of uiIntakesByInstance.get(instanceId) ?? []) await closeIntake(instanceId, intake);
    await reads.closeInstance(instanceId);
    if ((uiReadsByInstance.get(instanceId)?.size ?? 0) !== 0) throw new Error("plugin-ui.read-retirement-pending");
    const retainedSurfaces = uiSurfaceByInstance.get(instanceId)?.size ?? 0;
    uiSurfaceByInstance.get(instanceId)?.clear();
    const ladder = createRetainedUiCloseLadderV1(retainedSurfaces);
    owner.beginClose();
    let steps = 0;
    const phaseCensus = new Map<string, number>();
    const slice = createUiIntakeSliceV1();
    for (let step = 1; !owner.terminalIsEmpty(); step += 1) {
      steps = step;
      const current = owner.closeStep(uiGrant);
      if (current.kind === "blocked" || current.kind === "rejected") throw new Error(`plugin-ui.owner-close-${current.kind}:${current.phase}`);
      phaseCensus.set(current.phase, (phaseCensus.get(current.phase) ?? 0) + 1);
      const fault = ladder.admit(current);
      if (fault) throw new Error(fault);
      if (slice.owes(step)) await yieldPluginUiContinuation();
    }
    const witness = owner.takeRetirementWitness();
    if (!witness) throw new Error("plugin-ui.retirement-witness-missing");
    rejections.forget(instanceId);
    uiRetirementByInstance.set(instanceId, witness);
    return witness;
  };
  const assertClosingTurn = (turn: WireTurnResult): void => {
    if (turn.uiPatches.length > 0 || turn.uiPatchReceipt !== undefined) throw new Error("plugin-ui.patch-after-lifecycle-close");
  };
  const retireInstanceLifecycle = async (instanceId: number, lease: ShardInstanceLifecycleLease, owner: OwnedUiInstance): Promise<void> => {
    const captured = lease.pendingReceipt;
    if (captured?.kind === "captured") {
      markInstanceLifecycleTurnV1(scope.pluginId, instanceId, 0, "captured-ack");
      const acknowledged = await submitPluginLifecycleTurn(lease, { kind: "receipt-ack", receipt: captured }, "Interactive");
      assertClosingTurn(acknowledged.turn);
    }
    markInstanceLifecycleTurnV1(scope.pluginId, instanceId, 0, "begin-close");
    lease.beginClose();
    const slice = createUiIntakeSliceV1();
    for (let step = 1; lease.progress().kind !== "complete"; step += 1) {
      if (step > PLUGIN_UI_CONTINUATION_LIMIT) throw new Error("plugin-ui.lifecycle-close-budget-exhausted");
      const receipt = lease.pendingReceipt;
      if (receipt?.kind === "accepted") {
        markInstanceLifecycleTurnV1(scope.pluginId, instanceId, step, "accepted-ack");
        const acknowledged = await submitPluginLifecycleTurn(lease, { kind: "receipt-ack", receipt }, "Interactive");
        assertClosingTurn(acknowledged.turn);
      } else if (receipt?.kind === "retired") {
        markInstanceLifecycleTurnV1(scope.pluginId, instanceId, step, "owner-close");
        const retirement = await closeUiOwner(instanceId, owner);
        markInstanceLifecycleTurnV1(scope.pluginId, instanceId, step, "retired-ack");
        const acknowledged = await submitPluginLifecycleTurn(lease, { kind: "receipt-ack", receipt, retirement }, "Interactive");
        assertClosingTurn(acknowledged.turn);
      } else {
        const progress = lease.progress();
        if (progress.kind === "blocked") throw new Error(`plugin-ui.lifecycle-close-blocked:${progress.failure ?? "unknown"}`);
        markInstanceLifecycleTurnV1(scope.pluginId, instanceId, step, progress.kind === "closing" ? "close" : "poll");
        const current = progress.kind === "closing"
          ? await submitPluginLifecycleTurn(lease, { kind: "close" }, "Interactive")
          : await submitPluginLifecycleTurn(lease, { kind: "poll" }, "Interactive");
        assertClosingTurn(current.turn);
      }
      if (slice.owes(step)) await yieldPluginUiContinuation();
    }
    markInstanceLifecycleTurnV1(scope.pluginId, instanceId, 0, "dispose");
    lease.dispose();
    markRetirementV1("semio.instance.lifecycle.retired", scope.pluginId, instanceId);
  };
  return { retireInstanceLifecycle };
}
//#endregion 🔖️plugin-runtime

/** 🧺️ Phase 4 of {@link loadPluginModule}: retained-UI patch intake, projection and close — every path that accepts,
 * reads or retires an instance's retained surfaces. */
export function createRetainedUiIntake(scope: PluginHandleScope, instances: ReturnType<typeof createInstanceTable>) {
  const reads=createAcknowledgedUiSurfaceLeases(scope,UI_INTAKE_GRANT,yieldPluginUiContinuation,run=>{hostContinuations.schedule(run,0);});
  const admission = createUiPatchAdmission(scope, instances,reads);
  const { ownedUiRefreshResponse } = createUiSurfaceProjection(scope, admission,reads);
  const { retireInstanceLifecycle } = createUiInstanceClose(scope, admission,reads);
  return { acceptUiPatches: admission.acceptUiPatches, explainUiIntakeFailure: admission.rejections.explain, ownedUiRefreshResponse, retireInstanceLifecycle,acquireOwnedUiSurface:reads.acquireOwnedUiSurface,beginOwnedUiSurfaceClose:reads.beginClose };
}
