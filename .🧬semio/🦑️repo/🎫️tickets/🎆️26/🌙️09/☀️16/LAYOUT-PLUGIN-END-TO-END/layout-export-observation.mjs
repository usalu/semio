/** 📡 Observes paid worker requests and exact AppChannel replies for Layout export tests. */
import { decodeAppCommand, decodeAppFrame } from "@semio-tech/framework/app-channel";
import { decodePackValue } from "@semio-tech/framework/packs";
import { shellFrameBytes } from "@semio-tech/framework/actor/wire-turn";

export async function installExportObservation(page, { attributeRequests = false, observeAdmission = true } = {}) {
  await page.addInitScript(({ attributeRequests, observeAdmission }) => {
    window.__exportProfile = { counts: {}, operations: {}, requests: {}, errors: [], observations: [], droppedObservations: 0, observing: false };
    const capture = item => {
      const profile = window.__exportProfile;
      if (!profile.observing || !observeAdmission) return;
      if (profile.observations.length >= 128) { profile.droppedObservations++; return; }
      profile.observations.push(item);
    };
    const record = (direction, message) => {
      const profile = window.__exportProfile, kind = message?.kind ?? "unknown", key = `${direction}:${kind}`;
      profile.counts[key] = (profile.counts[key] ?? 0) + 1;
      if (message?.ok === false && profile.errors.length < 10) profile.errors.push(String(message.error ?? message.fault ?? kind));
      if (kind !== "original-turn-receipt" || !message.receipt) return;
      const { input, spent, workUnitsSpent, nativeRemaining } = message.receipt;
      const op = String(input.operation), row = profile.operations[op] ??= { receipts: 0, zero: 0, work: 0, items: 0, bytes: 0, capacity: 0, released: 0 };
      row.receipts++; row.zero += Number(workUnitsSpent === 0); row.work += Number(workUnitsSpent); row.items += Number(spent.copiedItems); row.bytes += Number(spent.copiedBytes); row.capacity += Number(spent.retainedCapacityBytes); row.released += Number(spent.releasedBytes); row.epoch = String(input.epoch); row.remaining = nativeRemaining;
    };
    const WorkerBase = window.Worker;
    window.Worker = class extends WorkerBase {
      pendingRequests = new Map();
      constructor(...args) {
        super(...args);
        this.addEventListener("message", ({ data }) => {
          record("worker", data);
          if (data?.kind === "result") {
            const request = this.pendingRequests.get(data.requestId);
            if (request && observeAdmission && Array.isArray(data.value?.effects)) {
              for (const effect of data.value.effects) {
                const payload = effect?.tag === "send-message" && effect.val?.target?.tag === "shell" ? effect.val.payload : null;
                if (!payload || payload.length > 65536) continue;
                capture({ kind: "shell-effect", atMs: performance.now(), requestId: String(data.requestId), requestKind: request.kind, actor: request.actor, activation: String(request.generation ?? ""), target: Number(effect.val.target.val), payload: Array.from(payload) });
              }
            }
            this.pendingRequests.delete(data.requestId);
            if (!request || !attributeRequests) return;
            const totals = window.__exportProfile.requests;
            const row = totals[request.kind] ??= { receipts: 0, work: 0, completed: 0, maxMs: 0 };
            row.completed++;
            row.maxMs = Math.max(row.maxMs, performance.now() - request.sentAt);
          } else if (attributeRequests && data?.kind === "original-turn-receipt" && data.receipt) {
            const candidates = [...this.pendingRequests.values()].filter(request => request.actor === data.actorId &&
              (request.generation === undefined || request.generation === data.activationGeneration));
            const key = candidates.length === 1 ? candidates[0].kind : candidates.length ? "ambiguous" : "unmatched";
            const totals = window.__exportProfile.requests;
            const row = totals[key] ??= { receipts: 0, work: 0, completed: 0, maxMs: 0 };
            row.receipts++;
            row.work += Number(data.receipt.workUnitsSpent);
          }
        });
      }
      postMessage(message, ...options) {
        record("host", message);
        if ((attributeRequests || observeAdmission) && typeof message?.actorId === "string" &&
            (typeof message.requestId === "string" || Number.isSafeInteger(message.requestId))) {
          this.pendingRequests.set(message.requestId, { actor: message.actorId, generation: message.activationGeneration, kind: message.kind, sentAt: performance.now() });
        }
        const page = message?.commandPage;
        if (observeAdmission && page?.cursor && page.bytes && page.bytes.length <= 4096) {
          const c = page.cursor;
          capture({ kind: "command-page", atMs: performance.now(), requestId: String(message.requestId), actor: message.actorId, activation: String(message.activationGeneration ?? ""), cursor: { owner: String(c.owner), generation: String(c.generation), instance: c.instance, seq: String(c.seq), commandIndex: c.commandIndex, pageIndex: c.pageIndex, pageCount: c.pageCount }, bytes: Array.from(page.bytes) });
        }
        return super.postMessage(message, ...options);
      }
    };
  }, { attributeRequests, observeAdmission });
}

export function createExportAdmissionTrace(page, observeAdmission = true) {
  const admission = { commands: [], frames: [], errors: [], dropped: 0 };
  const pages = new Map();
  const drainObservations = async () => {
    if (!observeAdmission) return;
    const batch = await page.evaluate(() => {
      const profile = window.__exportProfile;
      const observations = profile.observations.splice(0);
      const dropped = profile.droppedObservations;
      profile.droppedObservations = 0;
      return { observations, dropped };
    });
    admission.dropped += batch.dropped;
    for (const observation of batch.observations) {
      try {
        if (observation.kind === "command-page") {
          const c = observation.cursor;
          const key = `${observation.actor}#${observation.activation}#${c.owner}#${c.generation}#${c.seq}#${c.commandIndex}`;
          if (c.pageCount > 64 || c.pageIndex >= c.pageCount) continue;
          if (!pages.has(key) && pages.size >= 64) { admission.dropped++; continue; }
          const entry = pages.get(key) ?? { count: c.pageCount, parts: new Map(), observation };
          entry.parts.set(c.pageIndex, Uint8Array.from(observation.bytes));
          pages.set(key, entry);
          if (entry.parts.size !== entry.count || entry.decoded) continue;
          const command = decodeAppCommand(Buffer.concat(Array.from({ length: entry.count }, (_, index) => entry.parts.get(index))));
          if (!("Command" in command)) continue;
          const invocation = decodePackValue(new Uint8Array(command.Command.command));
          const actionId = invocation?.address?.actionId ?? invocation?.address?.commandId;
          entry.decoded = true;
          if (admission.commands.length < 64) admission.commands.push({ atMs: entry.observation.atMs, actor: observation.actor, activation: observation.activation, instance: c.instance, ingressSeq: c.seq, replySeq: String(command.Command.seq), actionId: typeof actionId === "string" ? actionId : null });
        } else if (observation.kind === "shell-effect") {
          const bytes = shellFrameBytes({ tag: "send-message", val: { target: { tag: "shell", val: observation.target }, payload: Uint8Array.from(observation.payload) } }, observation.target);
          if (!bytes) continue;
          const frame = decodeAppFrame(bytes);
          const kind = Object.keys(frame)[0];
          const payload = frame[kind];
          const output = kind === "Invocation" && payload.output?.length ? decodePackValue(new Uint8Array(payload.output)) : undefined;
          const started = output && typeof output === "object" && typeof output.operationId === "string" && typeof output.generation === "string" ? { operationId: output.operationId, generation: output.generation } : undefined;
          if (admission.frames.length < 128) admission.frames.push({ atMs: observation.atMs, actor: observation.actor, activation: observation.activation, requestId: observation.requestId, requestKind: observation.requestKind, target: observation.target, kind, inReplyTo: payload?.in_reply_to == null ? null : String(payload.in_reply_to), ...(started ? { started } : {}) });
        }
      } catch (error) {
        if (admission.errors.length < 16) admission.errors.push(String(error));
      }
    }
  };
  return { admission, drainObservations };
}
