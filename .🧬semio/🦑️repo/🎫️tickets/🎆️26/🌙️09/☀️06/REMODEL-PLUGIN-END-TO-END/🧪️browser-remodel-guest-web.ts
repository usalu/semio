import { photoHistoryWitness } from "./photo-history-witness.ts";
import { photoTerminalEvidence } from "./photo-terminal-matcher.ts";
import { runMediaFramesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎞️media-import/🟦️.ts";
import { decodeWirePatchOps } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🪝️wire-codec/🟦️.ts";
import { applyUiPatchToRetained } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🪟️retained-ui-patch/🟦️.ts";
import { packedTextLeaf } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧳️packed-text/🟦️.ts";
import { rendererOriginalWorkStock } from "../../../../../../../🧰️framework/🔨️modules/🖼️canvas/🧵️renderer-work/🟦️.ts";
import { encodePackValue, decodePackValue, decodeInvocationResultPacks, viewContextWireValue } from "../../../../../../../🧰️framework/🔨️modules/🎁️packs/🟦️.ts";
import { actorInstanceLifetimeEquals, decodeActorInstanceLifecycle } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🚪️lifetime/🟦️.ts";
import { decodeActorUiPatchReceipt } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🚪️lifetime/🩹️patch/🟦️.ts";
import { DEFAULT_SHARD_BUDGET } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🧵️shard-runtime/🟦️.ts";
import { wireSpawnJob } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🟦️.ts";
import { spawnedJobCompletedEvent, wireJobStep } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🧵️spawned-job/🟦️.ts";
import { SPAWNED_JOB_FUEL, SPAWNED_JOB_DEADLINE_MS } from "../../../../../../../🧰️framework/🔨️modules/🎠️kernel/⚡️effect/🛠️spawned-job/🟦️.ts";
import { continueOpeningTurns } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🚚️more-work-drive/🟦️.ts";
import { createShardCommandIngressPages, type ShardCommandIngressPage } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/📜️wire/🟦️.ts";
import { coerceWireBytes, shellFrameBytes, typedOperationAcknowledgements, typedOperationResult, TYPED_OPERATION_LANE_TERMINAL, TYPED_OPERATION_LANE_FAULT, type TypedOperationAckEvent, type TypedOperationToken } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";
import { DocumentArchiveLoadHost } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🗃️archive-load-host/🟦️.ts";
import { encodeAppCommand } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🎛️command-codec/🟦️.ts";
import { decodeAppFrame } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🎞️frame-codec/🟦️.ts";
import { appChannelReplySequence } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts";
import { windowViewContext } from "../../../../../../../🧰️framework/🔨️modules/🛂️manifest/👁️view-state-and-public-invocation/🟦️.ts";
import { hostEffectInvocationV1 } from "../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🔁️host-effects-choices-and-fault-notices/🟦️.ts";
import { importPayloadChunks, importChunkArguments, importChunkWithIntegerCarriers } from "../../../../../../../🧰️framework/🔨️modules/🎠️kernel/🗄️file-open-import/🟦️.ts";
import { packUInt } from "../../../../../../../🧰️framework/🔨️modules/🎁️packs/🟦️.ts";

export async function run(frameData?: string, editorMode?: "editor" | "editor-close" | "editor-close-empty" | "picker" | "read" | "negative" | "examples" | "orbit-run" | "orbit-finalize" | "jpeg" | "avi-fallback" | "avi-stream" | "three-photos", closeVariant?: "one-surface" | "import-only", traceClock = false, bridgePath = "./module/probe-bridge.mjs", aviFile?: File, aviWitnessPayload?: string, aviBarrier = false, aviPair?: "normal" | "reverse", aviTerminal = false, photoInputs?: readonly { name: string; dataUrl: string }[], photoBarrier = false) {
  const turns: object[] = [];
  const frames: ReturnType<typeof decodeAppFrame>[] = [];
  const pendingTypedAcks: { event: TypedOperationAckEvent; token: TypedOperationToken }[] = [];
  const typedAcks: TypedOperationToken[] = [];
  const typedPages: { token: TypedOperationToken; lane: number; bytes?: number }[] = [];
  const finalizeMode = editorMode === "orbit-finalize";
  const orbitMode = editorMode === "orbit-run" || finalizeMode;
  const examplesMode = editorMode === "examples" || orbitMode;
  const aviStreaming = editorMode === "avi-stream";
  const aviMode = editorMode === "avi-fallback" || aviStreaming;
  const photoMode = editorMode === "three-photos";
  const compactMode = examplesMode || aviMode || photoMode;
  const mediaRequests: { req?: unknown; params?: { frameAction?: string; doneAction?: string; fallbackAction?: string; sampleStride?: number; maxFrames?: number; maxLongEdgePx?: number; fpsHint?: number; args?: Record<string, unknown> } }[] = [];
  let aviPolls = 0;
  let finalizeDrivePolls = 0;
  const aviPayloads = new Map<number, string>();
  const aviDelivered: { actionId: string; frameIndex: number | null; payloadLength: number; sequence: number; replyTurns: number; reply?: object[]; terminalTurns?: number; terminalGeneration?: string }[] = [];
  const aviFrameProgress: [number, number][] = [];
  const jobRows: { job: bigint; kind: string; placement: string; steps: number; progressPages: number; progressBytes: number; status: string }[] = [];
  const pendingJobEvents: object[] = [];
  const pendingPanelAcks: object[] = [];
  const panelSurfaceId = "orbit-run-panel";
  let panelActive = false;
  let panelState: ReturnType<typeof applyUiPatchToRetained>["surface"] = null;
  const orbitCheckpoints: { elapsedMs: number; polls: number; runId: string | null; status: string | null; actorStatus: string | null; nativeSteps: number[]; evidence: string[] }[] = [];
  const exampleLoads: { docPack: Uint8Array; spr: Uint8Array }[] = [];
  let finalizeEvidence: Record<string, unknown> | null = null;
  let phase = "bootstrap";
  const progress = (value: string) => {
    phase = value;
    console.debug("[DEBUG] Guest probe " + value);
  };
  let receipts = 0;
  let orbitDrivePolls = 0;
  let previousClockUs = 0;
  const closeClockGaps: { turn: number; phase: string; deltaUs: number }[] = [];
  const operationClock = () => {
    const nowUs = Math.floor(performance.now() * 1000);
    if (traceClock && phase.startsWith("normal-")) {
      const deltaUs = nowUs - previousClockUs;
      if (previousClockUs && deltaUs >= 2_000) {
        closeClockGaps.push({ turn: turns.length, phase, deltaUs });
        if (closeClockGaps.length > 64) closeClockGaps.shift();
      }
      previousClockUs = nowUs;
    }
    return BigInt(nowUs);
  };
  const bigint = (_key: string, value: unknown) => typeof value === "bigint" ? value.toString() : value;
  try {
    progress("bootstrap");
    const owner = rendererOriginalWorkStock();
    const admission = await owner.admit();
    const role = editorMode ? "editor" : "viewer";
    const returns: Promise<unknown>[] = [];
    const holds: unknown[] = [];
    progress("instantiate");
    const { createActorApi } = await import(new URL(bridgePath, import.meta.url).href);
    const guest = await createActorApi("remodel-isolated-" + role, 1n, admission, operationClock, {
      succeed: () => owner.succeed(admission),
      receipt(value: Parameters<typeof owner.receive>[1]) {
        receipts++;
        returns.push(owner.receive(admission, value));
      },
      hold(value: Parameters<typeof owner.hold>[1]) {
        holds.push(value);
        returns.push(owner.hold(admission, value));
      },
    }, async (url: string) => WebAssembly.compileStreaming(fetch(url)));
    const poll = async (label: string, event?: object, commandPage?: ShardCommandIngressPage) => {
      if (event || commandPage) {
        let drained = 0;
        while (pendingTypedAcks.length || pendingJobEvents.length || pendingPanelAcks.length) {
          if (++drained > 1024) throw Error("Queued actor event acknowledgements did not settle before " + label);
          await poll(label + "-queued-event");
        }
      }
      progress(label);
      const started = performance.now();
      let result;
      const patchAcks = event ? [] : pendingPanelAcks.splice(0, 1);
      const delivered = event || patchAcks.length ? [] : pendingTypedAcks.splice(0, 1);
      const completedJobs = event || patchAcks.length || delivered.length ? [] : pendingJobEvents.splice(0, 1);
      try { result = await guest.poll([...patchAcks, ...delivered.map((ack) => ack.event), ...completedJobs, ...(event ? [event] : [])], commandPage, undefined, DEFAULT_SHARD_BUDGET); }
      finally { await Promise.all(returns.splice(0)); }
      if (holds.length) throw Error("Guest held original work");
      typedAcks.push(...delivered.map((ack) => ack.token));
      if (panelActive) {
        const patches = result.uiPatches.filter((patch: { surface: { instance: number; surface: string } }) => patch.surface.instance === 1 && patch.surface.surface === panelSurfaceId);
        if (patches.length) {
          const receipt = decodeActorUiPatchReceipt(result.uiPatchReceipt);
          if (!actorInstanceLifetimeEquals(captured.lifetime, receipt.lifetime)) throw Error("Run-panel patch belongs to a different guest lifetime");
          for (const patch of patches) {
            const applied = applyUiPatchToRetained(panelState, { surface: panelSurfaceId, baseRevision: patch.baseRevision, revision: patch.revision, ops: decodeWirePatchOps(patch.ops) });
            if (applied.desynced || !applied.surface) throw Error("Run-panel patch cursor desynchronized at revision " + String(patch.revision));
            panelState = applied.surface;
            pendingPanelAcks.push({ kind: "patch-ack", payload: { receipt, surface: patch.surface, revision: patch.revision } });
          }
        }
      }
      for (const effect of result.effects) {
        if (examplesMode && (effect.tag === "load-document" || effect.tag === "load-operation-document")) {
          const value = effect.val as { docPack: unknown; spr: unknown };
          exampleLoads.push({ docPack: coerceWireBytes(value.docPack), spr: coerceWireBytes(value.spr) });
        }
        if (compactMode) {
          const payload = shellFrameBytes(effect, 1);
          if (payload) {
            const frame = decodeAppFrame(payload);
            if ("Error" in frame) throw Error("Guest returned an AppChannel error: " + JSON.stringify(frame, bigint));
            frames.push(frame);
          }
        }
        if (aviMode && effect.tag === "request-media-frames") mediaRequests.push(effect.val);
        if ((orbitMode || aviMode) && effect.tag === "spawn-job") {
          const spawn = wireSpawnJob(effect).spawnJob;
          if (!jobRows.some((row) => row.job === spawn.job)) {
            await guest.startJob(spawn.job, spawn.kind, spawn.input);
            await Promise.all(returns.splice(0));
            jobRows.push({ job: spawn.job, kind: spawn.kind, placement: spawn.placement, steps: 0, progressPages: 0, progressBytes: 0, status: "running" });
          }
        }
        const page = typedOperationResult(effect);
        if (page) { if (aviTerminal || finalizeMode || photoMode) typedPages.push({ token: page.token, lane: page.lane, bytes: page.payload.length }); for (const acknowledgement of typedOperationAcknowledgements({ effects: [effect] })) pendingTypedAcks.push({ event: acknowledgement, token: page.token }); }
        else if (photoMode && !shellFrameBytes(effect, 1)) throw Error("three-photo probe cannot dispatch host effect " + effect.tag);
      }
      if ((!orbitMode || label !== "orbit-run-drive" || (++orbitDrivePolls % 64 === 0)) && (label !== "orbit-finalize-drive" || (++finalizeDrivePolls % 64 === 0)) && (!aviMode || !label.startsWith("avi-") || (++aviPolls % 64 === 0))) turns.push({
        typedAcks: delivered.map((ack) => ack.token),
        label, ms: Math.round(performance.now() - started), lifecycleBytes: result.lifecycleReceipt?.length ?? 0,
        patchReceiptBytes: result.uiPatchReceipt?.length ?? 0, patchCount: result.uiPatches.length,
        effects: compactMode ? result.effects.map((effect) => ({ tag: effect.tag })) : result.effects, status: result.status, nextWake: result.nextWake, workUnits: result.retainedReceipt.workUnitsSpent, spent: result.retainedReceipt.spent, commandIngress: result.commandIngress.tag,
      });
      if (orbitMode || aviMode) {
        for (const job of jobRows.filter((row) => row.status === "running")) {
          let raw;
          try { raw = await guest.stepJob(job.job, { fuel: SPAWNED_JOB_FUEL, deadlineMs: SPAWNED_JOB_DEADLINE_MS }); }
          finally { await Promise.all(returns.splice(0)); }
          job.steps++;
          if (raw.progress?.length) { job.progressPages++; job.progressBytes += raw.progress.length; }
          const step = wireJobStep(raw);
          if (step.status !== "running") {
            job.status = step.status;
            const completion = step.status === "done" ? { steps: job.steps, outcome: { ok: step.value } } : { steps: job.steps, outcome: { fault: step.value } };
            pendingJobEvents.push(spawnedJobCompletedEvent(job.job, completion));
          }
        }
      }
      return result;
    };
    const instance = 1;
    const appId = "s.remodel.remodeling@1/*#" + role;
    let result = await poll(role + "-open", {
      kind: "instance-open",
      payload: { purpose: { tag: "ordinary" }, instance, activationGeneration: 1n, requestSequence: 1, appId, actor: "local", config: [], assets: [], capabilities: [], quotas: Array.from(encodePackValue({})) },
    });
    result = await continueOpeningTurns(result, () => !result.lifecycleReceipt, () => poll(role + "-open-continuation"));
    const captured = decodeActorInstanceLifecycle(result.lifecycleReceipt);
    if (captured.kind !== "captured" || captured.lifetime.instanceId !== instance || captured.requestSequence !== 1) throw Error("Expected exact instance capture receipt");
    await poll(role + "-capture-ack", { kind: "instance-lifecycle-ack", payload: { kind: "ack", receipt: captured } });
    const renderSurface = async (label: string, surfaceId: string, bodyKey: string, viewState: unknown) => {
      const surface = { instance, surface: surfaceId };
      let result = await poll(label + "-visible", { kind: "surface-visible", payload: { surface, bodyKey, viewState: encodePackValue(viewState) } });
      for (let attempt = 0; !result.uiPatches.length && result.status?.tag === "more-work" && attempt < 256; attempt++) result = await poll(label + "-continuation");
      const patchReceipt = decodeActorUiPatchReceipt(result.uiPatchReceipt);
      if (!actorInstanceLifetimeEquals(captured.lifetime, patchReceipt.lifetime)) throw Error("Patch belongs to a different guest lifetime");
      const patch = result.uiPatches.find((item: { surface: typeof surface }) => item.surface.instance === instance && item.surface.surface === surface.surface);
      if (!patch) throw Error("Missing actual surface patch");
      const nodes = patch.ops.filter((operation: { tag: string }) => operation.tag === "upsert").map((operation: { val: { node: Uint8Array } }) => decodePackValue(operation.val.node));
      let follow = await poll(label + "-patch-ack", { kind: "patch-ack", payload: { surface, revision: patch.revision, receipt: patchReceipt } });
      const settlement: { turns: number; status: string | null; additionalPatches: number; exhausted: boolean } = { turns: 0, status: follow.status?.tag ?? null, additionalPatches: 0, exhausted: false };
      if (editorMode === "jpeg") {
        const pending = [follow];
        for (let attempt = 0; attempt < 256 && pending.length; attempt++) {
          const current = pending.shift()!;
          settlement.status = current.status?.tag ?? null;
          if (current.uiPatches.length) {
            const receipt = decodeActorUiPatchReceipt(current.uiPatchReceipt);
            if (!actorInstanceLifetimeEquals(captured.lifetime, receipt.lifetime)) throw Error("Additional patch belongs to a different guest lifetime");
            for (const extra of current.uiPatches) {
              if (extra.surface.instance === instance && extra.surface.surface === surface.surface) nodes.push(...extra.ops.filter((operation: { tag: string }) => operation.tag === "upsert").map((operation: { val: { node: Uint8Array } }) => decodePackValue(operation.val.node)));
              settlement.additionalPatches++;
              pending.push(await poll(label + "-additional-patch-ack", { kind: "patch-ack", payload: { surface: extra.surface, revision: extra.revision, receipt } }));
            }
          } else if (current.status?.tag === "more-work") pending.push(await poll(label + "-settle"));
          settlement.turns++;
          if (attempt === 255 && pending.length) settlement.exhausted = true;
        }
      }
      return { patchReceipt, patch, nodes, settlement };
    };
    if (editorMode) {
      let seq = 0;
      let orbitRunDeadline = Infinity;
      const command = async (label: string, make: (seq: number) => Parameters<typeof encodeAppCommand>[0]) => {
        seq++;
        const bytes = encodeAppCommand(make(seq));
        const pages = createShardCommandIngressPages({ owner: BigInt(instance), generation: 1n, commandIndex: 0, commandCount: 1, instance, seq: BigInt(seq), command: bytes });
        const accept = (turn: Awaited<ReturnType<typeof poll>>) => {
          for (const effect of turn.effects) {
            const payload = shellFrameBytes(effect, instance);
            if (payload) {
              const frame = decodeAppFrame(payload);
              if ("Error" in frame) throw Error("Guest returned an AppChannel error: " + JSON.stringify(frame, bigint));
              if (!compactMode) frames.push(frame);
            }
          }
          if (turn.commandIngress.tag === "fault") throw Error("Guest command ingress fault: " + JSON.stringify(turn.commandIngress, bigint));
          return turn.commandIngress.tag;
        };
        let status = "";
        for (const page of pages) status = accept(await poll(label + "-page", undefined, page));
        for (let attempt = 0; status !== "command-complete" && attempt < 8192; attempt++) {
          if (label === "orbit-run-start" && performance.now() >= orbitRunDeadline) throw Error("Orbit run command remains pending at the diagnostic deadline");
          status = accept(await poll(label + "-continuation"));
        }
        if (status !== "command-complete") throw Error("Guest command ingress did not complete");
        return seq;
      };
      if (editorMode === "read") {
        const readSeq = await command("editor-read-identity", (seq) => ({ ReadDocumentIdentity: { seq: BigInt(seq) } }));
        const identity = frames.find((frame) => "DocumentIdentity" in frame && frame.DocumentIdentity.in_reply_to === BigInt(readSeq));
        if (!identity) throw Error("Guest emitted no editor identity response");
        return JSON.parse(JSON.stringify({ ok: true, appId, captured, receipts, turns, frames, identity }, bigint));
      }
      if (examplesMode) {
        const windowId = "remodeling-frames";
        const windowInstances = ["remodeling-main", windowId].map((id) => ({ id, windowKindId: id }));
        const viewState = viewContextWireValue(windowViewContext({ locale: "en", terminology: "native", activeModeId: "model", focusedWindowId: windowId, windowInstances }, windowId));
        const results: object[] = [];
        let orbitBaseline: { pack: readonly number[]; spr: readonly number[]; ops: string } | undefined;
        for (const exampleId of ["demo-session", "demo", "synthetic-orbit"]) {
          const start = exampleLoads.length;
          const invocation = { address: { owner: { app: { pluginId: "remodel", appId } }, commandId: "setActiveExample" }, arguments: { exampleId } };
          const invocationSeq = await command("example-" + exampleId, (seq) => ({ Command: { seq, command: Array.from(encodePackValue(invocation)), view_state: Array.from(encodePackValue(viewState)) } }));
          for (let attempt = 0; exampleLoads.length === start && attempt < 1024; attempt++) await poll("example-" + exampleId + "-effect");
          if (exampleLoads.length !== start + 1) throw Error("Expected exactly one document load for " + exampleId);
          const load = exampleLoads[start];
          const host = new DocumentArchiveLoadHost({ parent_pack: Array.from(load.docPack), parent_spr: Array.from(load.spr), members: [] });
          let state = "pending";
          for (let attempt = 0; attempt < 8192; attempt++) {
            let sentAck = false;
            const archiveSeq = await command("example-" + exampleId + "-archive", (seq) => {
              const step = host.step(() => seq);
              if (step.kind !== "send") throw Error("Archive host unexpectedly finished before command");
              sentAck = "AcknowledgeDocumentArchiveLoad" in step.command;
              return step.command;
            });
            let response = frames.find((frame) => Object.values(frame).some((value) => value && typeof value === "object" && "in_reply_to" in value && value.in_reply_to === archiveSeq));
            for (let wait = 0; !response && wait < 1024; wait++) {
              await poll("example-" + exampleId + "-archive-response");
              response = frames.find((frame) => Object.values(frame).some((value) => value && typeof value === "object" && "in_reply_to" in value && value.in_reply_to === archiveSeq));
            }
            if (!response) throw Error("Archive command did not answer");
            const answer = host.answer(archiveSeq, response);
            if (answer.kind !== "status") throw Error("Archive load refused or unanswered: " + answer.kind);
            if (answer.status && ["ready", "cancelled", "fault"].includes(answer.status.state)) state = answer.status.state;
            if (state !== "pending" && sentAck) break;
            if (attempt === 8191) throw Error("Archive load did not finish");
          }
          if (state !== "ready") throw Error("Archive load ended " + state);
          const readSeq = await command("example-" + exampleId + "-read", (seq) => ({ ReadDocument: { seq } }));
          let document = frames.find((frame) => "Document" in frame && frame.Document.in_reply_to === readSeq);
          for (let attempt = 0; !document && attempt < 1024; attempt++) {
            await poll("example-" + exampleId + "-read-response");
            document = frames.find((frame) => "Document" in frame && frame.Document.in_reply_to === readSeq);
          }
          if (!document || !("Document" in document)) throw Error("Missing document readback for " + exampleId);
          const readPack = document.Document.pack;
          if (finalizeMode && exampleId === "synthetic-orbit") orbitBaseline = document.Document;
          if (readPack.length !== load.docPack.length || readPack.some((byte, index) => byte !== load.docPack[index])) throw Error("Loaded snapshot Pack differs from the requested " + exampleId + " Pack");
          const media = await renderSurface("example-" + exampleId + "-media", "example-" + exampleId + "-media", "remodeling.play.media", viewState);
          const calibration = await renderSurface("example-" + exampleId + "-calibration", "example-" + exampleId + "-calibration", "remodeling.play.calibration", viewState);
          const mediaText = JSON.stringify(media.nodes, bigint);
          const calibrationText = JSON.stringify(calibration.nodes, bigint);
          const strings = (value: unknown): string[] => typeof value === "string" ? [value] : Array.isArray(value) ? value.flatMap(strings) : value && typeof value === "object" ? Object.values(value).flatMap(strings) : [];
          const mediaLabels = [...new Set(strings(media.nodes).filter((value) => /frames|capture|orbit|remodeling-media/i.test(value)).map((value) => value.slice(0, 256)))].slice(0, 32);
          const ids = (text: string, prefix: string) => [...new Set(Array.from(text.matchAll(new RegExp(prefix + "([a-z0-9-]+)", "g")), (match) => match[1]))].sort();
          const streams = ids(mediaText, "remodeling-media\\.stream\\.");
          const cameras = ids(calibrationText, "remodeling-calibration\\.camera\\.");
          const expectedStreams = exampleId === "synthetic-orbit" ? ["synthetic-orbit"] : exampleId === "demo-session" ? ["left-capture", "right-capture"] : [];
          const expectedCameras = exampleId === "synthetic-orbit" ? ["synthetic-cam"] : exampleId === "demo-session" ? ["demo-left", "demo-right"] : [];
          if (JSON.stringify(streams) !== JSON.stringify(expectedStreams) || JSON.stringify(cameras) !== JSON.stringify(expectedCameras)) throw Error("Rendered example identity did not match " + exampleId + ": " + JSON.stringify({ streams, cameras, mediaLabels }));
          const expectedFrameCount = exampleId === "synthetic-orbit" ? 36 : 0;
          const expectedLabels = exampleId === "synthetic-orbit" ? ["Synthetic Orbit (image sequence, 36 frames, sync offset: 0.0ms)"] : exampleId === "demo-session" ? ["Left Capture (image sequence, 0 frames, sync offset: 0.0ms)", "Right Capture (video, 0 frames, sync offset: 125.0ms)"] : [];
          if (expectedLabels.some((label) => !mediaLabels.includes(label))) throw Error("Rendered example frame labels did not match " + exampleId + ": " + JSON.stringify({ expectedLabels, mediaLabels }));
          results.push({ exampleId, invocationSeq, packBytes: load.docPack.length, sprBytes: load.spr.length, archiveState: state, readPackMatches: true, streams, cameras, frameCount: expectedFrameCount, mediaLabels });
        }
        if (orbitMode) {
          const runWindow = "remodeling-main";
          const runView = viewContextWireValue(windowViewContext({ locale: "en", terminology: "native", activeModeId: "model", focusedWindowId: runWindow, windowInstances }, runWindow));
          const invocation = { address: { pluginId: "remodel", appId, modeId: "model", windowKindId: runWindow, windowInstanceId: runWindow, actionId: "toolRunStart" }, arguments: { toolId: "reconstruction" } };
          const runStart = performance.now();
          orbitRunDeadline = runStart + 20_000;
          const firstRunJob = jobRows.length;
          const runSeq = await command("orbit-run-start", (seq) => ({ Command: { seq, command: Array.from(encodePackValue(invocation)), view_state: Array.from(encodePackValue(runView)) } }));
          const checkpoints = orbitCheckpoints;
          panelActive = true;
          const refreshRunPanel = () => poll("orbit-run-panel-visible", { kind: "surface-visible", payload: { surface: { instance, surface: panelSurfaceId }, bodyKey: "framework.body.toolRun", viewState: encodePackValue(runView) } });
          await refreshRunPanel();
          for (let attempt = 0; !panelState && attempt < 1024; attempt++) await poll("orbit-run-panel-opening");
          if (!panelState) throw Error("Run panel produced no retained surface");
          const panelStrings = (value: unknown): string[] => typeof value === "string" ? [value] : Array.isArray(value) ? value.flatMap(panelStrings) : value && typeof value === "object" ? Object.values(value).flatMap(panelStrings) : [];
          let runId: string | null = null, status: string | null = null, observation = "frontier";
          let finalizeGeneration: number | null = null;
          let nextPanelRefreshMs = 1000;
          for (let attempt = 0; attempt < (finalizeMode ? 65_536 : 16_384) && performance.now() - runStart < (finalizeMode ? 1_200_000 : 100_000); attempt++) {
            const driveTurn = await poll("orbit-run-drive");
            if (attempt % 8 === 7) await new Promise((resolve) => setTimeout(resolve, 0));
            if (attempt % 128 !== 127) continue;
            const elapsedBeforeRefresh = performance.now() - runStart;
            if (elapsedBeforeRefresh >= nextPanelRefreshMs) {
              await refreshRunPanel();
              nextPanelRefreshMs = elapsedBeforeRefresh + 1500;
            }
            if (!panelState) throw Error("Run panel lost its retained surface");
            const values = [...new Set(panelStrings([...panelState.nodes.values()]))];
            const ids = [...new Set(values.flatMap((value) => Array.from(value.matchAll(/framework\.toolRun\.(\d+)\.status/g), (match) => match[1])))];
            if (ids.length > 1 || (runId !== null && ids.length === 1 && ids[0] !== runId)) throw Error("Run panel changed ownership: " + JSON.stringify(ids));
            if (ids.length === 1) runId = ids[0];
            status = values.find((value) => /^(?:starting|running|paused|complete, ready to finalize|faulted|failed|aborted)(?:\s*·|$)/i.test(value)) ?? null;
            const nativeSteps = [...new Set(values.flatMap((value) => Array.from(value.matchAll(/\.step\.\d+\.native\.(\d+)/g), (match) => Number(match[1]))))].sort((a, b) => a - b);
            if (finalizeMode && runId !== null) {
              const prefix = "framework.toolRun." + runId + ".step.";
              const generations = [...new Set(values.filter((value) => value.startsWith(prefix)).map((value) => value.slice(prefix.length).match(/^(\d+)\.(?:native|framework)\.\d+$/)?.[1]).filter((value): value is string => value !== undefined))];
              finalizeGeneration = generations.length === 1 ? Number(generations[0]) : null;
            }
            const evidence = values.filter((value) => /toolRun|run|stage|progress|running|failed|complete/i.test(value)).map((value) => value.slice(0, 256)).slice(0, 48);
            checkpoints.push({ elapsedMs: Math.round(performance.now() - runStart), polls: attempt + 1, runId, status, actorStatus: driveTurn.status?.tag ?? null, nativeSteps, evidence });
            console.debug("[DEBUG] orbit-checkpoint " + JSON.stringify(checkpoints.at(-1), bigint));
            if (status && /^complete, ready to finalize(?:\s*·|$)/i.test(status)) { observation = "panel-complete"; break; }
            if (status && /^(faulted|failed|aborted)(?:\s*·|$)/i.test(status)) { observation = "panel-terminal-failure"; break; }
          }
          if (finalizeMode && observation === "panel-complete") {
            if (runId === null || finalizeGeneration === null || !Number.isSafeInteger(finalizeGeneration) || !orbitBaseline) throw Error("Complete run lacks an unambiguous panel run identity and generation; finalize not sent");
            const read = async (label: string) => {
              const readSeq = await command(label, (seq) => ({ ReadDocument: { seq } }));
              let reply = frames.find((frame) => "Document" in frame && frame.Document.in_reply_to === readSeq);
              for (let attempt = 0; !reply && attempt < 1024; attempt++) { await poll(label + "-response"); reply = frames.find((frame) => "Document" in frame && frame.Document.in_reply_to === readSeq); }
              if (!reply || !("Document" in reply)) throw Error("Missing document Pack for " + label);
              return reply.Document;
            };
            const same = (left: readonly number[], right: readonly number[]) => left.length === right.length && left.every((byte, index) => byte === right[index]);
            const before = await read("orbit-finalize-before");
            if (!same(before.pack, orbitBaseline.pack) || !same(before.spr, orbitBaseline.spr)) throw Error("Complete provisional run changed the committed Pack+SPR before finalize");
            const beforeEdits = (before.ops.match(/^edit\s/gm) ?? []).length;
            if (beforeEdits !== 0) throw Error("Loaded orbit history was not empty before finalize: " + beforeEdits);
            const finalize = { address: { pluginId: "remodel", appId, modeId: "model", windowKindId: runWindow, windowInstanceId: runWindow, actionId: "toolRunFinalize" }, arguments: { runId, generation: finalizeGeneration } };
            const finalizeSeq = await command("orbit-finalize-action", (seq) => ({ Command: { seq, command: Array.from(encodePackValue(finalize)), view_state: Array.from(encodePackValue(runView)) } }));
            const finalizeSnapshots: { elapsedMs: number; status: string | null; runVisible: boolean; labels: string[] }[] = [];
            const finalizeWindows: { polls: number; work: number; nonzero: number; copiedItems: number; copiedBytes: number; retainedBytes: number; releasedBytes: number }[] = [];
            finalizeEvidence = { runId, generation: finalizeGeneration, finalizeSeq, beforeEdits, beforePackBytes: before.pack.length, beforeSprBytes: before.spr.length, snapshots: finalizeSnapshots, windows: finalizeWindows };
            let finalStatus: string | null = null;
            for (let attempt = 0; attempt < 32_768 && performance.now() - runStart < 1_200_000; attempt++) {
              const turn = await poll("orbit-finalize-drive");
              if (attempt % 256 === 0) finalizeWindows.push({ polls: 0, work: 0, nonzero: 0, copiedItems: 0, copiedBytes: 0, retainedBytes: 0, releasedBytes: 0 });
              const window = finalizeWindows[finalizeWindows.length - 1];
              const spent = turn.retainedReceipt.spent;
              window.polls++; window.work += Number(turn.retainedReceipt.workUnitsSpent);
              window.copiedItems += Number(spent.copiedItems); window.copiedBytes += Number(spent.copiedBytes);
              window.retainedBytes += Number(spent.retainedCapacityBytes); window.releasedBytes += Number(spent.releasedBytes);
              if (Number(spent.copiedItems) || Number(spent.copiedBytes) || Number(spent.retainedCapacityBytes) || Number(spent.releasedBytes)) window.nonzero++;
              if (attempt % 1024 === 1023) console.debug("[remodel-probe] finalize", attempt + 1, JSON.stringify(window));
              if (attempt % 8 === 7) await new Promise((resolve) => setTimeout(resolve, 0));
              if (attempt % 64 !== 63) continue;
              if (performance.now() - runStart >= nextPanelRefreshMs) {
                await refreshRunPanel();
                nextPanelRefreshMs = performance.now() - runStart + 1500;
              }
              const values = panelState ? [...new Set(panelStrings([...panelState.nodes.values()]))] : [];
              const runVisible = values.includes("framework.toolRun." + runId + ".status");
              finalStatus = runVisible ? values.find((value) => /^(finalized|faulted|failed|aborted)(?:\s*·|$)/i.test(value)) ?? null : null;
              const labels = values.filter((value) => /^(?:starting|running|paused|complete|finaliz(?:ing|ed)?|faulted|failed|aborted)(?:\s|,|·|$)/i.test(value)).map((value) => value.slice(0, 192)).slice(0, 8);
              finalizeSnapshots.push({ elapsedMs: Math.round(performance.now() - runStart), status: finalStatus, runVisible, labels });
              if (finalizeSnapshots.length > 8) finalizeSnapshots.shift();
              if (finalStatus) break;
            }
            const replySummary = frames.filter((frame) => appChannelReplySequence(frame) === finalizeSeq).map((frame) => {
              if (!("Invocation" in frame)) return { kind: Object.keys(frame)[0] };
              let output: unknown = null;
              try { output = decodePackValue(new Uint8Array(frame.Invocation.output)); } catch {}
              return { kind: "Invocation", output: JSON.stringify(output, bigint)?.slice(0, 512) ?? null, diagnosticsBytes: frame.Invocation.diagnostics.length, mutationBytes: frame.Invocation.mutations.length, historyBytes: frame.Invocation.history_patch.length };
            });
            const operationCompletions = frames.filter((frame) => "OperationCompleted" in frame).map((frame) => {
              if (!("OperationCompleted" in frame)) return null;
              return { operation: frame.OperationCompleted.operation, revision: frame.OperationCompleted.revision, historyBytes: frame.OperationCompleted.history_patch.length };
            }).slice(-12);
            finalizeEvidence = { ...finalizeEvidence, finalStatus, replySummary, operationCompletions, typedPages: typedPages.slice(-24), typedAcks: typedAcks.slice(-24) };
            const after = await read("orbit-finalize-after");
            const packChanged = !same(before.pack, after.pack), sprChanged = !same(before.spr, after.spr);
            const afterEdits = (after.ops.match(/^edit\s/gm) ?? []).length;
            const reconstructionMutation = after.ops.includes("commit-reconstruction");
            finalizeEvidence = { ...finalizeEvidence, afterPackBytes: after.pack.length, afterSprBytes: after.spr.length, packChanged, sprChanged, afterEdits, reconstructionMutation };
            const rendered = await renderSurface("orbit-finalize-results", "orbit-finalize-results", "remodeling.play.results", runView);
            const values = [...new Set(panelStrings(rendered.nodes))];
            const mesh = values.find((value) => /^Mesh:\s*Reconstructed,\s*[1-9]\d*\s+vertices,\s*[1-9]\d*\s+triangles$/i.test(value)) ?? null;
            const meshVisible = values.includes("remodeling-results.mesh") && mesh !== null;
            const finalized = finalStatus !== null && /^finalized(?:\s*·|$)/i.test(finalStatus);
            const durable = (packChanged || sprChanged) && afterEdits === beforeEdits + 1 && reconstructionMutation;
            finalizeEvidence = { ...finalizeEvidence, mesh, meshVisible, finalized, durable };
            return JSON.parse(JSON.stringify({ ok: finalized && durable && meshVisible, appId, captured, receipts, turns, typedAcks, examples: results, run: { runSeq, runId, generation: finalizeGeneration, observation: finalized ? "panel-finalized" : "panel-finalization-unconfirmed", status: finalStatus, checkpoints, ...finalizeEvidence } }, bigint));
          }
          if (finalizeMode) return JSON.parse(JSON.stringify({ ok: false, appId, captured, receipts, turns, typedAcks, examples: results, run: { runSeq, runId, generation: finalizeGeneration, observation, status, checkpoints, finalized: false, finalizeSent: false } }, bigint));
          const runJobs = jobRows.slice(firstRunJob);
          const observed = runId !== null && status !== null;
          const first = checkpoints[0], last = checkpoints.at(-1);
          const progressObserved = !!first && !!last && (first.status !== last.status || (last.nativeSteps.at(-1) ?? 0) > (first.nativeSteps.at(-1) ?? 0));
          if (observation === "frontier") observation = progressObserved ? "progress-frontier" : "unchanged-frontier";
          return JSON.parse(JSON.stringify({ ok: observed && observation !== "panel-terminal-failure", appId, captured, receipts, turns, typedAcks, examples: results, run: { runSeq, elapsedMs: Math.round(performance.now() - runStart), observation: observed ? observation : "no-panel-status-observed", runId, status, progressObserved, checkpoints, jobs: runJobs, pendingJobCompletions: pendingJobEvents.length, pendingTypedAcks: pendingTypedAcks.length, finalized: false } }, bigint));
        }
        return JSON.parse(JSON.stringify({ ok: true, appId, captured, receipts, turns, typedAcks, examples: results }, bigint));
      }
      if (aviMode) {
        if (aviStreaming ? !aviFile : !frameData?.startsWith("data:video/mp4;base64,")) throw Error("Missing authenticated AVI source for the selected probe");
        const windowId = "remodeling-frames";
        const windowInstances = ["remodeling-main", windowId].map((id) => ({ id, windowKindId: id }));
        const viewState = viewContextWireValue(windowViewContext({ locale: "en", terminology: "native", activeModeId: "model", focusedWindowId: windowId, windowInstances }, windowId));
        const invoke = async (label: string, commandId: string, args: object) => command(label, (seq) => ({ Command: { seq, command: Array.from(encodePackValue({ address: { owner: { app: { pluginId: "remodel", appId } }, commandId }, arguments: args })), view_state: Array.from(encodePackValue(viewState)) } }));
        await renderSurface("avi-frames-before", windowId, "remodeling.play.frames", viewState);
        await invoke("avi-set-ingest", "setIngestParams", { frameSampleStride: 1, maxFrames: 64, downscaleLongEdgePx: 320, minSharpness: 0 });
        await invoke("avi-request-video", "importVideo", { windowId });
        for (let attempt = 0; !mediaRequests.length && attempt < 1024; attempt++) await poll("avi-request-continuation");
        const request = mediaRequests.at(-1), params = request?.params;
        if (!params || params.frameAction !== "importVideoFramePayload" || params.doneAction !== "importVideoDone" || params.fallbackAction !== "importVideoBytesPayload" || params.sampleStride !== 1 || params.maxFrames !== 64 || params.maxLongEdgePx !== 320) throw Error("Video request did not carry the authored fallback and Synthetic Orbit ingest settings: " + JSON.stringify(request, bigint));
        let fallbackSeq: number | null = null;
        const delivered = aviDelivered;
        const frameProgress = aviFrameProgress;
        let firstFrameBarrier: { visible: boolean; text: string[] } | null = null;
        const expectedFrames = aviWitnessPayload !== undefined ? 1 : aviPair ? 2 : 45;
        if (aviStreaming && aviFile) {
          const dispatch = async (actionId: string, args?: Record<string, unknown>) => {
            if (actionId === params.fallbackAction) throw Error("Real browser media decoder used the refused raw fallback");
            if (actionId !== params.frameAction && actionId !== params.doneAction) throw Error("Unexpected AVI stream callback " + actionId);
            const invocation = hostEffectInvocationV1({ pluginId: "remodel", appId, modeId: "model", windowKindId: windowId, windowInstanceId: windowId }, null, actionId, args, windowInstances).invocation;
            const pageStart = typedPages.length, ackStart = typedAcks.length;
            const actionSeq = await command("avi-stream-" + actionId, (seq) => ({ Command: { seq, command: Array.from(encodePackValue(invocation)), view_state: Array.from(encodePackValue(viewState)) } }));
            let replyTurns = 0;
            while (!frames.some((frame) => appChannelReplySequence(frame) === actionSeq)) {
              if (++replyTurns > 1024) throw Error("No matching AppChannel reply for AVI callback " + actionSeq);
              await poll("avi-stream-reply");
            }
            const frameIndex = typeof args?.frameIndex === "number" ? args.frameIndex : null;
            if (frameIndex !== null && typeof args?.payload === "string") aviPayloads.set(frameIndex, args.payload);
            const reply = (frameIndex !== null && frameIndex < 3 || actionId === params.doneAction) ? frames.filter((frame) => appChannelReplySequence(frame) === actionSeq).map((frame) => {
              if (!("Invocation" in frame)) return { kind: Object.keys(frame)[0] };
              const value = frame.Invocation;
              const unpack = (bytes: readonly number[]) => { try { return decodePackValue(new Uint8Array(bytes)); } catch { return null; } };
              const output = unpack(value.output);
              const identity = typeof output === "object" && output !== null && !Array.isArray(output) ? output as { operationId?: unknown; generation?: unknown } : {};
              return { kind: "Invocation", operationId: identity.operationId ?? null, generation: identity.generation ?? null, diagnostics: JSON.stringify(unpack(value.diagnostics), bigint)?.slice(0, 512), mutationBytes: value.mutations.length, historyBytes: value.history_patch.length };
            }) : undefined;
            const deliveredRow = { actionId, frameIndex, payloadLength: typeof args?.payload === "string" ? args.payload.length : 0, sequence: actionSeq, replyTurns, reply, terminalTurns: undefined as number | undefined, terminalGeneration: undefined as string | undefined };
            delivered.push(deliveredRow);
            let terminalTurns: number | undefined;
            if (aviTerminal) {
              const started = frames.find((frame) => "Invocation" in frame && appChannelReplySequence(frame) === actionSeq);
              if (!started || !("Invocation" in started)) throw Error("No typed operation admission for AVI callback " + actionSeq);
              const value = decodePackValue(new Uint8Array(started.Invocation.output));
              if (!value || typeof value !== "object" || Array.isArray(value)) throw Error("Invalid AVI operation admission output");
              const identity = value as { operationId?: unknown; generation?: unknown };
              if (identity.operationId === undefined || identity.generation === undefined) throw Error("Missing AVI operation identity");
              const belongs = (token: TypedOperationToken) => token.receiver === instance && String(token.operation) === String(identity.operationId);
              const same = (left: TypedOperationToken, right: TypedOperationToken) => left.receiver === right.receiver && left.operation === right.operation && left.generation === right.generation && left.sequence === right.sequence && left.attempt === right.attempt;
              terminalTurns = 0;
              for (;;) {
                const terminal = typedPages.slice(pageStart).find((page) => belongs(page.token) && page.lane === TYPED_OPERATION_LANE_TERMINAL);
                if (terminal && typedAcks.slice(ackStart).some((ack) => same(ack, terminal.token))) { deliveredRow.terminalGeneration = String(terminal.token.generation); break; }
                if (++terminalTurns > 4096) throw Error("Typed AVI operation did not publish and acknowledge its terminal page: " + JSON.stringify(identity, bigint));
                await poll("avi-stream-terminal");
              }
              if (typedPages.slice(pageStart).some((page) => belongs(page.token) && page.lane === TYPED_OPERATION_LANE_FAULT)) throw Error("Typed AVI operation published a fault: " + JSON.stringify(identity, bigint));
            }
            deliveredRow.terminalTurns = terminalTurns;
            if (aviBarrier && actionId === params.frameAction && args?.index === 0) {
              const barrier = await renderSurface("avi-first-frame-barrier", "avi-first-frame-barrier", "remodeling.play.media", viewState);
              const text = JSON.stringify(barrier.nodes, bigint);
              firstFrameBarrier = { visible: text.includes("🎬️.avi") && /1\s+frames/i.test(text), text: text.match(/[^"\n]{0,80}frames[^"\n]{0,80}/gi)?.slice(0, 4) ?? [] };
              if (!firstFrameBarrier.visible) throw Error("First AVI frame was not visible at the requested barrier: " + JSON.stringify(firstFrameBarrier));
            }
          };
          const source = { blob: aviFile, name: aviFile.name };
          const options = { ...params, sampleStride: params.sampleStride, maxFrames: aviPair ? 2 : params.maxFrames, maxLongEdgePx: params.maxLongEdgePx, fpsHint: params.fpsHint ?? 0 };
          const app = { actions: [{ id: "importAbort" }] } as Parameters<typeof runMediaFramesV1>[3];
          if (aviWitnessPayload !== undefined) {
            await dispatch(params.frameAction, { payload: aviWitnessPayload, name: aviFile.name, frameIndex: 1, index: 0, timestampMs: 1000 / 15, total: 1, width: 320, height: 288, ...params.args });
            await dispatch(params.doneAction, { name: aviFile.name, durationMs: 1000 / 15, frameCount: 1, sampledCount: 1, width: 320, height: 288, codec: "mjpeg", ...params.args });
          } else if (aviPair) {
            const pair: { action: string; args: Record<string, unknown> }[] = [];
            let doneArgs: Record<string, unknown> | undefined;
            const outcome = await runMediaFramesV1(options, source, async (action, args) => {
              if (action === params.frameAction) pair.push({ action, args: args ?? {} });
              else if (action === params.doneAction) doneArgs = args ?? {};
              else throw Error("Unexpected pair decoder callback " + action);
            }, app, new AbortController().signal, (done, total) => frameProgress.push([done, total]));
            if (outcome !== "done" || pair.length !== 2 || !doneArgs) throw Error("The genuine decoder did not produce the two selected frames");
            if (aviPair === "reverse") pair.reverse();
            for (const [index, frame] of pair.entries()) await dispatch(frame.action, { ...frame.args, index });
            await dispatch(params.doneAction!, doneArgs);
          } else {
            const outcome = await runMediaFramesV1(options, source, dispatch, app, new AbortController().signal, (done, total) => frameProgress.push([done, total]));
            if (outcome !== "done" || delivered.length !== 46 || delivered.filter((item) => item.actionId === params.frameAction).length !== 45 || delivered.at(-1)?.actionId !== params.doneAction || frameProgress.at(-1)?.[0] !== 45) throw Error("Real AVI stream did not deliver the expected callbacks: " + JSON.stringify({ outcome, delivered, frameProgress }));
          }
          if (Math.max(...delivered.map((item) => item.payloadLength)) > 524288) throw Error("A sampled JPEG exceeded the mounted command scalar grant");
        } else {
          fallbackSeq = await invoke("avi-raw-fallback", "importVideoBytesPayload", { payload: frameData, name: "🎬️.avi" });
        }
        for (let attempt = 0; attempt < 4096; attempt++) { const turn = await poll("avi-fallback-settle"); if (turn.status?.tag !== "more-work" && jobRows.every((job) => job.status !== "running") && !pendingJobEvents.length && !pendingTypedAcks.length) break; if (attempt === 4095) throw Error("AVI fallback has not settled within the diagnostic turn bound"); }
        const readDocument = async (label: string) => {
          const readSeq = await command(label, (seq) => ({ ReadDocument: { seq } }));
          let reply = frames.find((frame) => "Document" in frame && frame.Document.in_reply_to === readSeq);
          for (let attempt = 0; !reply && attempt < 1024; attempt++) { await poll(label + "-response"); reply = frames.find((frame) => "Document" in frame && frame.Document.in_reply_to === readSeq); }
          if (!reply || !("Document" in reply)) throw Error("AVI committed document readback unavailable: " + label);
          const document = reply.Document, ops = document.ops;
          const assets = [...new Set(Array.from(ops.matchAll(/^  create-asset key=(\S+)/gm), (match) => match[1]))];
          const streamRows = ops.split("\n").filter((line) => /^  create-stream\s/.test(line));
          const streamRow = streamRows[0] ?? "";
          const frameRows = ops.split("\n").filter((line) => /^  (?:create-stream|add-stream-frame)\s/.test(line));
          const frameRefs = assets.filter((asset) => frameRows.some((line) => line.includes(asset)));
          const persistedFrameIndices = assets.map((asset) => Number(asset.match(/-frame-(\d+)$/u)?.[1])).filter(Number.isSafeInteger);
          return { persistedFrameIndices, missingFrames: [...aviPayloads].filter(([index]) => !persistedFrameIndices.includes(index)), ingestOps: ops.split("\n").filter((row) => /(?:set|update)-ingest-params|ingest-params.*min-sharpness/u.test(row)).map((row) => row.slice(0, 1000)), committed: { streamCount: streamRows.length, assetCount: assets.length, frameReferenceCount: frameRefs.length, videoKind: streamRow.includes("kind=video"), filenameMatches: streamRow.includes("🎬️.avi"), packBytes: document.pack.length, sprBytes: document.spr.length }, matches: streamRows.length === 1 && streamRow.includes("kind=video") && streamRow.includes("🎬️.avi") && assets.length === expectedFrames && frameRefs.length === expectedFrames };
        };
        const beforeSurface = await readDocument("avi-read-document");
        const media = await renderSurface("avi-media", "avi-media", "remodeling.play.media", viewState);
        const mediaText = JSON.stringify(media.nodes, bigint);
        const streams = [...new Set(Array.from(mediaText.matchAll(/remodeling-media\.stream\.([a-z0-9-]+)/g), (match) => match[1]))];
        const mediaMatches = streams.length === 1 && mediaText.includes("🎬️.avi") && new RegExp("(^|\\D)" + expectedFrames + "\\s+frames", "i").test(mediaText);
        for (let attempt = 0; pendingTypedAcks.length && attempt < 1024; attempt++) await poll("avi-result-ack");
        if (pendingTypedAcks.length) throw Error("AVI typed result acknowledgements did not settle");
        const afterSurface = await readDocument("avi-read-document-after-surface");
        return JSON.parse(JSON.stringify({ ok: afterSurface.matches && mediaMatches, appId, captured, receipts, turns, typedAcks, fixture: { name: "🎬️.avi", bytes: 766968, sha256: "8c3d31a9b824b7039eec376af2497148029118cf627450b4d42c631bbae06869", inputFrames: 45 }, request, fallbackSeq, delivered, frameProgress, firstFrameBarrier, beforeSurface, persistedFrameIndices: afterSurface.persistedFrameIndices, missingFrames: afterSurface.missingFrames, ingestOps: afterSurface.ingestOps, committed: afterSurface.committed, media: { streams, mediaMatches, text: mediaText.match(/[^"\n]{0,80}frames[^"\n]{0,80}/gi)?.slice(0, 16) }, jobs: jobRows, coverage: aviWitnessPayload !== undefined ? "exact-missing-frame-as-original-first-callback" : aviPair ? "two-original-samples-" + aviPair : aviStreaming ? "production-browser-decoder-and-original-callbacks" : "direct-raw-fallback" }, bigint));
      }
      const picker = editorMode === "picker";
      const windowId = "remodeling-frames";
      const windowInstances = ["remodeling-main", windowId].map((id) => ({ id, windowKindId: id }));
      const viewState = viewContextWireValue(windowViewContext({ locale: "en", terminology: "native", activeModeId: "model", focusedWindowId: windowId, windowInstances }, windowId));
      await renderSurface("editor-frames", windowId, "remodeling.play.frames", viewState);
      if (photoMode) {
        if (!photoInputs || photoInputs.length !== 3 || photoInputs.some(file => !file.name || !file.dataUrl.startsWith("data:image/jpeg;base64,"))) throw Error("three exact JPEG inputs required");
        const admissions: { name: string; index: number; chunk: number; chunks: number; seq: number; operation: string | null; generation: string | null; replyMutationBytes: number; replyHistoryBytes: number; diagnostics: unknown; terminalAtNext?: boolean }[] = [];
        const terminal = (row: typeof admissions[number]) => photoTerminalEvidence(instance, row, typedPages, typedAcks).terminal;
        const settle = async (rows: typeof admissions) => {
          for (let attempt = 0; rows.some(row => row.operation !== null && !terminal(row)); attempt++) {
            if (attempt >= 8192) throw Error("photo operation terminal did not settle: " + JSON.stringify(rows, bigint));
            await poll("photo-terminal");
          }
        };
        for (const [index, file] of photoInputs.entries()) {
          const chunks = importPayloadChunks(file.dataUrl);
          for (const part of chunks) {
            const previous = admissions.at(-1);
            if (previous) previous.terminalAtNext = terminal(previous);
            const args = importChunkWithIntegerCarriers(importChunkArguments(file.name, part, { index, total: photoInputs.length }), packUInt);
            const invocation = hostEffectInvocationV1({ pluginId: "remodel", appId, modeId: "model", windowKindId: windowId, windowInstanceId: windowId }, null, "importFramePayload", args, windowInstances).invocation;
            const sent = await command("photo-" + index + "-" + part.chunk, seq => ({ Command: { seq, command: Array.from(encodePackValue(invocation)), view_state: Array.from(encodePackValue(viewState)) } }));
            let reply = frames.find(frame => "Invocation" in frame && appChannelReplySequence(frame) === sent);
            for (let wait = 0; !reply && wait < 1024; wait++) { await poll("photo-reply"); reply = frames.find(frame => "Invocation" in frame && appChannelReplySequence(frame) === sent); }
            if (!reply || !("Invocation" in reply)) throw Error("photo invocation has no matching reply " + sent);
            const frame = reply.Invocation;
            const unpack = (bytes: readonly number[]) => { if (!bytes.length) return null; try { return decodePackValue(new Uint8Array(bytes)); } catch { return "undecodable"; } };
            const output = unpack(frame.output), value = output && typeof output === "object" && !Array.isArray(output) ? output as { operationId?: unknown; generation?: unknown } : {};
            const row = { name: file.name, index, chunk: part.chunk, chunks: chunks.length, seq: sent, operation: value.operationId === undefined ? null : String(value.operationId), generation: value.generation === undefined ? null : String(value.generation), replyMutationBytes: frame.mutations.length, replyHistoryBytes: frame.history_patch.length, diagnostics: unpack(frame.diagnostics) };
            if (row.operation !== null && admissions.some(previous => previous.operation === row.operation)) throw Error("duplicate photo operation identity: " + row.operation);
            admissions.push(row);
            if (photoBarrier) await settle([row]);
          }
        }
        await settle(admissions);
        while (pendingTypedAcks.length) await poll("photo-final-ack");
        const readSeq = await command("photo-read-document", seq => ({ ReadDocument: { seq } }));
        let reply = frames.find(frame => "Document" in frame && frame.Document.in_reply_to === readSeq);
        for (let wait = 0; !reply && wait < 1024; wait++) { await poll("photo-read-reply"); reply = frames.find(frame => "Document" in frame && frame.Document.in_reply_to === readSeq); }
        if (!reply || !("Document" in reply)) throw Error("photo committed document readback unavailable");
        const document = reply.Document, history = document.ops.split("\n");
        const selected = history.filter(line => /^  (?:create-stream|add-stream-frame|set-frame-prior)\s/.test(line));
        const names = photoInputs.map(file => ({ name: file.name, appearsInHistory: selected.some(line => line.includes(file.name)) }));
        const historyWitness = photoHistoryWitness(selected, photoInputs.map(file => file.name));
        const completions = frames.filter(frame => "OperationCompleted" in frame).map(frame => "OperationCompleted" in frame ? { operation: frame.OperationCompleted.operation, revision: frame.OperationCompleted.revision, historyBytes: frame.OperationCompleted.history_patch.length } : null);
        let closeTurn = await poll("photo-instance-close", { kind: "instance-close", payload: { kind: "close", lifetime: captured.lifetime, requestSequence: 2 } });
        for (let attempt = 0; !closeTurn.lifecycleReceipt && attempt < 8192; attempt++) closeTurn = await poll("photo-close-continuation");
        const accepted = decodeActorInstanceLifecycle(closeTurn.lifecycleReceipt);
        if (accepted.kind !== "accepted" || accepted.requestSequence !== 2 || !actorInstanceLifetimeEquals(accepted.lifetime, captured.lifetime)) throw Error("photo close acceptance mismatch");
        closeTurn = await poll("photo-close-ack", { kind: "instance-lifecycle-ack", payload: { kind: "ack", receipt: accepted } });
        for (let attempt = 0; (!closeTurn.lifecycleReceipt || decodeActorInstanceLifecycle(closeTurn.lifecycleReceipt).kind !== "retired") && attempt < 8192; attempt++) closeTurn = await poll("photo-retirement");
        const retired = decodeActorInstanceLifecycle(closeTurn.lifecycleReceipt);
        if (retired.kind !== "retired" || retired.requestSequence !== 2 || retired.closeGeneration !== accepted.closeGeneration || !actorInstanceLifetimeEquals(retired.lifetime, captured.lifetime)) throw Error("photo close retirement mismatch");
        let close: unknown;
        try { close = await guest.closeOriginal(); } finally { await Promise.all(returns.splice(0)); }
        if (!(close as { sourceClosed?: boolean }).sourceClosed) throw Error("photo original source did not close");
        await owner.returnClosed(admission, true);
        return JSON.parse(JSON.stringify({ ok: historyWitness.ok && !typedPages.some(page => page.lane === TYPED_OPERATION_LANE_FAULT), mode: photoBarrier ? "terminal-barrier" : "admission-only", admissions: admissions.map(row => ({ ...row, terminalEvidence: photoTerminalEvidence(instance, row, typedPages, typedAcks) })), typedPages: typedPages.map(page => ({ token: page.token, lane: page.lane, bytes: page.bytes })), typedAcks, completions, committed: { historyWitness, names, historyRows: selected.map(line => line.slice(0, 512)), packBytes: document.pack.length, packMeaning: "genesis", sprBytes: document.spr.length, currentSnapshotDecoded: false }, receipts, sourceClosed: true }, bigint));
      }
      if (editorMode === "negative") {
        const document = async (label: string) => {
          const readSeq = await command(label, (seq) => ({ ReadDocument: { seq } }));
          const reply = frames.find((frame) => "Document" in frame && frame.Document.in_reply_to === readSeq);
          if (!reply || !("Document" in reply)) throw Error("Guest emitted no document snapshot");
          return reply.Document.ops;
        };
        const legitimate = { address: { pluginId: "remodel", appId, modeId: "model", windowKindId: windowId, windowInstanceId: windowId, actionId: "importFramePayload" }, arguments: { payload: frameData, name: "two-by-two.png", index: 0, total: 1, windowId } };
        await command("negative-legitimate-frame", (seq) => ({ Command: { seq, command: Array.from(encodePackValue(legitimate)), view_state: Array.from(encodePackValue(viewState)) } }));
        for (let attempt = 0; attempt < 1024; attempt++) { const turn = await poll("negative-frame-job"); if (turn.status?.tag !== "more-work") break; }
        const before = await document("negative-before");
        if (!before.includes("two-by-two.png")) throw Error("Legitimate frame did not settle before negative action");
        const turnStart = turns.length, frameStart = frames.length;
        const invocation = { address: { pluginId: "remodel", appId, modeId: "model", windowKindId: windowId, windowInstanceId: windowId, actionId: "unregisteredRemodelAction" }, arguments: {} };
        let refusal: unknown;
        try { await command("negative-unregistered", (seq) => ({ Command: { seq, command: Array.from(encodePackValue(invocation)), view_state: Array.from(encodePackValue(viewState)) } })); }
        catch (error) { refusal = error; }
        if (!(refusal instanceof Error) || !/unknown|unregistered|not.*own|does not exist/i.test(refusal.message)) throw Error("Expected registered-action refusal: " + String(refusal));
        if (turns.slice(turnStart).some((turn) => (turn as { effects: unknown[] }).effects.length) || frames.length !== frameStart) throw Error("Unregistered action produced an effect or frame");
        const terminal = guest.isTerminalPollError(refusal);
        const cause = (refusal as Error & { cause?: { payload?: unknown } }).cause;
        const failureReceipt = cause?.payload ?? cause;
        if (!terminal) throw Error("The first refusal is not an accounted terminal semantic poll error: " + refusal.message);
        progress("negative-terminal-source-close");
        console.debug("[DEBUG] First terminal refusal " + JSON.stringify({ message: refusal.message, terminal, failureReceipt }, bigint));
        let close: unknown, closeError: string | undefined;
        try { close = await Promise.race([guest.closeOriginal(), new Promise((_, reject) => setTimeout(() => reject(Error("Original source close exceeded 20 seconds")), 20_000))]); } catch (error) { closeError = String(error); } finally { await Promise.all(returns.splice(0)); }
        const sourceClosed = !!close && typeof close === "object" && "sourceClosed" in close && close.sourceClosed === true;
        if (sourceClosed) await owner.returnClosed(admission, true);
        return JSON.parse(JSON.stringify({ ok: sourceClosed, appId, captured, receipts, turns, frames, before, refusal: refusal.message, terminal, failureReceipt, close, closeError, postStateProven: false }, bigint));
      }
      const args = { payload: frameData, name: editorMode === "jpeg" ? "🖼️.jpg" : "two-by-two.png", index: 0, total: 1, windowId };
      const emptyClose = editorMode === "editor-close-empty";
      const actionId = picker ? "importFrames" : "importFramePayload";
      const invocation = picker ? { address: { owner: { app: { pluginId: "remodel", appId } }, commandId: actionId }, arguments: { windowId } } : { address: { pluginId: "remodel", appId, modeId: "model", windowKindId: windowId, windowInstanceId: windowId, actionId }, arguments: args };
      const invocationSeq = emptyClose ? undefined : await command(picker ? "editor-request-picker" : "editor-import-frame", (seq) => ({
        Command: { seq, command: Array.from(encodePackValue(invocation)), view_state: Array.from(encodePackValue(viewState)) },
      }));
      if (picker) {
        const findRequest = () => turns.flatMap((turn) => (turn as { effects: { tag: string; val?: { params?: { importAction?: string } } }[] }).effects).find((effect) => effect.tag === "request-file-open" && effect.val?.params?.importAction === "importFramePayload");
        for (let attempt = 0; !findRequest() && attempt < 1024; attempt++) await poll("editor-picker-job-continuation");
        const request = findRequest();
        if (!request) throw Error("Guest emitted no frame-import picker request after asynchronous job turns");
        return JSON.parse(JSON.stringify({ ok: true, appId, captured, receipts, turns, frames, request }, bigint));
      }
      if (!emptyClose) for (let attempt = 0; attempt < 1024; attempt++) { const turn = await poll("editor-frame-job-continuation"); if (turn.status?.tag !== "more-work") break; }
      const readSeq = closeVariant === "import-only" ? undefined : await command("editor-read-document", (seq) => ({ ReadDocument: { seq } }));
      const reply = frames.find((frame) => "Invocation" in frame && frame.Invocation.in_reply_to === invocationSeq);
      if (!emptyClose && (!reply || !("Invocation" in reply))) throw Error("Guest emitted no matching invocation receipt");
      const invocationResult = reply && "Invocation" in reply ? decodeInvocationResultPacks(reply.Invocation) : undefined;
      const snapshot = frames.find((frame) => "Document" in frame && frame.Document.in_reply_to === readSeq);
      const ops = snapshot && "Document" in snapshot ? snapshot.Document.ops : "";
      if (!emptyClose && readSeq !== undefined && (!ops.includes(args.name) || !ops.includes(frameData!.split(",")[1]))) throw Error("Guest document did not contain the submitted frame");
      if (emptyClose && ops.includes(args.name)) throw Error("Empty control unexpectedly imported the frame");
      const rendered = closeVariant ? undefined : await renderSurface("editor-frames-after", "remodeling-frames-after", "remodeling.play.frames", viewState);
      if (editorMode !== "jpeg" && !emptyClose && rendered && !JSON.stringify(rendered.nodes, bigint).includes(frameData!.split(",")[1])) throw Error("Rendered Frames surface did not contain the imported image");
      if (editorMode === "jpeg") {
        if (!frameData?.startsWith("data:image/jpeg;base64,")) throw Error("Missing JPEG data URL");
        const images: { url: string; width: number | null; height: number | null; kind: string | null }[] = [];
        let inspected = 0;
        const visit = (value: unknown, depth = 0): void => {
          if (depth > 32 || ++inspected > 20_000) return;
          if (typeof value === "string") {
            if (value.startsWith("[") || value.startsWith("{")) { try { visit(JSON.parse(value), depth + 1); } catch {} }
            return;
          }
          if (Array.isArray(value)) { for (const entry of value) visit(entry, depth + 1); return; }
          if (!value || typeof value !== "object") return;
          const object = value as Record<string, unknown>;
          const url = typeof object.dataUrl === "string" ? object.dataUrl : typeof object.src === "string" ? object.src : typeof object.url === "string" ? object.url : undefined;
          if (url && !images.some((image) => image.url === url)) images.push({ url, width: typeof object.width === "number" ? object.width : null, height: typeof object.height === "number" ? object.height : null, kind: typeof object.kind === "string" ? object.kind : null });
          for (const entry of Object.values(object)) visit(entry, depth + 1);
        };
        type Node = { id?: unknown; key?: unknown; children?: unknown[]; component?: { type?: string; value?: unknown; dataAttributes?: Record<string, string> | null } };
        const records = (rendered?.nodes ?? []) as Node[];
        const nodeKey = (id: unknown) => JSON.stringify(id, bigint);
        const byId = new Map(records.map((node) => [nodeKey(node.id), node]));
        const laneRoot = records.find((node) => node.key === "framework.scene.canvas2d.layers");
        const textParts: string[] = [];
        const stack = [...(laneRoot?.children ?? [])].reverse();
        let missingNodes = 0;
        while (stack.length && textParts.length < 4096) {
          const node = byId.get(nodeKey(stack.pop()));
          if (!node) { missingNodes++; continue; }
          if (node.component?.type === "text" && typeof node.component.value === "string") textParts.push(packedTextLeaf(node.component.value, node.component.dataAttributes));
          for (let index = (node.children?.length ?? 0) - 1; index >= 0; index--) stack.push(node.children![index]);
        }
        const laneText = textParts.join("");
        let laneParseError: string | undefined;
        if (laneRoot && !missingNodes && !stack.length) {
          try { visit(JSON.parse(laneText)); } catch (error) { laneParseError = error instanceof Error ? error.message : String(error); }
        }
        const nodeEvidence = records.slice(0, 20).map((node) => ({ key: node.key, type: node.component?.type, children: node.children?.length ?? 0, textLength: typeof node.component?.value === "string" ? node.component.value.length : undefined, chunks: Object.entries(node.component?.dataAttributes ?? {}).map(([key, value]) => ({ key, length: value.length })) }));
        const imageEvidence = images.slice(0, 8).map((image) => ({ kind: image.kind, scheme: image.url.match(/^([^:]+):/)?.[1] ?? null, mime: image.url.match(/^data:([^;,]+)/)?.[1] ?? null, width: image.width, height: image.height, urlLength: image.url.length, exactInput: image.url === frameData }));
        const image = images.find((entry) => entry.url.startsWith("data:image/"));
        let pixelComparison: { inputWidth: number; inputHeight: number; outputWidth: number; outputHeight: number; maxChannelDifference: number; meanChannelDifference: number; alphaExact: boolean; tolerance: number; matches: boolean } | undefined;
        let pixelError: string | undefined;
        if (image) {
          try {
            const pixels = async (url: string) => {
              const response = await fetch(url);
              if (!response.ok) throw Error("Image data URL refused");
              const bitmap = await createImageBitmap(await response.blob());
              try {
                const canvas = document.createElement("canvas"); canvas.width = bitmap.width; canvas.height = bitmap.height;
                const context = canvas.getContext("2d", { willReadFrequently: true });
                if (!context) throw Error("Native Canvas 2D unavailable");
                context.drawImage(bitmap, 0, 0);
                return { width: bitmap.width, height: bitmap.height, bytes: context.getImageData(0, 0, bitmap.width, bitmap.height).data };
              } finally { bitmap.close(); }
            };
            const input = await pixels(frameData), output = await pixels(image.url);
            let maximum = 0, sum = 0, alphaExact = true;
            if (input.bytes.length === output.bytes.length) for (let i = 0; i < input.bytes.length; i++) {
              const difference = Math.abs(input.bytes[i] - output.bytes[i]); maximum = Math.max(maximum, difference); sum += difference;
              if (i % 4 === 3 && difference !== 0) alphaExact = false;
            }
            const tolerance = 2;
            const matches = input.width === 16 && input.height === 16 && output.width === 16 && output.height === 16 && input.bytes.length === output.bytes.length && maximum <= tolerance && alphaExact;
            pixelComparison = { inputWidth: input.width, inputHeight: input.height, outputWidth: output.width, outputHeight: output.height, maxChannelDifference: maximum, meanChannelDifference: input.bytes.length ? sum / input.bytes.length : 0, alphaExact, tolerance, matches };
          } catch (error) { pixelError = error instanceof Error ? error.message : String(error); }
        }
        const media = await renderSurface("editor-jpeg-media", "editor-jpeg-media", "remodeling.play.media", viewState);
        const mediaText = JSON.stringify(media.nodes, bigint);
        const streams = [...new Set(Array.from(mediaText.matchAll(/remodeling-media\.stream\.([a-z0-9-]+)/g), (match) => match[1]))];
        const mediaMatches = streams.length === 1 && mediaText.includes(args.name) && /1\s+frames/i.test(mediaText);
        for (let attempt = 0; pendingTypedAcks.length && attempt < 1024; attempt++) await poll("editor-jpeg-typed-result-ack");
        if (pendingTypedAcks.length) throw Error("JPEG typed result acknowledgements did not settle");
        const pixelsMatch = pixelComparison?.matches === true;
        const issue = !image ? (rendered?.settlement.exhausted ? "render-settlement-pending" : !laneRoot || missingNodes || stack.length || laneParseError ? "rendered-lane-incomplete" : "rendered-image-absent") : !pixelsMatch ? "rendered-image-pixels-unverified" : !mediaMatches ? "media-row-mismatch" : null;
        return JSON.parse(JSON.stringify({ ok: issue === null, appId, captured, receipts, turns, frames, typedAcks, invocationResult, fixture: { name: args.name, bytes: 801, sha256: "3cafb1f9cf4f1ac372f1740dfc1b018ce389e502fd8285bfe0481d1698471119", width: 16, height: 16 }, committedExactPayload: ops.includes(frameData.split(",")[1]), issue, imageEvidence, renderedSettlement: rendered?.settlement, nodeEvidence, laneBytes: new TextEncoder().encode(laneText).length, laneParseError, missingNodes, pixelComparison, pixelError, streams, mediaMatches }, bigint));
      }
      let close: unknown;
      if (editorMode === "editor-close" || emptyClose) {
        for (let attempt = 0; pendingTypedAcks.length && attempt < 1024; attempt++) await poll("editor-typed-result-ack");
        if (pendingTypedAcks.length) throw Error("Typed result acknowledgements did not settle");
        let turn = await poll("normal-instance-close", { kind: "instance-close", payload: { kind: "close", lifetime: captured.lifetime, requestSequence: 2 } });
        for (let attempt = 0; !turn.lifecycleReceipt && attempt < 8192; attempt++) turn = await poll("normal-close-continuation");
        const accepted = decodeActorInstanceLifecycle(turn.lifecycleReceipt);
        if (accepted.kind !== "accepted" || accepted.requestSequence !== 2 || !actorInstanceLifetimeEquals(accepted.lifetime, captured.lifetime)) throw Error("No matching close acceptance");
        turn = await poll("normal-close-ack", { kind: "instance-lifecycle-ack", payload: { kind: "ack", receipt: accepted } });
        for (let attempt = 0; (!turn.lifecycleReceipt || decodeActorInstanceLifecycle(turn.lifecycleReceipt).kind !== "retired") && attempt < 8192; attempt++) turn = await poll("normal-retirement-continuation");
        const retired = decodeActorInstanceLifecycle(turn.lifecycleReceipt);
        if (retired.kind !== "retired" || retired.requestSequence !== 2 || retired.closeGeneration !== accepted.closeGeneration || !actorInstanceLifetimeEquals(retired.lifetime, captured.lifetime)) throw Error("No matching close retirement");
        if (emptyClose || closeVariant) return JSON.parse(JSON.stringify({ ok: true, phase: "retired-awaiting-host-witness", appId, captured, accepted, retired, receipts, turns, frames, typedAcks, closeClockGaps, sourceClosed: false }, bigint));
        progress("normal-source-close"); try { close = await guest.closeOriginal(); } finally { await Promise.all(returns.splice(0)); } if (!(close as { sourceClosed?: boolean }).sourceClosed) throw Error("Normal source closure incomplete"); await owner.returnClosed(admission, true);
      }
      return JSON.parse(JSON.stringify({ ok: true, appId, captured, receipts, turns, frames, typedAcks, closeClockGaps, invocationResult, ops, renderedNodes: rendered?.nodes, close }, bigint));
    }
    const { patchReceipt, patch, nodes } = await renderSurface("viewer-model", "remodeling.view.scene3d/model", "remodeling.view.model", { locale: "en", terminology: "native" });
    if (!JSON.stringify(nodes, bigint).includes("remodeling-result")) throw Error("Expected Remodel viewer model node: " + JSON.stringify(nodes, bigint).slice(0, 4500));
    return JSON.parse(JSON.stringify({ ok: true, appId, captured, patchReceipt, patch, nodes, receipts, turns }, bigint));
  } catch (error) {
    return JSON.parse(JSON.stringify({ ok: false, phase, message: error instanceof Error ? error.stack : String(error), closeClockGaps, checkpoints: orbitCheckpoints.slice(-8), detail: error instanceof Error ? error.cause ?? (error as Error & { originalCall?: unknown }).originalCall : error, finalizeEvidence, receipts, turns, frames: compactMode ? [] : frames, typedAcks, jobs: jobRows, mediaRequests, aviDelivered, aviFrameProgress, typedPages: typedPages.slice(-32) }, bigint));
  }
}
