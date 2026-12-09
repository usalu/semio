/** 🧩️ Opens, edits and closes the actual JCO Puzzle editor through the production component bridge. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { startedTypedOperationV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏁️operation-settle/🟦️.ts";
import { readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import law from "../../../../../../../🌎️hub/🧩️compositions/🧩️puzzle/🧪️tests/🧫️fixtures/🧩️guest-io/🔣️.json" with { type: "json" };
import { KernelOriginalOperationIssuer, KernelOriginalResourcePool, optionValue, type OriginalOperationReceipt } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🟦️.ts";
import { rendererOriginalWorkStock } from "../../../../../../../🧰️framework/🔨️modules/🖼️canvas/🧵️renderer-work/🟦️.ts";
import { actorInstanceCapturedReceiptMatches, actorInstanceCloseReceiptMatches, actorInstanceLifecycleReceiptEquals, decodeActorInstanceLifecycle, type ActorInstanceLifecycleReceipt } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🚪️lifetime/🟦️.ts";
import { createShardCommandIngressPages } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/📜️wire/🟦️.ts";
import { DEFAULT_SHARD_BUDGET } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🧵️shard-runtime/🟦️.ts";
import { coerceWireBytes, scanTypedOperationPages, type TypedOperationAckEvent } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";
import { wireSpawnJob } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🟦️.ts";
import { driveSpawnedJob, spawnedJobCompletedEvent, wireJobStep } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🧵️spawned-job/🟦️.ts";
import { spawnedJobCompletion, SPAWNED_JOB_DEADLINE_MS, SPAWNED_JOB_FUEL } from "../../../../../../../🧰️framework/🔨️modules/🎠️kernel/⚡️effect/🛠️spawned-job/🟦️.ts";
import { decodeAppFrame, encodeAppCommand } from "../../../../../../../🧰️framework/📦️packages/🟦️typescript/🧾️app-channel/🟦️.ts";
import { DocumentArchiveLoadHost } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🗃️archive-load-host/🟦️.ts";
import { guestOwnedMaterial } from "./guest-owned-material.ts";
import { importPayloadChunks, importChunkArguments, importChunkWithIntegerCarriers } from "../../../../../../../🧰️framework/🔨️modules/🎠️kernel/🗄️file-open-import/🟦️.ts";
import { replayCreatedEntity, replayTranslatedObject } from "./guest-history-sqlite.ts";
import translationLaw from "./guest-translation-law.json" with { type: "json" };
import materialStockLaw from "./guest-material-stock-law.json" with { type: "json" };
import { decodePackValue, encodePackValue, packUInt, packValueToExactJson, viewContextWireValue } from "../../../../../../../🧰️framework/🔨️modules/🎁️packs/🟦️.ts";

const actor = "puzzle-js-pi";
const activationGeneration = 1n;
const instance = 73;
const appId = process.argv.slice(3).find(argument => !argument.startsWith("--")) ?? law.component.appId;
const locale = process.env.PUZZLE_LOCALE ?? law.client.locale;
assert(["en", "de"].includes(locale), "supported fixture locale required");
const materialSizedStock = process.argv.includes("--material-sized-stock");
const baseGrant = materialSizedStock
  ? { ...law.operationSource, maximumItems: materialStockLaw.maximumItems }
  : law.operationSource;
const itemTenure = Number(process.env.PUZZLE_ITEM_TENURE ?? baseGrant.maximumItems);
assert(Number.isSafeInteger(itemTenure) && itemTenure >= baseGrant.maximumItems && itemTenure <= baseGrant.maximumItems * 4);
const axisScale = (axis: string) => Number(process.env[`PUZZLE_${axis}_SCALE`] ?? 1);
const resources = { grant: { ...baseGrant, maximumItems: itemTenure, maximumCopyBytes: baseGrant.maximumCopyBytes * axisScale("COPY"), maximumCapacityBytes: baseGrant.maximumCapacityBytes * axisScale("CAPACITY"), maximumReleaseBytes: baseGrant.maximumReleaseBytes * axisScale("RELEASE") }, fuel: 1 << 27, maximumElapsedUs: BigInt(law.execution.maximumMilliseconds) * 1000n };
const tenures = 4;
const forcedSuccession = process.argv.includes("--diagnostic-one-import-succession");
const cancelMaterial = process.argv.includes("--cancel-material");
const stopMaterial = Symbol("cancel partially submitted import");
const forcedSuccessorItems = Number(process.env.PUZZLE_DIAGNOSTIC_SUCCESSOR_ITEMS ?? itemTenure);
assert(!forcedSuccession || Number.isSafeInteger(forcedSuccessorItems) && forcedSuccessorItems >= itemTenure && forcedSuccessorItems <= materialStockLaw.maximumItems);
let forcedSuccessor: typeof resources | undefined;
const grant = {
  maximumItems: baseGrant.maximumItems * tenures + (forcedSuccession ? forcedSuccessorItems : 0),
  maximumCopyBytes: resources.grant.maximumCopyBytes * tenures,
  maximumCapacityBytes: resources.grant.maximumCapacityBytes * tenures,
  maximumReleaseBytes: resources.grant.maximumReleaseBytes * tenures,
  maximumDepth: resources.grant.maximumDepth,
};
const pool = new KernelOriginalResourcePool({ ...resources, grant, fuel: resources.fuel * tenures });
const issuer = new KernelOriginalOperationIssuer(request => pool.admit(request));
const renderer = process.argv.includes("--renderer-original-stock") ? rendererOriginalWorkStock().stock : undefined;
const admission = renderer ? renderer.admit() : issuer.admit(resources);
const { createActorApi } = await import(pathToFileURL(resolve(process.argv[2])).href);
let receipts = 0;
const recentReceipts: unknown[] = [];
const api = await createActorApi(actor, activationGeneration, admission, () => process.hrtime.bigint() / 1000n, {
  receipt(value: OriginalOperationReceipt) {
    renderer?.receive(admission, value);
    receipts += 1;
    recentReceipts.push(value);
    if (recentReceipts.length > 2) recentReceipts.shift();
  },
  hold(fault: unknown) {
    renderer?.hold(admission, fault);
    console.error("[DEBUG] Original return held", fault);
  },
  succeed() {
    const successor = renderer ? renderer.succeed(admission) : issuer.admit(forcedSuccessor ?? resources);
    forcedSuccessor = undefined;
    console.error(`[DEBUG] Kernel admitted finite successor stock ${successor.operation}`);
    return successor;
  },
}, async (url: string) => WebAssembly.compile(await readFile(new URL(url))), null, process.env.PUZZLE_GUEST_TRACE !== undefined);
function requestDiagnosticSuccession() {
  const source = api.originalSource;
  const previous = source.tenure;
  const { operation, generation } = source;
  assert(!renderer && !Object.hasOwn(source, "lowWater"), "single diagnostic trigger uses finite fixture stock");
  forcedSuccessor = { ...resources, grant: { ...resources.grant, maximumItems: forcedSuccessorItems } };
  Object.defineProperty(source, "lowWater", { configurable: true, get: () => true });
  console.error("[DEBUG] Forced stock trigger", String(previous), source.retainedRemaining.maximumItems, forcedSuccessorItems);
  return (admitted: boolean) => {
    assert(Reflect.deleteProperty(source, "lowWater"));
    forcedSuccessor = undefined;
    if (!admitted) return;
    assert.equal(source.operation, operation);
    assert.equal(source.generation, generation);
    console.error("[DEBUG] Forced stock result", String(previous), String(source.tenure), String(operation), String(generation), source.retainedRemaining.maximumItems);
    assert(source.tenure > previous, "guest admits the finite successor");
  };
}
const shape = DEFAULT_SHARD_BUDGET;
const wake = { kind: "wake" };
const operationAcks: TypedOperationAckEvent[] = [];
const operationFaults: string[] = [];
const loadEffects: { pack: Uint8Array; spr: Uint8Array }[] = [];
const operationCompletions = new Map<bigint, readonly number[]>();
const spawnedJobs = new Map<bigint, ReturnType<typeof wireSpawnJob>["spawnJob"]>();
const finishedJobs = new Set<bigint>();
let resultPages = 0;
const observedFrames = new Map<string, number>();
const unsolicitedFaults: unknown[] = [];
let closePolls: number | undefined;

async function poll(events: readonly unknown[], page?: unknown) {
  const closePoll = closePolls === undefined ? undefined : ++closePolls;
  const result = await api.poll(events, page, undefined, shape).catch((error: unknown) => {
    if (closePoll !== undefined) console.error(`[DEBUG] Close poll ${closePoll} refused for ${events.map(event => (event as { kind?: string })?.kind).join(",") || "no events"}`);
    throw error;
  });
  if (closePoll !== undefined && (closePoll <= 4 || closePoll % 64 === 0)) {
    const receipt = result.lifecycleReceipt ? decodeActorInstanceLifecycle(result.lifecycleReceipt).kind : "none";
    console.error(`[DEBUG] Close poll ${closePoll} returned ${result.status.tag}, receipt ${receipt}, deferred ${result.deferredEvents ?? 0}, effects ${result.effects.length}, nextWake ${String(result.nextWake ?? null)}`);
    if (closePoll === 64 || closePoll === 128) console.error(`[DEBUG] Close result ${JSON.stringify(result, (_, value) => typeof value === "bigint" ? String(value) : value instanceof Uint8Array ? `bytes:${value.length}` : value).slice(0, 3000)}`);
    if (closePoll % 64 === 0) { const source = api.originalSource as unknown as { lowWater: boolean; outstanding: boolean; cancelled: boolean; retainedRemaining: unknown; fuelRemaining: number; deadlineUs: bigint; tenure: bigint }; console.error(`[DEBUG] Close source lowWater=${source.lowWater} outstanding=${source.outstanding} cancelled=${source.cancelled} tenure=${source.tenure} fuel=${source.fuelRemaining} remaining=${JSON.stringify(source.retainedRemaining)} deadlineInUs=${source.deadlineUs - process.hrtime.bigint() / 1000n}`); }
  }
  assert(["idle", "more-work"].includes(result.status.tag), JSON.stringify(result.status, (_, value) => typeof value === "bigint" ? String(value) : value));
  assert.equal(result.uiPatches.length, 0);
  const operation = scanTypedOperationPages(result.effects);
  for (const typed of operation.pages) assert.equal(typed.token.receiver, instance);
  operationAcks.push(...operation.acknowledgements);
  operationFaults.push(...operation.faults);
  resultPages += operation.pages.length;
  const frames = operation.kept.flatMap(effect => {
    if (effect.tag === "load-document" || effect.tag === "load-operation-document") {
      const value = effect.val as { docPack: unknown; spr: unknown };
      loadEffects.push({ pack: coerceWireBytes(value.docPack), spr: coerceWireBytes(value.spr) });
      return [];
    }
    if (effect.tag === "spawn-job") {
      const { spawnJob } = wireSpawnJob(effect);
      if (!finishedJobs.has(spawnJob.job)) spawnedJobs.set(spawnJob.job, spawnJob);
      return [];
    }
    if (effect.tag !== "send-message") return [];
    const value = effect.val as { target: { tag: string; val: number }; payload: Uint8Array };
    if (value.target.tag !== "shell" || Number(value.target.val) !== instance) return [];
    const frame = decodeAppFrame(value.payload);
    const kind = Object.keys(frame)[0]!;
    observedFrames.set(kind, (observedFrames.get(kind) ?? 0) + 1);
    if ("Error" in frame && unsolicitedFaults.length < 8) unsolicitedFaults.push(frame.Error);
    if ("OperationCompleted" in frame) operationCompletions.set(frame.OperationCompleted.operation, frame.OperationCompleted.history_patch);
    return [frame];
  });
  return { ...result, frames };
}

function continueTurn() {
  return operationAcks.shift() ?? wake;
}

async function settleSpawnedJob(spawned: ReturnType<typeof wireSpawnJob>["spawnJob"]) {
  const port = { startJob: api.startJob, stepJob: api.stepJob, cancelJob: api.cancelJob };
  const started = performance.now();
  if (!process.argv.includes("--long-job-diagnostic")) {
    let turns = 0;
    return driveSpawnedJob({ ...spawned, port, signal: AbortSignal.timeout(law.execution.maximumMilliseconds), onStep() { turns += 1; }, continueAfterAdmission: async () => {
      assert(turns < law.execution.maximumTurns && performance.now() - started < law.execution.maximumMilliseconds, `job ${spawned.job} exhausted its caller allowance`);
      await new Promise<void>(resolve => setImmediate(resolve));
    } });
  }
  await port.startJob(spawned.job, spawned.kind, spawned.input);
  let complete = false;
  const progressKinds = new Map<string, number>();
  try {
    for (let steps = 1; steps <= law.execution.maximumTurns && performance.now() - started < law.execution.maximumMilliseconds; steps += 1) {
      const raw = await port.stepJob(spawned.job, { fuel: SPAWNED_JOB_FUEL, deadlineMs: SPAWNED_JOB_DEADLINE_MS });
      const step = wireJobStep(raw);
      if (step.status === "running") {
        const progress = optionValue(raw.progress ?? raw.val);
        const bytes = progress === undefined ? undefined : coerceWireBytes(progress);
        const identity = bytes === undefined ? "absent" : `${bytes.length} bytes ${createHash("sha256").update(bytes).digest("hex").slice(0, 16)}`;
        progressKinds.set(identity, (progressKinds.get(identity) ?? 0) + 1);
        if (steps <= 4 || steps === 32 || steps % 32 === 0) console.error(`[DEBUG] Genuine job ${spawned.job} step ${steps} progress ${identity} (${Object.keys(raw).join(",")})`);
      }
      if (step.status !== "running") {
        console.error(`[DEBUG] Genuine job ${spawned.job} running progress sequence ${JSON.stringify([...progressKinds])}`);
        complete = true;
        return { ...spawnedJobCompletion([step]), steps };
      }
      if (steps === 32 || steps % 256 === 0) console.error(`[DEBUG] Genuine job ${spawned.job} (${spawned.kind}) still running at ${steps} steps`);
    }
    assert.fail(`diagnostic job ${spawned.job} reached its fixture limit`);
  } finally {
    if (!complete) await port.cancelJob(spawned.job);
  }
}

async function acknowledge(receipt: ActorInstanceLifecycleReceipt) {
  return poll([{ kind: "instance-lifecycle-ack", payload: { kind: "ack", receipt } }]);
}

const open = { kind: "open" as const, activationGeneration, instanceId: instance, requestSequence: 1 };
let turn = await poll([{ kind: "instance-open", payload: {
  purpose: { tag: "ordinary" }, instance, activationGeneration, requestSequence: open.requestSequence,
  appId, actor, config: [], assets: [], capabilities: [], quotas: encodePackValue({}),
} }]);
for (let attempt = 0; !turn.lifecycleReceipt && attempt < law.execution.maximumTurns; attempt += 1) turn = await poll([wake]);
assert(turn.lifecycleReceipt, "editor publishes paid capture");
const captured = decodeActorInstanceLifecycle(turn.lifecycleReceipt);
assert(captured.kind === "captured" && actorInstanceCapturedReceiptMatches(open, captured));
await acknowledge(captured);
console.error("[DEBUG] Editor captured and acknowledged");

async function exchange(seq: number, command: Parameters<typeof encodeAppCommand>[0], resultKinds: readonly string[], diagnosticSuccession = false, pagesBeforeClose = 0) {
  const pages = createShardCommandIngressPages({ owner: BigInt(instance), generation: 1n, commandIndex: 0, commandCount: 1, instance, seq: BigInt(seq), command: encodeAppCommand(command) });
  let answer;
  let complete = false;
  let offered = 0;
  let waiting = false;
  const ingress = new Set<string>();
  let quiet = 0;
  let offeredDiagnosticSuccessor = false;
  const maximumTurns = process.argv.includes("--extended-ingress-diagnostic") ? 20_000 : law.execution.maximumTurns;
  for (let attempt = 0; attempt < maximumTurns; attempt += 1) {
    const page = waiting || operationAcks.length ? undefined : pages[offered];
    const finishDiagnostic = diagnosticSuccession && !offeredDiagnosticSuccessor && quiet === 16 ? requestDiagnosticSuccession() : undefined;
    if (finishDiagnostic) offeredDiagnosticSuccessor = true;
    const pollStarted = performance.now();
    const result = await poll(!page && operationAcks.length ? [operationAcks.shift()] : [], page).then(
      receipt => { finishDiagnostic?.(true); return receipt; },
      failure => { finishDiagnostic?.(false); throw failure; },
    );
    const status = result.commandIngress.tag;
    const spent = diagnosticSuccession && status === "command-pending" ? (recentReceipts.at(-1) as OriginalOperationReceipt | undefined)?.spent : undefined;
    const quietPoll = !page && spent && spent.copiedItems === 0 && spent.copiedBytes === 0 && spent.retainedCapacityBytes === 0
      && spent.releasedBytes === 0 && result.effects.length === 0 && result.frames.length === 0 && result.nextWake == null;
    quiet = quietPoll ? quiet + 1 : 0;
    if (process.argv.includes("--ingress-receipt-diagnostic") && pages.length > 1 && (offered >= pages.length - 2 && attempt < pages.length + 12 || attempt === 255 || attempt === 2047)) console.error(`[DEBUG] Ingress receipt ${JSON.stringify({ attempt, pollMs: performance.now() - pollStarted, effects: result.effects.length, frames: result.frames.length, nextWake: result.nextWake, offered, offeredPage: Boolean(page), ingress: result.commandIngress, status: result.status, receipts: recentReceipts }, (_, value) => typeof value === "bigint" ? String(value) : value)}`);
    if (process.argv.includes("--genesis-diagnostic") && (seq === 11 && attempt < 8 || attempt === 255 || attempt % 2048 === 2047)) console.error(`[DEBUG] Archive turn ${attempt + 1} ${JSON.stringify({ ingress: result.commandIngress, status: result.status, nextWake: result.nextWake, effects: result.effects.map((effect: { tag: string }) => effect.tag), frames: result.frames.map(frame => Object.keys(frame)[0]), acks: operationAcks.length, jobs: spawnedJobs.size, receipts, pool: renderer?.retainedRemaining ?? pool.remaining }, (_, value) => typeof value === "bigint" ? String(value) : value)}`);
    assert.notEqual(status, "fault", "actual command ingress accepts the page");
    ingress.add(status);
    if (status === "page-accepted") {
      offered += 1;
      waiting = offered === pages.length;
      if (offered === pagesBeforeClose) {
        assert(offered < pages.length, "cancellation leaves unread input pages");
        console.error("[DEBUG] Closing the partial import after accepted pages", offered, pages.length);
        throw stopMaterial;
      }
    }
    else if (status === "command-pending" && page) {
      waiting = true;
      if (offered + 1 === pages.length && Number(result.commandIngress.val.pageIndex) === pages.length) offered = pages.length;
    }
    else if (status === "command-complete") { offered = pages.length; waiting = false; complete = true; }
    else if (status === "backpressure") waiting = false;
    for (const frame of result.frames) {
      for (const [kind, body] of Object.entries(frame) as [string, { in_reply_to?: number }][]) {
        if (Number(body.in_reply_to) !== seq) continue;
        if (resultKinds.includes(kind)) answer = frame;
        else assert.notEqual(kind, "Error", JSON.stringify(body));
      }
    }
    if (complete && answer) {
      if (process.argv.includes("--extended-ingress-diagnostic")) {
        console.error(`[DEBUG] Command ${seq} settled after ${attempt + 1} polls for ${pages.length} pages`);
      }
      return answer;
    }
  }
  assert.fail(`Editor never settled ${resultKinds.join("/")} (ingress: ${[...ingress].join(", ")}; ${offered}/${pages.length} pages accepted; complete: ${complete}; matching reply: ${Boolean(answer)})`);
}

async function history(seq: number) {
  const frame = await exchange(seq, { ReadHistory: { seq } }, ["HistorySnapshot"]);
  assert("HistorySnapshot" in frame);
  return packValueToExactJson(decodePackValue(Uint8Array.from(frame.HistorySnapshot.history_patch))) as { activeAlternativeId?: string; currentCheckpointId?: string; cursor?: number; canUndo?: boolean; canRedo?: boolean; reprojection?: { done: number; total: number; kind: string; paused: boolean }; upserts?: { actionId: string; editId?: string; applied?: boolean; opLines?: string[] }[] };
}

let sequence = 10;
const nextSeq = () => ++sequence;
async function openGuestGenesis() {
  const artifactKind = process.env.PUZZLE_GENESIS_KIND ?? appId.split("@")[0]!;
  const answer = await api.codec({ operation: "genesis", artifactKind, documentId: "artifact-0123456789abcdef0123456789abcdef" });
  if ("fault" in answer) {
    const fault = Buffer.from(answer.fault);
    assert.fail(`guest genesis ${artifactKind} fault ${JSON.stringify(fault.toString("utf8").slice(0, 320))} (${fault.subarray(0, 36).toString("hex")})`);
  }
  const { pack, spr } = answer.ok;
  assert(pack.length > 0 && spr.length > 0);
  console.error(`[DEBUG] Guest authored genesis pair ${pack.length} PACK/${spr.length} SPR bytes`);
  await loadArchive(pack, spr);
}

async function loadArchive(pack: Uint8Array, spr: Uint8Array) {
  const loader = new DocumentArchiveLoadHost({ parent_pack: pack, parent_spr: spr, members: [] });
  for (let attempt = 0; attempt < law.execution.maximumTurns; attempt += 1) {
    const next = loader.step(nextSeq);
    if (next.kind === "finished") {
      assert.equal(next.outcome.kind, "ready", JSON.stringify(next.outcome));
      console.error("[DEBUG] Guest acknowledged authored document archive");
      return;
    }
    const frame = await exchange(next.seq, next.command, ["Done", "DocumentArchiveLoad", "Error"]);
    const receipt = loader.answer(next.seq, frame);
    assert.equal(receipt.kind, "status", JSON.stringify(receipt));
    if (process.argv.includes("--genesis-diagnostic") && (attempt < 16 || attempt % 50 === 49)) console.error(`[DEBUG] Archive status ${attempt + 1} ${JSON.stringify(receipt, (_, value) => typeof value === "bigint" ? String(value) : value)}`);
    if (receipt.status && (receipt.status.state === "running" || receipt.status.state === "pending")) {
      for (let wakeTurn = 0; wakeTurn < 32; wakeTurn += 1) await poll([continueTurn()]);
    }
  }
  assert.fail("guest did not acknowledge its genesis archive");
}

if (process.argv.includes("--genesis")) await openGuestGenesis();
let importError: unknown;
let cancelledMaterial = false;
let editResult: { error: unknown } | undefined;
if (process.argv.includes("--owned-material")) try {
  assert(appId.includes("puzzle2d@"), "owned material is a Puzzle 2D fixture");
  const materialNodes = materialSizedStock ? materialStockLaw.materialNodes : law.material.nodes;
  const { native } = guestOwnedMaterial(Number(process.env.PUZZLE_OWNED_NODES ?? materialNodes));
  const address = { owner: { app: { pluginId: law.component.pluginId, appId } }, commandId: "importSnapshot" };
  const view = viewContextWireValue({ locale, terminology: law.client.terminology, activeModeId: "edit", activeWindowKindId: "2d-overview", windowId: "overview", windowInstances: [{ id: "overview", windowKindId: "2d-overview" }] });
  const text = JSON.stringify(native);
  const chunked = process.argv.includes("--owned-material-chunked");
  const argumentsList = chunked ? importPayloadChunks(text).map(chunk => importChunkWithIntegerCarriers(importChunkArguments("owned-material.json", chunk), packUInt)) : [{ payload: text }];
  if (chunked && cancelMaterial) assert(argumentsList.length > 1, "file-picker cancellation requires an accepted staging chunk");
  console.error(`[DEBUG] Import material through ${chunked ? "file-picker chunks" : "inline command"}: ${argumentsList.length} command(s)`);
  let operation;
  for (const [index, args] of argumentsList.entries()) {
    const seq = nextSeq();
    const command = { Command: { seq, command: Array.from(encodePackValue({ address, arguments: args })), view_state: Array.from(encodePackValue(view)) } };
    const reply = await exchange(seq, command, ["Invocation"],
      forcedSuccession && index + 1 === argumentsList.length, cancelMaterial && (!chunked || index === 1) ? 2 : 0);
    assert("Invocation" in reply);
    const admission = packValueToExactJson(decodePackValue(Uint8Array.from(reply.Invocation.output)));
    if (chunked && cancelMaterial && index === 0) {
      assert.equal(admission, null, "first file-picker chunk was accepted into staging");
      console.error("[DEBUG] Staged first file-picker chunk before interruption");
    }
    console.error(`[DEBUG] Import chunk ${index + 1}/${argumentsList.length} admission ${JSON.stringify(admission)}`);
    if (index + 1 === argumentsList.length) operation = startedTypedOperationV1(admission);
  }
  assert(operation, "actual final import operation admission");
  for (let attempt = 0; loadEffects.length === 0 && attempt < law.execution.maximumTurns; attempt += 1) {
    const acknowledgement = operationAcks.shift();
    const spawned = spawnedJobs.values().next().value;
    if (acknowledgement) await poll([acknowledgement]);
    else if (spawned) {
      spawnedJobs.delete(spawned.job); finishedJobs.add(spawned.job);
      await poll([spawnedJobCompletedEvent(spawned.job, await settleSpawnedJob(spawned))]);
    } else await poll([]);
  }
  assert.deepEqual(operationFaults, [], "large import operation fault");
  assert.equal(loadEffects.length, 1, "actual imported snapshot emits its own document pair");
  const pair = loadEffects.shift()!;
  console.error(`[DEBUG] Guest material emitted ${pair.pack.length} PACK/${pair.spr.length} SPR bytes for ${native.nodes.length} nodes`);
  await loadArchive(pair.pack, pair.spr);
  const readSeq = nextSeq();
  const document = await exchange(readSeq, { ReadDocument: { seq: readSeq } }, ["Document"]);
  assert("Document" in document);
  const mirror = await api.codec({ operation: "print-mirror", artifactKind: "s.puzzle.puzzle2d", pair: { pack: Uint8Array.from(document.Document.pack), spr: Uint8Array.from(document.Document.spr) } });
  assert("ok" in mirror, "imported material mirror is valid");
  const count = (mirror.ok[0].match(/export-node-/g) ?? []).length;
  assert.equal(count, native.nodes.length, "mounted document contains every authored node");
  console.error(`[DEBUG] Mounted owned material has ${count} authored nodes`);
} catch (error) {
  if (error === stopMaterial) cancelledMaterial = true;
  else { importError = error; console.error("[DEBUG] Owned material import failed", error); }
}
if (!importError && !cancelledMaterial) {
const addNode = process.argv.includes("--add-node");
const geometry = process.argv.includes("--geometry");
const geometryCases = {
  "3": { action: "addObjectKind", args: { objectKind: "Object", origin: [1, 0, 0] }, windowKindId: "puzzle3d-main", windowId: "puzzle3d-main-top", mutation: "create-object" },
  "5": { action: "addPartKind", args: {}, windowKindId: "puzzle5d-2d", windowId: "puzzle5d-2d", mutation: "create-part" },
} as const;
const dimension = appId.match(/puzzle([235])d@/u)?.[1];
const geometryCase = geometry && dimension && geometryCases[dimension as keyof typeof geometryCases];
assert(!geometry || geometryCase, "--geometry requires a 3D or 5D app");

async function documentLog() {
  const seq = nextSeq();
  const reply = await exchange(seq, { ReadDocument: { seq } }, ["Document"]);
  assert("Document" in reply);
  const { pack, spr } = reply.Document;
  const answer = await api.codec({
    operation: "print-mirror",
    artifactKind: `s.puzzle.puzzle${dimension}d`,
    pair: { pack: Uint8Array.from(pack), spr: Uint8Array.from(spr) },
  });
  assert("ok" in answer, `guest document mirror refused: ${"fault" in answer && Buffer.from(answer.fault).toString("hex").slice(0, 200)}`);
  const [dsl, mirror] = answer.ok;
  return { dsl, mirror, direct: reply.Document.ops, sprHash: createHash("sha256").update(Uint8Array.from(spr)).digest("hex") };
}

const before = await history(nextSeq());
console.error(`[DEBUG] Editor returned initial history ${JSON.stringify(before)}`);
if (process.argv.includes("--edit") || addNode || geometryCase) {
  try {
    const beforeDocument = geometryCase || (addNode && process.argv.includes("--sqlite-replay")) ? await documentLog() : undefined;
    const action = geometryCase ? geometryCase.action : addNode ? "addNode" : law.afterCancel.command;
    const args = geometryCase ? geometryCase.args : addNode ? { kind: "node" } : law.afterCancel.args;
    const seq = nextSeq();
    const windowKindId = geometryCase ? geometryCase.windowKindId : "2d-overview";
    const windowId = geometryCase ? geometryCase.windowId : "overview";
    const modeId = "edit";
    const address = { owner: { app: { pluginId: law.component.pluginId, appId } }, commandId: action };
    const view = viewContextWireValue({ locale, terminology: law.client.terminology, activeModeId: modeId, activeWindowKindId: windowKindId, windowId, windowInstances: [{ id: windowId, windowKindId }] });
    const command = addNode || geometryCase
      ? { Command: { seq, command: Array.from(encodePackValue({ address, arguments: args })), view_state: Array.from(encodePackValue(view)) } }
      : { ArtifactCommand: { seq, command: Array.from(encodePackValue({ action, args })) } };
    const reply = await exchange(seq, command, ["Invocation"]);
    assert("Invocation" in reply);
    const admission = packValueToExactJson(decodePackValue(Uint8Array.from(reply.Invocation.output)));
    const operation = startedTypedOperationV1(admission);
    assert(operation && operation.operation > 0n, `actual operation admission ${JSON.stringify(admission)}`);
    const operationId = operation.operation;
    console.error(`[DEBUG] Editor admitted ${action} as operation ${operationId}`);
    const activities = new Map<string, number>();
    let idleTurns = 0;
    for (let attempt = 0; (!operationCompletions.has(operationId) || operationAcks.length > 0) && attempt < law.execution.maximumTurns; attempt += 1) {
      const acknowledgement = operationAcks.shift();
      const spawned = spawnedJobs.values().next().value;
      let result;
      if (acknowledgement) {
        result = await poll([acknowledgement]);
      } else if (spawned) {
        spawnedJobs.delete(spawned.job);
        finishedJobs.add(spawned.job);
        const completion = await settleSpawnedJob(spawned);
        console.error(`[DEBUG] Guest job ${spawned.job} (${spawned.kind}) completed after ${completion.steps} steps`);
        result = await poll([spawnedJobCompletedEvent(spawned.job, completion)]);
      } else {
        result = await poll([]);
      }
      const activity = `${result.status.tag}/${result.commandIngress.tag}/${result.nextWake ?? "none"}/${result.frames.map(frame => Object.keys(frame)[0]).join(",")}/${result.effects.map((effect: { tag: string }) => effect.tag).join(",")}`;
      activities.set(activity, (activities.get(activity) ?? 0) + 1);
      idleTurns = result.status.tag === "idle" && result.nextWake === null && operationAcks.length === 0 && spawnedJobs.size === 0 ? idleTurns + 1 : 0;
      if ((operationFaults.length > 0 && operationAcks.length === 0) || idleTurns >= 16) break;
    }
    assert.deepEqual(operationFaults, [], "guest operation fault");
    assert.equal(operationAcks.length, 0);
    const after = await history(nextSeq());
    const completed = operationCompletions.get(operationId);
    const patch = completed?.length ? packValueToExactJson(decodePackValue(Uint8Array.from(completed))) : undefined;
    console.error(`[DEBUG] Guest operation ${operationId} yielded ${resultPages} result pages and completion history ${JSON.stringify(patch)}`);
    assert(completed, `guest did not publish OperationCompleted; activities ${JSON.stringify([...activities])}; frames ${JSON.stringify([...observedFrames])}; completed IDs ${[...operationCompletions.keys()].join(",")}; unsolicited faults ${JSON.stringify(unsolicitedFaults)}; history ${JSON.stringify(after)}`);
    if (!addNode && !geometryCase) {
      assert(after.activeAlternativeId, `history after ${action} ${JSON.stringify(after)}`);
      assert.notEqual(after.activeAlternativeId, before.activeAlternativeId);
    }
    const entry = after.upserts?.find(row => row.actionId === action);
    assert(entry, `history after ${action} ${JSON.stringify(after)}`);
    let createdEntity: { id: string; kind: string } | undefined;
    if (addNode || geometryCase) {
      const label = (entry as { label?: { native?: { en?: string; de?: string } } }).label?.native?.[locale as "en" | "de"];
      assert(label && (locale === "de" ? /erstellen/u : /^Create /u).test(label), `${locale} edit label missing: ${JSON.stringify(entry)}`);
      console.error(`[DEBUG] ${locale} edit label: ${label}`);
    }
    const creation = geometryCase?.mutation ?? (addNode ? "create-node" : undefined);
    if (creation && (geometryCase || process.argv.includes("--sqlite-replay"))) {
      assert.equal(after.canUndo, true, `geometry history after ${action} must be undoable`);
      assert(beforeDocument);
      const line = entry.opLines?.find(candidate => candidate.startsWith(creation + " "));
      assert(line, `history did not carry ${creation}`);
      const id = /\bid=([^ }]+)/u.exec(line)?.[1];
      assert(id, `history did not identify the new geometry: ${line}`);
      const afterDocument = await documentLog();
      assert(!beforeDocument.direct.includes(id) && !beforeDocument.mirror.includes(id));
      assert(afterDocument.direct.includes(id), `app document operation log omits ${id}`);
      assert(afterDocument.mirror.includes(id), `persisted operation log mirror omits ${id}`);
      assert.notEqual(afterDocument.sprHash, beforeDocument.sprHash, "persisted SPR must include the new operation");
      if (process.argv.includes("--sqlite-replay")) {
        assert(entry.editId);
        createdEntity = { id, kind: dimension === "2" ? "node" : dimension === "3" ? "Object" : "Hexagonal Cut Concrete Forest Left" };
        assert.deepEqual(replayCreatedEntity(afterDocument.mirror, entry.editId, creation, id), createdEntity);
        console.error(`[DEBUG] SQLite replay after create ${JSON.stringify(createdEntity)}`);
      }
      console.error(`[DEBUG] Persisted ${creation} for ${id} in the app log and decoded SPR`);
      if (process.argv.includes("--checkpoint-5d")) {
        assert.equal(dimension, "5");
        let checkpointId: string | undefined;
        for (const verb of ["commitCheckpoint", "checkoutCheckpoint"] as const) {
          const seq = nextSeq();
          const args = verb === "commitCheckpoint" ? { message: "Guest 5D checkpoint" } : { checkpointId };
          const reply = await exchange(seq, { ArtifactCommand: { seq, command: Array.from(encodePackValue({ action: verb, args })) } }, ["Invocation"]);
          assert("Invocation" in reply);
          const admission = packValueToExactJson(decodePackValue(Uint8Array.from(reply.Invocation.output)));
          const operation = startedTypedOperationV1(admission);
          assert(operation, `${verb} admission ${JSON.stringify(admission)}`);
          for (let attempt = 0; (!operationCompletions.has(operation.operation) || operationAcks.length > 0) && attempt < law.execution.maximumTurns; attempt += 1) {
            const acknowledgement = operationAcks.shift();
            const spawned = spawnedJobs.values().next().value;
            if (acknowledgement) await poll([acknowledgement]);
            else if (spawned) {
              spawnedJobs.delete(spawned.job); finishedJobs.add(spawned.job);
              await poll([spawnedJobCompletedEvent(spawned.job, await settleSpawnedJob(spawned))]);
            } else await poll([]);
          }
          assert.deepEqual(operationFaults, [], `${verb} operation fault`);
          assert(operationCompletions.has(operation.operation), `${verb} completed`);
          const checkpointHistory = await history(nextSeq());
          assert(checkpointHistory.currentCheckpointId, `${verb} checkpoint identity`);
          if (verb === "commitCheckpoint") checkpointId = checkpointHistory.currentCheckpointId;
          else assert.equal(checkpointHistory.currentCheckpointId, checkpointId, "checkout selected committed checkpoint");
          const checkpointDocument = await documentLog();
          const commit = checkpointDocument.mirror.split("\n").find(line => line.startsWith("commit ") && line.includes(checkpointId!));
          assert(commit, `${verb} checkpoint commit persisted in SPR`);
          assert(checkpointDocument.direct.includes(commit), `${verb} checkpoint commit in document operation log`);
          console.error(`[DEBUG] ${verb} completed operation ${operation.operation} and persisted checkpoint ${checkpointId}`);
        }
      }
      if (process.argv.includes("--translate-3d")) {
        assert.equal(dimension, "3");
        const seq = nextSeq();
        const address = { owner: { app: { pluginId: law.component.pluginId, appId } }, commandId: "translateSelection" };
        const view = viewContextWireValue({ locale, terminology: law.client.terminology, activeModeId: modeId, activeWindowKindId: windowKindId, windowId, windowInstances: [{ id: windowId, windowKindId }] });
        const command = { Command: { seq, command: Array.from(encodePackValue({ address, arguments: { ids: [id], dx: translationLaw.offset[0], dy: translationLaw.offset[1], dz: translationLaw.offset[2] } })), view_state: Array.from(encodePackValue(view)) } };
        const reply = await exchange(seq, command, ["Invocation"]);
        assert("Invocation" in reply);
        const admission = packValueToExactJson(decodePackValue(Uint8Array.from(reply.Invocation.output)));
        const operation = startedTypedOperationV1(admission);
        assert(operation, `translation admission ${JSON.stringify(admission)}`);
        for (let attempt = 0; (!operationCompletions.has(operation.operation) || operationAcks.length > 0) && attempt < law.execution.maximumTurns; attempt += 1) {
          const acknowledgement = operationAcks.shift();
          const spawned = spawnedJobs.values().next().value;
          if (acknowledgement) await poll([acknowledgement]);
          else if (spawned) {
            spawnedJobs.delete(spawned.job); finishedJobs.add(spawned.job);
            await poll([spawnedJobCompletedEvent(spawned.job, await settleSpawnedJob(spawned))]);
          } else await poll([]);
        }
        assert.deepEqual(operationFaults, [], "translation operation fault");
        assert(operationCompletions.has(operation.operation), "translation completed");
        const translated = await history(nextSeq());
        const drag = translated.upserts?.find(row => row.actionId === "translateSelection");
        const opLine = `drag-selection offset=${translationLaw.offset.join(",")} targets=[ ${id} ]`;
        assert(drag?.editId && entry.editId, `translation history: ${JSON.stringify(translated)}`);
        assert.deepEqual(drag.opLines, [opLine], "one parametric selection drag");
        const doc = await documentLog();
        assert(doc.direct.includes(opLine) && doc.mirror.includes(opLine), "translation persisted in document and SPR");
        assert.deepEqual(replayTranslatedObject(doc.mirror, entry.editId, drag.editId, id), translationLaw);
        console.error(`[DEBUG] Translation persisted ${opLine} as operation ${operation.operation} and SQLite replay confirmed ${translationLaw.after}`);
      }
    }
    if (process.argv.includes("--history-roundtrip")) {
      let historyGeneration = after.cursor;
      assert(typeof historyGeneration === "number");
      for (const verb of ["undo", "redo"] as const) {
        const seq = nextSeq();
        const reply = await exchange(seq, { ArtifactCommand: { seq, command: Array.from(encodePackValue({ action: verb, args: {} })) } }, ["Invocation"]);
        assert("Invocation" in reply);
        const admission = packValueToExactJson(decodePackValue(Uint8Array.from(reply.Invocation.output)));
        const operation = startedTypedOperationV1(admission);
        assert(operation, `${verb} admission ${JSON.stringify(admission)}`);
        for (let attempt = 0; (!operationCompletions.has(operation.operation) || operationAcks.length > 0) && attempt < law.execution.maximumTurns; attempt += 1) {
          const acknowledgement = operationAcks.shift();
          const spawned = spawnedJobs.values().next().value;
          if (acknowledgement) await poll([acknowledgement]);
          else if (spawned) {
            spawnedJobs.delete(spawned.job); finishedJobs.add(spawned.job);
            await poll([spawnedJobCompletedEvent(spawned.job, await settleSpawnedJob(spawned))]);
          } else await poll([]);
        }
        assert.deepEqual(operationFaults, [], `${verb} operation fault`);
        assert(operationCompletions.has(operation.operation), `${verb} did not complete`);
        let snapshot = await history(nextSeq());
        for (let attempt = 0; snapshot.reprojection && attempt < law.execution.maximumTurns; attempt += 1) {
          const spawned = spawnedJobs.values().next().value;
          if (spawned) {
            spawnedJobs.delete(spawned.job); finishedJobs.add(spawned.job);
            await poll([spawnedJobCompletedEvent(spawned.job, await settleSpawnedJob(spawned))]);
          } else await poll([]);
          snapshot = await history(nextSeq());
        }
        assert.equal(snapshot.reprojection, undefined, `${verb} history reprojection settled`);
        console.error(`[DEBUG] ${verb} completed operation ${operation.operation} with history ${JSON.stringify(snapshot)}`);
        assert(typeof snapshot.cursor === "number" && snapshot.cursor > historyGeneration,
          `${verb} history generation advanced from ${historyGeneration} to ${snapshot.cursor}`);
        historyGeneration = snapshot.cursor;
        assert.equal(snapshot.upserts?.filter(row => row.actionId === verb).length, 1, `${verb} history event`);
        assert.equal(snapshot.upserts?.find(row => row.actionId === action)?.applied, verb === "redo", `${verb} edit state`);
        assert.equal(verb === "undo" ? snapshot.canRedo : snapshot.canUndo, true, `${verb} history availability`);
        if (process.argv.includes("--document-history-diagnostic")) {
          const doc = await documentLog();
          assert(entry.editId, "created edit has persisted identity");
          const transitions = doc.mirror.split("\n").filter(line => /^(revert|reinstate) /u.test(line) && line.includes(entry.editId!));
          assert.equal(transitions.filter(line => line.startsWith("revert ")).length, 1, `${verb} persisted revert`);
          assert.equal(transitions.filter(line => line.startsWith("reinstate ")).length, verb === "redo" ? 1 : 0, `${verb} persisted reinstate`);
          assert(entry.editId && transitions.every(line => line.includes(`operations=[ ${entry.editId} ]`)), `${verb} persisted edit identity`);
          if (process.argv.includes("--sqlite-replay")) {
            assert(creation && createdEntity);
            const result = replayCreatedEntity(doc.mirror, entry.editId, creation, createdEntity.id);
            assert.deepEqual(result, verb === "undo" ? null : createdEntity);
            console.error(`[DEBUG] SQLite replay after ${verb} ${JSON.stringify(result)}`);
          }
          console.error(`[DEBUG] ${verb} independently decoded SPR transitions ${JSON.stringify(transitions)} sha256=${doc.sprHash}`);
        }
      }
    }
    console.error(`[DEBUG] Editor returned changed history after ${action}`);
  } catch (error) {
    editResult = { error };
    console.error("[DEBUG] Editor edit assertion", error);
  }
}

}

const close = { kind: "close" as const, lifetime: captured.lifetime, requestSequence: 20 };
if (process.argv.includes("--ingress-receipt-diagnostic")) closePolls = 0;
turn = await poll([{ kind: "instance-close", payload: close }]);
if (process.argv.includes("--ingress-receipt-diagnostic")) console.error(`[DEBUG] Initial instance close returned ${turn.status.tag}`);
let accepted: ActorInstanceLifecycleReceipt | null = null;
let acknowledgedClose: ActorInstanceLifecycleReceipt | null = null;
let retired = false;
for (let attempt = 0; attempt < law.execution.maximumTurns; attempt += 1) {
  if (!turn.lifecycleReceipt) {
    if (acknowledgedClose?.kind === "retired") { retired = true; break; }
    turn = await poll([]);
    continue;
  }
  const receipt = decodeActorInstanceLifecycle(turn.lifecycleReceipt);
  assert(receipt.kind !== "ack" && receipt.kind !== "open" && receipt.kind !== "close" && actorInstanceCloseReceiptMatches(close, accepted, receipt));
  if (acknowledgedClose && actorInstanceLifecycleReceiptEquals(acknowledgedClose, receipt)) {
    turn = await poll([]);
    continue;
  }
  turn = await acknowledge(receipt);
  acknowledgedClose = receipt;
  if (receipt.kind === "accepted") accepted = receipt;
}
if (!retired && process.env.PUZZLE_GUEST_TRACE) { const trace = api.guestTrace(); await writeFile(process.env.PUZZLE_GUEST_TRACE, JSON.stringify({ ...trace, calls: trace.calls.slice(-400) }, (_, value) => typeof value === "bigint" ? String(value) : value)); }
assert(retired, "editor publishes paid retirement");
console.error(`[DEBUG] Editor accepted and retired its instance after ${receipts} receipts (${turn.status.tag}; ${turn.deferredEvents ?? 0} deferred events)`);
if (process.argv.includes("--drain-after-retire")) {
  for (let attempt = 0; (turn.status.tag === "more-work" || (turn.deferredEvents ?? 0) > 0) && attempt < law.execution.maximumTurns; attempt += 1) turn = await poll([wake]);
  console.error(`[DEBUG] Post-retirement maintenance ${turn.status.tag}; ${turn.deferredEvents ?? 0} deferred events`);
}
let source = await api.closeOriginal();
console.error(`[DEBUG] Original source ${source.operation}/${source.generation} closed=${source.sourceClosed}`);
if (process.argv.includes("--retry-source-close")) {
  for (let attempt = 0; !source.sourceClosed && attempt < 8; attempt += 1) {
    source = await api.closeOriginal();
    console.error(`[DEBUG] Retried Original source ${source.operation}/${source.generation} closed=${source.sourceClosed}`);
  }
}
assert(source.sourceClosed, "production bridge publishes paid Original source closure");
if (renderer) {
  assert.equal(source.operation, admission.operation);
  assert.equal(source.generation, admission.generation);
  renderer.returnClosed(admission, source.sourceClosed);
  assert.equal(renderer.liveSources, 0);
  console.error("[DEBUG] Renderer stock accepted every receipt and released the actor source");
}
assert(receipts > 0);
if (importError) throw importError;
assert.equal(cancelledMaterial, cancelMaterial, "the interruption case reached its actual partial ingress frontier");
if (cancelledMaterial) assert.equal(loadEffects.length, 0, "cancelled import never publishes a document");
if (editResult) throw editResult.error;
