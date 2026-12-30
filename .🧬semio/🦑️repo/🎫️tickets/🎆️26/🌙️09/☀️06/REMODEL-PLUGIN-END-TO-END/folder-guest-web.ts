/** 🧪 Ticket-only mounted browser guest probe of the native folder admission and cancellation exchange. */
import { createRestoreHostTiming } from "./restore-host-timing.ts";
import { rendererOriginalWorkStock } from "../../../../../../../🧰️framework/🔨️modules/🖼️canvas/🧵️renderer-work/🟦️.ts";
import { decodePackValue, encodePackValue } from "../../../../../../../🧰️framework/🔨️modules/🎁️packs/🟦️.ts";
import { decodeActorInstanceLifecycle } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🚪️lifetime/🟦️.ts";
import { DEFAULT_SHARD_BUDGET } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🧵️shard-runtime/🟦️.ts";
import { continueOpeningTurns } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🚚️more-work-drive/🟦️.ts";
import { shellFolderArchiveReplyBytes } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";
import { shellFrameBytes } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";
import { drainTypedOperationBatches, drainTypedOperationTurns, typedOperationAcknowledgements, typedOperationResult, wireTurnStatusTag } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";
import { documentArchiveLoadReplyV1, nextArchivePollTurnV1 } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🗃️archive-load-host/🟦️.ts";
import { TypedOperationRouter, consumeTypedOperationEffects } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📬️typed-result/🟦️.ts";
import { yieldPluginUiContinuation } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/⏩️continuation-yield/🟦️.ts";
import { PLUGIN_OPERATION_DRAIN_BUDGET } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🏁️operation-completion/🟦️.ts";
import { createShardCommandIngressPages } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/📜️wire/🟦️.ts";
import { decodeAppFrame } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🎞️frame-codec/🟦️.ts";
import { encodeAppCommand } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🎛️command-codec/🟦️.ts";
import { decodeFolderArchiveLoadReplyV1, encodeDocumentArchiveBytes, encodeFolderArchiveLoadRequestV1, folderArchiveLoadOperationV1, type AppCommandValue, type FolderArchiveLoadRequestV1 } from "@semio-tech/framework/wire-contracts";

/** 🎟️ Mounts one guest, admits a bounded memberless source, then cancels its original pages. */
export async function run(bridgePath: string, drainMode: "interleaved" | "continuous" = "interleaved", timingEnabled = false) {
  const timing = createRestoreHostTiming(timingEnabled);
  if (timingEnabled) (globalThis as typeof globalThis & { __folderProbeTiming?: () => unknown }).__folderProbeTiming = () => timing.snapshot();
  const startedAt = performance.now();
  const current = (phase: string, detail: Record<string, unknown> = {}) => { const event = { phase, elapsedMs: Math.round(performance.now() - startedAt), ...detail }; (globalThis as typeof globalThis & { __folderProbeCurrent?: unknown }).__folderProbeCurrent = JSON.parse(JSON.stringify(event, (_key, value) => typeof value === "bigint" ? value.toString() : value)); return event; };
  const record = (phase: string, detail: Record<string, unknown> = {}) => console.debug("[folder-probe] " + JSON.stringify(current(phase, detail), (_key, value) => typeof value === "bigint" ? value.toString() : value));
  const sample = (n: number) => n < 4 || (n > 0 && (n & (n - 1)) === 0);
  record("activation", { step: "start" });
  const owner = rendererOriginalWorkStock(), admission = await owner.admit(), returned: Promise<unknown>[] = [], held: unknown[] = [];
  const { createActorApi } = await import(new URL(bridgePath, import.meta.url).href);
  const guest = await createActorApi("folder-wire-ticket-probe", 1n, admission, () => BigInt(Math.floor(performance.now() * 1000)), {
    succeed: () => owner.succeed(admission),
    receipt: (value: Parameters<typeof owner.receive>[1]) => { returned.push(owner.receive(admission, value)); },
    hold: (value: Parameters<typeof owner.hold>[1]) => { held.push(value); returned.push(owner.hold(admission, value)); },
  }, async (url: string) => WebAssembly.compileStreaming(fetch(url)));
  const instance = 1;
  const router = new TypedOperationRouter((code, message) => { throw Error(`${code}: ${message}`); }, (token) => record("typed-diagnostic", { token }), (_receiver, error) => { throw error; }, () => false);
  const mountedCall = router.open("folder-probe:mounted", true);
  let activeCall = mountedCall, activePhase = "activation", moreWork = false, nextWake: number | null = null, drainCount = 0;
  let lastTurn: Record<string, unknown> = {};
  const acknowledgements: ReturnType<typeof typedOperationAcknowledgements> = [];
  const pendingFrames: ReturnType<typeof decodeAppFrame>[] = [];
  const pendingFolderReplies: Uint8Array[] = [];
  const poll = async (event?: object, commandPage?: Parameters<typeof guest.poll>[1], phase = activePhase) => {
    let result;
    const endPoll = timing.start(phase, "poll");
    try { result = await guest.poll([...acknowledgements.splice(0), ...(event ? [event] : [])], commandPage, undefined, DEFAULT_SHARD_BUDGET); }
    finally {
      endPoll();
      const endSettlement = timing.start(phase, "settlement");
      try { await Promise.all(returned.splice(0)); } finally { endSettlement(); }
    }
    const endDispatch = timing.start(phase, "dispatch");
    try {
    if (held.length) throw Error("guest retained unreturned work");
    if (result.uiPatches.length || result.uiPatchReceipt) throw Error("folder probe cannot accept or acknowledge an unexpected UI patch");
    const pages = result.effects.map(typedOperationResult).filter(page => page !== null);
    const acks = typedOperationAcknowledgements(result);
    if (acks.length !== pages.length) throw Error("folder probe lacks the receiver for a typed-operation acknowledgement");
    await activeCall.accept(result.effects);
    for (const effect of consumeTypedOperationEffects(result.effects, activeCall)) {
      const frame = shellFrameBytes(effect, instance);
      if (frame) { pendingFrames.push(decodeAppFrame(frame)); if (pendingFrames.length > 4096) throw Error("folder probe frame custody exceeded"); continue; }
      const folderReply = shellFolderArchiveReplyBytes(effect, instance);
      if (folderReply) { pendingFolderReplies.push(folderReply); if (pendingFolderReplies.length > 32) throw Error("folder probe reply custody exceeded"); continue; }
      if (effect.tag === "typed-operation-terminal-seen") { record("typed-operation", { tag: effect.tag }); continue; }
      throw Error(`folder probe cannot dispatch host effect ${String(effect.tag)}`);
    }
    acknowledgements.push(...acks);
    moreWork = wireTurnStatusTag(result.status) === "more-work";
    nextWake = result.nextWake ?? null;
    lastTurn = { status: wireTurnStatusTag(result.status), ingress: result.commandIngress?.tag, effects: result.effects.length, patches: result.uiPatches.length, nextWake };
    return result;
    } finally { endDispatch(); }
  };
  const settleAcknowledgements = async (phase = activePhase) => { for (let count = 0; acknowledgements.length; count++) { if (count >= 4096) throw Error("folder probe acknowledgement settlement exceeded"); await poll(undefined, undefined, phase); } };
  let lane: Promise<void> = Promise.resolve();
  const withCall = <T>(label: string, adopts: boolean, run: () => Promise<T>, phase = "other"): Promise<T> => {
    const endQueue = timing.start(phase, "queue");
    const scheduled = lane.then(async () => {
      endQueue();
      const endLane = timing.start(phase, "lane");
      const previous = activeCall, previousPhase = activePhase, call = router.open(label, adopts); activeCall = call; activePhase = phase;
      try { const result = await run(); await settleAcknowledgements(); const fault = call.takeFault(); if (fault !== null) throw Error(fault); return result; }
      finally { activeCall = previous; activePhase = previousPhase; try { call.close(); } finally { endLane(); } }
    });
    lane = scheduled.then(() => undefined, () => undefined);
    return scheduled;
  };
  const pumpOperation = async () => {
    if (!moreWork && acknowledgements.length === 0) return;
    await withCall("folder-probe:operation-drain", false, async () => {
      await settleAcknowledgements();
      if (!moreWork) return;
      const outcome = await drainTypedOperationTurns(1, () => true, async () => { await poll(); await settleAcknowledgements(); return { status: moreWork ? "more-work" : "idle", nextWake }; }, yieldPluginUiContinuation);
      const detail = { count: ++drainCount, polls: outcome.polls, stopped: outcome.stopped, moreWork, lastTurn };
      if (sample(drainCount)) record("drain", detail); else current("drain", detail);
    }, "drain");
  };
  let drainStopped = false, drainRearmed = false, drainTask: Promise<void> | undefined, drainFailure: unknown;
  const armContinuousDrain = () => {
    if (drainMode !== "continuous" || drainStopped || !moreWork) return;
    if (drainTask) { drainRearmed = true; return; }
    drainTask = (async () => {
      do {
        drainRearmed = false;
        const outcome = await drainTypedOperationBatches(PLUGIN_OPERATION_DRAIN_BUDGET, () => !drainStopped && moreWork, () => withCall("folder-probe:continuous-drain", false, async () => {
          await settleAcknowledgements();
          if (moreWork && !drainStopped) await poll();
          await settleAcknowledgements();
          const detail = { count: ++drainCount, moreWork, lastTurn };
          if (sample(drainCount)) record("drain", detail); else current("drain", detail);
          return { status: moreWork && !drainStopped ? "more-work" : "idle", nextWake };
        }, "drain"), yieldPluginUiContinuation);
        record("drain", { step: "batch-stopped", polls: outcome.polls, stopped: outcome.stopped, moreWork, lastTurn });
      } while (!drainStopped && drainRearmed && moreWork);
    })().catch(error => { drainFailure = error; }).finally(() => { drainTask = undefined; if (drainRearmed && !drainStopped && drainFailure === undefined && moreWork) armContinuousDrain(); });
  };
  const checkDrain = () => { if (drainFailure !== undefined) throw drainFailure; };
  let turn = await poll({ kind: "instance-open", payload: { purpose: { tag: "ordinary" }, instance, activationGeneration: 1n, requestSequence: 1, appId: "s.remodel.remodeling@1/*#editor", actor: "local", config: [], assets: [], capabilities: [], quotas: Array.from(encodePackValue({})) } });
  turn = await continueOpeningTurns(turn, () => !turn.lifecycleReceipt, () => poll());
  const captured = decodeActorInstanceLifecycle(turn.lifecycleReceipt);
  if (captured.kind !== "captured" || captured.lifetime.instanceId !== instance) throw Error("instance capture mismatch");
  await poll({ kind: "instance-lifecycle-ack", payload: { kind: "ack", receipt: captured } });
  record("activation", { step: "captured-and-acknowledged" });
  const exchange = async (request: FolderArchiveLoadRequestV1) => {
    const action = request.action.kind;
    if (action !== "page") record(action, { step: "start", sequence: request.key.sequence });
    const event = { kind: "folder-archive-load", payload: { instance, request: encodeFolderArchiveLoadRequestV1(request) } };
    let offer = true;
    for (let attempt = 0; attempt < 4096; attempt++) {
      current(action, { step: "awaiting-turn", sequence: request.key.sequence, attempt, ...(request.action.kind === "page" ? { offset: request.action.offset, pageBytes: request.action.bytes.length } : {}) });
      const result = await poll(offer ? event : undefined, undefined, action);
      offer = false;
      const payloads = pendingFolderReplies.splice(0);
      if (payloads.length > 1) throw Error("duplicate folder reply");
      if (!payloads.length) { if (attempt > 0 && sample(attempt)) record(action, { step: "waiting-for-reply", sequence: request.key.sequence, attempt }); continue; }
      const answer = decodeFolderArchiveLoadReplyV1(request, payloads[0]);
      if (answer === null) throw Error("foreign folder reply");
      if (answer.kind !== "pending") { if (action !== "page") record(action, { step: "reply", sequence: request.key.sequence, attempt, reply: answer.kind }); return answer; }
      if (attempt > 0 && sample(attempt)) record(action, { step: "pending", sequence: request.key.sequence, attempt });
      offer = true;
    }
    record(action, { step: "exhausted", sequence: request.key.sequence, attempts: 4096 });
    throw Error(`folder ${action} reply did not settle`);
  };
  const source = new Uint8Array([1, 1, 65, 1, 66, 0]);
  const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", source));
  const begin: FolderArchiveLoadRequestV1 = { key: { instance, activation: 0n, lifetime: 0n, sequence: 1n }, action: { kind: "begin", seal: { bytes: source.length, sha256: digest }, document: "ticket-probe", schema: "remodeling.scene" } };
  const admitted = await exchange(begin);
  if (admitted.kind !== "admitted") throw Error("guest refused bounded folder begin: " + admitted.kind);
  const key = { ...begin.key, activation: admitted.activation, lifetime: admitted.lifetime };
  let offset = 0;
  while (offset < source.length) {
    const receipt = await exchange({ key, action: { kind: "page", offset, bytes: source.subarray(offset) } });
    if (receipt.kind !== "received") throw Error("guest refused bounded page: " + receipt.kind);
    offset = receipt.through;
  }
  const verified = await exchange({ key, action: { kind: "finish" } });
  if (verified.kind !== "verified") throw Error("guest did not verify bounded source: " + verified.kind);
  const cancelled = await exchange({ key, action: { kind: "cancel" } });
  if (cancelled.kind !== "closed") throw Error("guest did not close folder custody: " + cancelled.kind);
  let seq = 10;
  const command = async (value: AppCommandValue, pollAttempt?: number) => withCall("folder-probe:command", true, async () => {
    const name = Object.keys(value)[0] ?? "unknown";
    const phase = name === "PollDocumentArchiveLoad" ? "poll" : name === "AcknowledgeDocumentArchiveLoad" ? "ack" : name === "ReadDocumentArchive" ? "read" : name;
    const sampled = pollAttempt === undefined || sample(pollAttempt);
    if (sampled) record(phase, { step: "command-start", name, sequence: seq, pollAttempt }); else current(phase, { step: "command-start", name, sequence: seq, pollAttempt });
    const frames: ReturnType<typeof decodeAppFrame>[] = pendingFrames.splice(0), raw = encodeAppCommand(value);
    const pages = createShardCommandIngressPages({ owner: BigInt(instance), generation: 1n, commandIndex: 0, commandCount: 1, instance, seq: BigInt(seq), command: raw });
    const accept = (result: Awaited<ReturnType<typeof poll>>) => {
      frames.push(...pendingFrames.splice(0));
      if (result.commandIngress.tag === "fault") { record(phase, { step: "ingress-fault", name, sequence: seq, ingress: result.commandIngress }); throw Error(`archive ${name} command ingress fault: ${JSON.stringify(result.commandIngress, (_key, value) => typeof value === "bigint" ? value.toString() : value)}`); }
      return result.commandIngress.tag;
    };
    let status = "";
    for (const page of pages) status = accept(await poll(undefined, page));
    let attempts = 0;
    for (; status !== "command-complete" && attempts < 8192; attempts++) { const detail = { step: "command-wait", name, sequence: seq, pollAttempt, attempts, ingress: status, lastTurn, frameKinds: frames.slice(-8).map(frame => Object.keys(frame)[0]) }; if (sample(attempts) && (sampled || attempts >= 256)) record(phase, detail); else current(phase, detail); status = accept(await poll()); }
    if (status !== "command-complete") { record(phase, { step: "command-exhausted", name, sequence: seq, pollAttempt, attempts, ingress: status, lastTurn, frameKinds: frames.slice(-8).map(frame => Object.keys(frame)[0]) }); throw Error(`archive ${name} command ${seq} did not complete after ${attempts} continuations (ingress ${status})`); }
    await settleAcknowledgements(); frames.push(...pendingFrames.splice(0));
    if (sampled) record(phase, { step: "command-complete", name, sequence: seq, pollAttempt, attempts, ingress: status, frameKinds: frames.slice(-8).map(frame => Object.keys(frame)[0]) });
    const refusal = frames.find(frame => "Error" in frame && frame.Error.in_reply_to === seq);
    if (refusal && "Error" in refusal) { const bytes = Uint8Array.from(refusal.Error.fault); let detail: unknown; try { detail = decodePackValue(bytes); } catch { detail = new TextDecoder().decode(bytes); } record(phase, { step: "command-refused", name, sequence: seq, detail }); throw Error(`archive ${name} command ${seq} refused: ${JSON.stringify(detail, (_key, value) => typeof value === "bigint" ? value.toString() : value)}`); }
    seq++;
    return frames;
  }, timingEnabled ? ("PollDocumentArchiveLoad" in value ? "poll" : "AcknowledgeDocumentArchiveLoad" in value ? "ack" : "ReadDocumentArchive" in value ? "read" : "other") : "other");
  const restore = async (archive: Uint8Array, sequence: bigint, document: string) => {
    drainStopped = false;
    let failed = false;
    try {
    const started = performance.now();
    record("restore", { step: "start", bytes: archive.length, sequence });
    const sha256 = new Uint8Array(await crypto.subtle.digest("SHA-256", archive));
    if (timingEnabled) (globalThis as typeof globalThis & { __folderProbeArchiveDigest?: string }).__folderProbeArchiveDigest = Array.from(sha256, (byte) => byte.toString(16).padStart(2, "0")).join("");
    const request: FolderArchiveLoadRequestV1 = { ...begin, key: { ...begin.key, sequence }, action: { kind: "begin", seal: { bytes: archive.length, sha256 }, document, schema: "remodeling.scene" } };
    const admitted = await exchange(request);
    if (admitted.kind !== "admitted") throw Error("archive not admitted: " + admitted.kind);
    const key = { ...request.key, activation: admitted.activation, lifetime: admitted.lifetime };
    let frontier = 0;
    while (frontier < archive.length) {
      const end = Math.min(frontier + 4096, archive.length);
      const receipt = await exchange({ key, action: { kind: "page", offset: frontier, bytes: archive.subarray(frontier, end) } });
      if (receipt.kind !== "received" || receipt.through <= frontier || receipt.through > end) {
        return { ok: false as const, frontier, end, size: archive.length, receipt, cancellation: (await exchange({ key, action: { kind: "cancel" } })).kind };
      }
      frontier = receipt.through;
      if (frontier === archive.length || frontier % (4096 * 256) === 0) record("page", { step: "received", frontier, bytes: archive.length, sequence });
    }
    const uploadedMs = performance.now() - started;
    const verified = await exchange({ key, action: { kind: "finish" } });
    if (verified.kind !== "verified") throw Error("archive failed verification: " + verified.kind);
    const published = await exchange({ key, action: { kind: "publish" } });
    if (published.kind !== "submitted") throw Error("archive not submitted: " + published.kind);
    await settleAcknowledgements("publish");
    armContinuousDrain();
    const operation = folderArchiveLoadOperationV1(key);
    if (operation === null) throw Error("invalid folder operation");
    let outcome = "";
    for (let attempt = 0; attempt < 8192; attempt++) {
      checkDrain();
      if (drainMode === "interleaved") await pumpOperation();
      const pollSeq = seq, frames = await command({ PollDocumentArchiveLoad: { seq, operation } }, attempt);
      checkDrain();
      armContinuousDrain();
      const status = documentArchiveLoadReplyV1(frames, pollSeq);
      if (!status || !("DocumentArchiveLoad" in status)) throw Error(`archive PollDocumentArchiveLoad command ${pollSeq} had no matching status`);
      if (status && "DocumentArchiveLoad" in status) {
        if (status.DocumentArchiveLoad.status.operation !== operation) throw Error("folder operation changed");
        outcome = status.DocumentArchiveLoad.status.state;
        if (sample(attempt) || outcome === "ready" || outcome === "fault" || outcome === "cancelled") record("poll", { step: "operation-status", attempt, operation, outcome, completed: status.DocumentArchiveLoad.status.completed, total: status.DocumentArchiveLoad.status.total, lastTurn });
        if (outcome === "fault") {
          const fault = status.DocumentArchiveLoad.status.fault;
          let detail: unknown;
          const bytes = Uint8Array.from(fault);
          try { detail = decodePackValue(bytes); } catch { detail = new TextDecoder().decode(bytes); }
          throw Error("archive terminal fault: " + JSON.stringify(detail, (_key, value) => typeof value === "bigint" ? value.toString() : value));
        }
        if (outcome === "ready" || outcome === "cancelled") break;
        if (outcome === "pending" || outcome === "running") {
          const endPause = timing.start("poll", "pause");
          try { await nextArchivePollTurnV1(); } finally { endPause(); }
        }
      }
    }
    if (outcome !== "ready") throw Error("archive load terminal: " + outcome);
    const readyMs = performance.now() - started;
    const ackSeq = seq, ack = await command({ AcknowledgeDocumentArchiveLoad: { seq, operation } });
    if (!ack.some(frame => "Done" in frame && frame.Done.in_reply_to === ackSeq)) throw Error("archive load acknowledgment missing");
    const readSeq = seq, read = await command({ ReadDocumentArchive: { seq } });
    const found = read.find(frame => "DocumentArchive" in frame && frame.DocumentArchive.in_reply_to === readSeq);
    if (!found || !("DocumentArchive" in found)) throw Error("loaded archive readback missing");
    const readback = encodeDocumentArchiveBytes(found.DocumentArchive.archive);
    if (readback.length !== archive.length || !readback.every((byte, index) => byte === archive[index])) throw Error("loaded archive or history changed");
    checkDrain();
    record("read", { step: "verified", bytes: readback.length });
    return { ok: true as const, frontier, size: archive.length, finish: verified.kind, publish: published.kind, outcome, readbackBytes: readback.length, uploadedMs, readyMs };
    } catch (error) { failed = true; throw error; } finally { drainStopped = true; await drainTask; if (!failed) checkDrain(); }
  };
  const frontierResponse = await fetch("/frontier-archive");
  if (frontierResponse.ok) {
    const document = frontierResponse.headers.get("semio-folder-document");
    if (!document) throw Error("captured archive document identity is missing");
    return restore(new Uint8Array(await frontierResponse.arrayBuffer()), 4n, document);
  }
  const smallResponse = await fetch("/small-archive");
  if (!smallResponse.ok) throw Error("small archive unavailable");
  const small = new Uint8Array(await smallResponse.arrayBuffer());
  if (small.length !== 155502) throw Error("small archive extent differs");
  const smallResult = await restore(small, 3n, "01a2b394-7480-78b3-b49c-665fab1c7317");
  if (!smallResult.ok) throw Error("small archive page refused at " + smallResult.frontier);
  const response = await fetch("/large-archive");
  if (!response.ok) throw Error("reconstruction archive unavailable");
  const large = new Uint8Array(await response.arrayBuffer());
  if (large.length !== 8764628) throw Error("reconstruction archive extent differs");
  const largeDigest = new Uint8Array(await crypto.subtle.digest("SHA-256", large));
  const largeBegin: FolderArchiveLoadRequestV1 = { key: { ...begin.key, sequence: 2n }, action: { kind: "begin", seal: { bytes: large.length, sha256: largeDigest }, document: "ticket-probe", schema: "remodeling.scene" } };
  let largeResult: string;
  try { largeResult = (await exchange(largeBegin)).kind; }
  catch (error) { largeResult = "error: " + String(error); }
  if (!largeResult.includes("OwnershipLimit: encoded archive exceeds the persisted wire authority")) throw Error("unexpected large admission outcome: " + largeResult);
  return { ok: true, instance, begin: admitted.kind, received: offset, finish: verified.kind, cancel: cancelled.kind, smallBytes: smallResult.frontier, smallFinish: smallResult.finish, smallPublish: smallResult.publish, smallOutcome: smallResult.outcome, smallReadbackBytes: smallResult.readbackBytes, largeBytes: large.length, largeBegin: largeResult };
}
