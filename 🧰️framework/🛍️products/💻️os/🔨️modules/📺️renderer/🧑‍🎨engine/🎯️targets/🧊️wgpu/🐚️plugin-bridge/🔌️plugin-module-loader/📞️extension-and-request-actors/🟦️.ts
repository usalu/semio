import { InvocationCancellationScope, SharedRequestActivation, isCapturedRequest, trustCapturedRequest } from "../../../../../🧵️request-activation/🟦️.ts";
import { createWgpuRequestTimers, registerWgpuActorTimers } from "../../⏱️timers/🟦️.ts";
import { offerWgpuLinkedRead } from "../../🔗️linked-read/🟦️.ts";
/** 📞️ The extension completion capture, the request actor and the extension invoke and dispatch paths.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | loadPluginModule}: each function builds one group of the handle's closure state and helpers and returns them for the later groups. */
import { type Effect, GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES, GUEST_HOST_ANSWER_CEILING_BYTES, guestAnswerPages, type InvocationResponse, SemioFaultError } from "@semio-tech/framework";
import { decodeFaultFromWire } from "@semio-tech/framework/app-channel";
import { decodePackValue, encodeFaultPack } from "@semio-tech/framework/packs";
import { WGPU_TYPED_OPERATION_SETTLE_LIMIT, type WgpuPluginExtensionCompletion, type WgpuPluginHandle, type WgpuPluginInvokeContext, WgpuTypedOperationDrive } from "../../🧾️typed-operations-and-handle/🟦️.ts";
import { admitSpawnedJob, loadedWgpuHandles, pendingTurnEffects, shellFrameAnswersACaller, wgpuHostEffect } from "../../🎛️contributions-and-effects/🟦️.ts";
import { actorTurnChains, extensionRequestActivationReason, getShardClient, serializeWgpuActorCall, submitTurn } from "../../🧵️shard-and-actor-calls/🟦️.ts";
import { yieldWgpuUi } from "../../🍽️ui-intake-and-route/🟦️.ts";
import { wgpuDocumentEffectHandoffs } from "../../📥️operation-document-load/🟦️.ts";
import { EXTENSION_NOTIFICATION_REQUEST, EXTENSION_SESSION_CAPABILITIES, extensionSession, hostExtensionSessions, stampExtensionSession } from "../../../../../../../../../../🔨️modules/🎠️kernel/🔀️extension-routing/🟦️.ts";
import { createRetiredRequests, retiredResponsesOnly } from "../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/📥️inbound-request/retired.ts";
import { driveInboundRequest, INBOUND_REQUEST_TURN_BUDGET } from "../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/📥️inbound-request/🟦️.ts";
import { shellFrameBytes, wireTurnStatusTag, type WireVariant } from "../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";
import { type ShardEventEnvelope } from "@semio-tech/framework-actor/shard-client/wire";
import type { acquirePluginDescriptor, createInstanceBookkeeping } from "../🪪️descriptor-and-instance-state/🟦️.ts";
import type { createTurnDrivers } from "../🖼️render-and-turn-drivers/🟦️.ts";

/** 🧩️ Builds the empty invocation and the extension completion capture. */
export function createExtensionCompletion({ requireActorId, requireUiRoute, executeFor, drainSpawnedJobs, turnOutcomes, drainTypedOperations }: Pick<ReturnType<typeof createInstanceBookkeeping>, "requireActorId" | "requireUiRoute" | "executeFor"> & Pick<ReturnType<typeof createTurnDrivers>, "drainSpawnedJobs" | "turnOutcomes" | "drainTypedOperations">) {
  const emptyInvocation = (requestedEffects: readonly Effect[] = []): InvocationResponse => ({
    output: null,
    mutations: [],
    inverseGroup: { invocationId: "", mutations: [], inverseMutations: [] },
    diagnostics: [],
    requestedEffects: [...requestedEffects],
    events: [],
  });
  const captureExtensionCompletion = (instanceId: number, req: bigint): WgpuPluginExtensionCompletion => {
    if (typeof req !== "bigint" || req <= 0n || req > 0xffffffffffffffffn) throw new Error("extension.request-id-invalid");
    const actorId = requireActorId(instanceId);
    let submitted = false;
    const assertActive = (): void => { requireActorId(instanceId); };
    const complete = async (outcome: { readonly ok: Uint8Array } | { readonly fault: Uint8Array }): Promise<InvocationResponse> => {
      assertActive();
      if (submitted) throw new Error("extension.completion-already-submitted");
      submitted = true;
      const answer = "ok" in outcome ? outcome.ok : outcome.fault;
      if (answer.byteLength > GUEST_HOST_ANSWER_CEILING_BYTES) {
        throw new SemioFaultError({
          origin: "os", code: "extension.answer-too-large", severity: "error",
          message: `extension answer of ${answer.byteLength} B for request ${req} exceeds the ${GUEST_HOST_ANSWER_CEILING_BYTES}-byte host-answer ceiling`,
          scope: { instanceId: String(instanceId) }, retryable: false,
        });
      }
      const { prologue, terminal } = guestAnswerPages(answer);
      const events: ShardEventEnvelope[] = [
        ...prologue.map((page) => ({ kind: "http-chunk" as const, payload: { req, params: { bytes: Array.from(page), done: false } } })),
        { kind: "completed" as const, payload: { req, outcome: "ok" in outcome ? { tag: "ok", val: Array.from(terminal) } : { tag: "fault", val: Array.from(terminal) } } },
      ];
      const pairs = (pendingTurnEffects.get(instanceId) ?? []).map((wire) => ({ wire, friendly: wgpuHostEffect(wire) }));
      const carried = pairs.flatMap(({ friendly }) => friendly === null ? [] : [friendly]);
      const handoff = wgpuDocumentEffectHandoffs.hold(instanceId, carried);
      pendingTurnEffects.delete(instanceId);
      let delivered = false;
      try {
      const drive = new WgpuTypedOperationDrive(instanceId);
      const frames: Uint8Array[] = [];
      const leftoverWire: WireVariant[] = [];
      const settled = await serializeWgpuActorCall(actorId, async () => {
        assertActive();
        const route = requireUiRoute(instanceId);
        const execute = executeFor(actorId);
        const turn = await submitTurn(actorId, events);
        const accepted = [turn, ...await route.accept(turn, execute)];
        drive.observe(accepted);
        for (let settle = 0; drive.owesASettle(accepted.at(-1)) && settle < WGPU_TYPED_OPERATION_SETTLE_LIMIT; settle += 1) {
          const next = await submitTurn(actorId, drive.takeAcknowledgements());
          const more = [next, ...await route.accept(next, execute)];
          accepted.push(...more);
          drive.observe(more);
          if (!drive.progressed(more)) break;
          await yieldWgpuUi();
        }
        for (const effect of drive.hostEffects(accepted)) {
          if (offerWgpuLinkedRead(instanceId, effect) || admitSpawnedJob(instanceId, effect)) continue;
          const frame = shellFrameBytes(effect, instanceId);
          if (frame && shellFrameAnswersACaller(frame)) frames.push(frame);
          else leftoverWire.push(effect);
        }
        const jobDrain = await drainSpawnedJobs(instanceId, actorId);
        frames.push(...jobDrain.frames);
        if (jobDrain.last) accepted.push(jobDrain.last);
        return accepted;
      });
      drive.report(`completion req=${req}`);
      if (frames.length > 0) turnOutcomes.push({ instanceId, frames });
      if (drive.owesASettle(settled.at(-1))) void drainTypedOperations(instanceId, drive.takeAcknowledgements());
      const kept = handoff.take();
      delivered = true;
      return emptyInvocation([...kept, ...leftoverWire.map((effect) => wgpuHostEffect(effect)).filter((effect): effect is Effect => effect !== null)]);
      } finally {
        if (!delivered) {
          const kept = new Set(handoff.take());
          const restored = pairs.filter(({ friendly }) => friendly === null || kept.has(friendly)).map(({ wire }) => wire);
          if (!handoff.retired() && restored.length) pendingTurnEffects.set(instanceId, [...restored, ...(pendingTurnEffects.get(instanceId) ?? [])]);
        }
      }
    };
    return Object.freeze({ instanceId, req, assertActive, complete });
  };
  return { captureExtensionCompletion, emptyInvocation };
}

/** 📮️ Builds the lazily activated request actor and the extension invoke and dispatch functions. */
export function createRequestActor({ state, pluginId, requestActorId, registry, captureExtensionCompletion }: Pick<ReturnType<typeof createInstanceBookkeeping>, "state"> & { readonly pluginId: string; readonly requestActorId: string } & Pick<Awaited<ReturnType<typeof acquirePluginDescriptor>>, "registry"> & Pick<ReturnType<typeof createExtensionCompletion>, "captureExtensionCompletion">) {
  /** 📥️ See {@link WgpuPluginHandle.invoke}. One request actor per handle, activated lazily and
   * retired with it — an extension program declares no app, so it never gets a `createApp` instance
   * and `Event::Request` needs none. The actor activates `on-extension-request:<capability>` with the
   * capability whose request pulled it up — the declared extension point, not the host's `manual`. */
  let requestOwner: { actorId: string; activation: ReturnType<ReturnType<typeof getShardClient>["captureActorActivation"]>; timers: ReturnType<typeof createWgpuRequestTimers>; retired: ReturnType<typeof createRetiredRequests>; release: () => void } | undefined;
  let requestFailure: unknown;
  const invocationClaims = new InvocationCancellationScope<number>();
  let retiring = false;
  let retirement: Promise<void> | null = null;
  const shared = new SharedRequestActivation<string, string>(async (capability, mode) => {
      const actorId = requestActorId;
      await registry.activate(pluginId, actorId, extensionRequestActivationReason(capability), null, mode);
      try {
        const activation = getShardClient().captureActorActivation(actorId);
        const retired = createRetiredRequests();
        const live = () => { if (state.disposing || retiring) return false; try { activation.assertActive(); return true; } catch { return false; } };
        const timers = createWgpuRequestTimers(live, work => serializeWgpuActorCall(actorId, work), async id => {
          for (let turn = 0; turn < INBOUND_REQUEST_TURN_BUDGET; turn += 1) {
            activation.assertActive();
            const result = await submitTurn(actorId, turn === 0 ? [{ kind: "timer", payload: { id } }] : [], undefined, activation);
            if (!retiredResponsesOnly(result.effects.filter(effect => effect.tag !== "set-timer"), retired) || result.uiPatches.length || result.presence?.length || result.lifecycleReceipt || result.uiPatchReceipt || (result.commandIngress && result.commandIngress.tag !== "idle") || (result.coldPairIngress && result.coldPairIngress.kind !== "idle")) throw new Error("wgpu-extension.idle-timer-unrouted-effect");
            if (wireTurnStatusTag(result.status) !== "more-work") return;
          }
          throw new Error("wgpu-extension.idle-timer-turn-limit");
        }, error => { if (requestFailure === undefined) { requestFailure = error; console.error(`wgpu-extension timer failed for ${pluginId}`, error); } });
        const release = registerWgpuActorTimers(actorId, timers.owner);
        requestOwner = { actorId, activation, timers, retired, release };
        return actorId;
      } catch (error) { registry.cancel(actorId); throw error; }
  }, () => {
    registry.cancel(requestActorId);
    if (requestOwner?.actorId === requestActorId) { requestOwner.release(); requestOwner = undefined; actorTurnChains.delete(requestActorId); }
  });
  const ensureRequestActor = (capability: string, signal?: AbortSignal): Promise<string> => {
    if (state.disposing || retiring) return Promise.reject(new Error("wgpu-plugin-handle.closed"));
    return shared.ensure(signal, capability, isCapturedRequest(signal) ? "deferred" : "normal");
  };
  const retireRequestActor = (): Promise<void> => {
    if (retirement) return retirement;
    retiring = true;
    const attempt = shared.retire().then(actorId => {
      if (actorId) {
        registry.cancel(actorId);
        if (requestOwner?.actorId === actorId) { requestOwner.release(); requestOwner = undefined; }
        actorTurnChains.delete(actorId);
      }
    });
    retirement = attempt.catch(error => { retirement = null; throw error; });
    return retirement;
  };
  const invoke = async (capability: string, request: Uint8Array | string, context?: WgpuPluginInvokeContext): Promise<Uint8Array> => {
    if (typeof capability !== "string" || capability.length === 0) throw new Error("extension.capability-required");
    const refuse = (code: string, message: string): SemioFaultError =>
      new SemioFaultError({ origin: "os", code, severity: "error", message, scope: { pluginId }, retryable: false });
    if (context?.signal?.aborted) throw refuse("extension.request-cancelled", "Extension request cancelled before guest activation");
    const payload = typeof request === "string" ? new TextEncoder().encode(request) : request;
    if (payload.byteLength > GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES) throw refuse("extension.request-too-large", `${capability} request of ${payload.byteLength} B for ${pluginId} exceeds the ${GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES}-byte contiguous guest-request ceiling`);
    let actorId: string;
    try { actorId = await ensureRequestActor(capability, context?.signal); }
    catch (error) { if (context?.signal?.aborted) throw refuse("extension.request-cancelled", "Extension request cancelled before guest activation"); throw error; }
    if (context?.signal?.aborted) throw refuse("extension.request-cancelled", "Extension request cancelled before guest activation");
    if (requestFailure !== undefined) throw requestFailure;
    const owner = requestOwner;
    if (!owner || owner.actorId !== actorId) throw Error("wgpu-extension.request-owner-missing");
    const { activation } = owner;
    state.inboundRequestSeq += 1n;
    const req = state.inboundRequestSeq;
    const answer = await owner.timers.run(async timerPorts => {
      let submitted = false;
      try { return await driveInboundRequest({
      ...timerPorts,
      req,
      capability,
      payload,
      originInstanceId: context?.originInstanceId ?? 0,
      signal: context?.signal,
      onProgress: context?.onProgress,
      submit: async (events) => { activation.assertActive(); const result = await submitTurn(actorId, events as readonly ShardEventEnvelope[], undefined, activation); if (events.some(event => event.kind === "request")) submitted = true; return result; },
      }); } finally { if (submitted) owner.retired.retire(req); }
    });
    activation.assertActive();
    if (answer.status === "cancelled") throw refuse("extension.request-cancelled", `extension request ${req} to ${pluginId} was cancelled after ${answer.turns} turn(s)`);
    if (answer.status === "unanswered") throw refuse("extension.request-unanswered", `extension ${pluginId} did not answer ${capability} after ${answer.turns} turns`);
    if ("fault" in answer.result) {
      const fault = decodeFaultFromWire(Array.from(answer.result.fault), decodePackValue);
      throw fault ? new SemioFaultError(fault) : refuse("extension.answer-not-a-fault", `extension ${pluginId} refused ${capability} with ${answer.result.fault.byteLength} undecodable bytes`);
    }
    if (answer.result.ok.byteLength > GUEST_HOST_ANSWER_CEILING_BYTES) throw refuse("extension.answer-too-large", `extension answer of ${answer.result.ok.byteLength} B exceeds the ${GUEST_HOST_ANSWER_CEILING_BYTES}-byte host-answer ceiling`);
    return answer.result.ok;
  };
  const dispatchInvokeExtension = async (instanceId: number, extensionId: string, capability: string, requestJson: string, req: bigint): Promise<InvocationResponse> => {
    const session = extensionSession(pluginId, instanceId);
    if (req === EXTENSION_NOTIFICATION_REQUEST) {
      await hostExtensionSessions.notify(session, extensionId, capability, requestJson);
      return { output: null, mutations: [], inverseGroup: { invocationId: "", mutations: [], inverseMutations: [] }, diagnostics: [], requestedEffects: [], events: [] };
    }
    const completion = captureExtensionCompletion(instanceId, req);
    const claim = invocationClaims.begin(instanceId);
    const releaseTrust = trustCapturedRequest(claim.signal);
    let outcome: { readonly ok: Uint8Array } | { readonly fault: Uint8Array };
    try {
      const extension = loadedWgpuHandles.get(extensionId) as WgpuPluginHandle | undefined;
      if (typeof extension?.invoke !== "function") throw new SemioFaultError({
        origin: "os", code: "extension.invoke-unavailable", severity: "error",
        message: "extension.invoke-unavailable",
        scope: { pluginId: extensionId, instanceId: String(instanceId) }, retryable: false,
      });
      const deliver = extension.invoke;
      if (EXTENSION_SESSION_CAPABILITIES.includes(capability)) {
        hostExtensionSessions.note(session, extensionId, (name, request) => deliver.call(extension, name, request, { originInstanceId: instanceId }));
      }
      const raw = await extension.invoke(capability, stampExtensionSession(capability, requestJson, session), { originInstanceId: instanceId, signal: claim.signal });
      completion.assertActive();
      outcome = { ok: raw };
    } catch (error) {
      completion.assertActive();
      const fault = error instanceof SemioFaultError ? error.fault : {
        origin: "os", code: "extension.invoke-failed", severity: "error",
        message: error instanceof Error ? error.message : String(error),
        scope: { pluginId: extensionId, instanceId: String(instanceId) }, retryable: false,
      };
      outcome = { fault: encodeFaultPack(fault) };
    } finally { releaseTrust(); claim.finish(); }
    return completion.complete(outcome);
  };
  return { invoke, dispatchInvokeExtension, retireRequestActor, retireInvocations: (instanceId: number) => invocationClaims.abort(instanceId) };
}
