export function instrumentBimReplayWorker(source) {
  const prefix = `
const bimReplayLimit = 12 * 1024 * 1024;
let bimReplayTotal = 0, bimReplayCount = 0, bimReplayStopped = false, bimReplayPending;
const bimReplaySession = crypto.randomUUID();
const bimReplayBlobs = new Map();
const bimReplayEmit = record => {
  if (bimReplayStopped) return;
  const line = JSON.stringify({session:bimReplaySession,...record});
  if (bimReplayTotal + line.length > bimReplayLimit || ++bimReplayCount > 10000) {
    bimReplayStopped = true;
    console.debug("[BIM replay] " + JSON.stringify({session:bimReplaySession,kind:"overflow", total:bimReplayTotal, count:bimReplayCount}));
    return;
  }
  bimReplayTotal += line.length;
  console.debug("[BIM replay] " + line);
};
const bimReplayBytes = bytes => {
  let encoded = "";
  for (let at = 0; at < bytes.length; at += 32768) encoded += String.fromCharCode(...bytes.subarray(at, at + 32768));
  const text = btoa(encoded);
  let id = bimReplayBlobs.get(text);
  if (id === undefined) {
    id = bimReplayBlobs.size;
    if (text.length > bimReplayLimit - bimReplayTotal) { bimReplayEmit({kind:"overflow", total:bimReplayTotal, count:bimReplayCount}); bimReplayStopped=true; return id; }
    bimReplayBlobs.set(text, id);
    bimReplayEmit({kind:"blob", id, base64:text});
  }
  return id;
};
const bimReplayValue = value => JSON.parse(JSON.stringify(value, (_key, item) => {
  if (typeof item === "bigint") return { $bimReplayBigInt: item.toString() };
  if (item === undefined) return { $bimReplayUndefined: true };
  if (ArrayBuffer.isView(item)) return { $bimReplayBlob: bimReplayBytes(new Uint8Array(item.buffer, item.byteOffset, item.byteLength)), $bimReplayType: item.constructor.name };
  if (item instanceof ArrayBuffer) return { $bimReplayBlob: bimReplayBytes(new Uint8Array(item)), $bimReplayType: "ArrayBuffer" };
  return item;
}));
const bimReplayFail = error => { bimReplayStopped=true; console.debug("[BIM replay] " + JSON.stringify({session:bimReplaySession,kind:"capture-error",message:String(error)})); };
const bimReplayFlush = () => { try { if (bimReplayPending) { bimReplayEmit({kind:"empty-polls",value:bimReplayPending}); bimReplayPending=undefined; } } catch (error) { bimReplayFail(error); } };
const bimReplayRecord = (kind, value) => { if (bimReplayStopped) return; try { bimReplayFlush(); const encoded=bimReplayValue(value); bimReplayEmit({kind, value:encoded}); } catch (error) { bimReplayFail(error); } };
const bimReplayPoll = value => {
  if (bimReplayStopped) return;
  try {
    if (value.events.length === 0 && value.commandPage === undefined) {
      const budget = JSON.stringify(value.budget);
      if (bimReplayPending && (bimReplayPending.actorId !== value.actorId || bimReplayPending.budgetKey !== budget)) bimReplayFlush();
      if (!bimReplayPending) bimReplayPending={actorId:value.actorId,budgetKey:budget,budget:value.budget,count:0};
      if (++bimReplayPending.count >= 4096) bimReplayFlush();
    } else bimReplayRecord("poll", value);
  } catch (error) { bimReplayFail(error); }
};
setInterval(bimReplayFlush, 3000);
`;
  const replacements = [
    ["const api = await bridge.createActorApi(actorId, activationGeneration, originalAdmission,", "bimReplayRecord(\"actor-open\", {actorId, activationGeneration, originalAdmission, moduleUrl, component, guestTrace}); const api = await bridge.createActorApi(actorId, activationGeneration, originalAdmission,"],
    ["let result = await actor.api.poll(admitted, msg.commandPage, undefined, msg.budget);", "bimReplayPoll({actorId, events:admitted, commandPage:msg.commandPage, budget:msg.budget}); let result = await actor.api.poll(admitted, msg.commandPage, undefined, msg.budget);"],
    ["result = await actor.api.poll([], undefined, undefined, msg.budget);", "bimReplayPoll({actorId, events:[], commandPage:undefined, budget:msg.budget}); result = await actor.api.poll([], undefined, undefined, msg.budget);"],
    ["polls.push(await actor.api.poll(batch, undefined, undefined, result.budget));", "bimReplayPoll({actorId, events:batch, commandPage:undefined, budget:result.budget}); polls.push(await actor.api.poll(batch, undefined, undefined, result.budget));"],
    ["actor.api.resolveEffect(payload.requestId, payload.value)", "(bimReplayRecord(\"resolve-effect\", {actorId, activationGeneration, payload}), actor.api.resolveEffect(payload.requestId, payload.value))"],
    ["actor.api.rejectEffect(payload.requestId, payload.message)", "(bimReplayRecord(\"reject-effect\", {actorId, activationGeneration, payload}), actor.api.rejectEffect(payload.requestId, payload.message))"],
    ["await actor.api.startJob(msg.job, msg.jobKind, msg.input);", "bimReplayRecord(\"start-job\", {actorId, job:msg.job, jobKind:msg.jobKind, input:msg.input}); await actor.api.startJob(msg.job, msg.jobKind, msg.input);"],
    ["const step = await actor.api.stepJob(msg.job, msg.budget);", "bimReplayRecord(\"step-job\", {actorId, job:msg.job, budget:msg.budget}); const step = await actor.api.stepJob(msg.job, msg.budget);"],
    ["await actor.api.cancelJob(msg.job);", "bimReplayRecord(\"cancel-job\", {actorId, job:msg.job}); await actor.api.cancelJob(msg.job);"],
    ["await actor.api.restore(msg.state);", "bimReplayRecord(\"restore\", {actorId, state:msg.state}); await actor.api.restore(msg.state);"],
    ["reply(requestId, await actor.api.codec(msg.request), undefined, beat(\"turn-step\"));", "bimReplayRecord(\"codec\", {actorId, request:msg.request}); reply(requestId, await actor.api.codec(msg.request), undefined, beat(\"turn-step\"));"],
    ["closed = await actor.api.closeOriginal();", "bimReplayRecord(\"close-original\", {actorId, activationGeneration}); closed = await actor.api.closeOriginal();"],
    ["const chunk = await actor.api.takeSegmentedDownloadChunk(msg.instanceId, msg.operationId);", "bimReplayRecord(\"take-download\", {actorId, instanceId:msg.instanceId, operationId:msg.operationId}); const chunk = await actor.api.takeSegmentedDownloadChunk(msg.instanceId, msg.operationId);"],
    ["reply(requestId, await actor.api.checkpoint());", "bimReplayRecord(\"checkpoint\", {actorId}); reply(requestId, await actor.api.checkpoint());"],
    ["actor.api.originalSource.holdNativeRefusal(msg.refusal);", "(bimReplayRecord(\"hold-native-refusal\", {actorId:msg.actorId, refusal:msg.refusal}), actor.api.originalSource.holdNativeRefusal(msg.refusal));"],
    ["actor.api.originalSource.cancel();", "(bimReplayRecord(\"cancel-original\", {actorId:msg.actorId}), actor.api.originalSource.cancel());"],
  ];
  for (const [needle, replacement] of replacements) {
    if (source.split(needle).length !== 2) throw Error(`BIM replay hook site mismatch: ${needle}`);
    source = source.replace(needle, replacement);
  }
  return prefix + source;
}
