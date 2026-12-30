import { createHash } from "node:crypto";
import { readFile, mkdir, writeFile, stat, rename, chmod, rm } from "node:fs/promises";
import { join } from "node:path";
import { createTwoFilesPatch } from "diff";
import { installVerifiedFiles } from "./pinned-terminal-transaction.mjs";
const ticket = import.meta.dir, apply = process.argv.includes("--apply");
const targetArgument = process.argv.find(arg => arg.startsWith("--target-root="))?.slice("--target-root=".length);
if (apply && !targetArgument) throw Error("--apply requires an explicit --target-root");
const target = targetArgument ?? join(process.env.HOME!, ".rb/pg");
const root = join(target, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements");
const paths = ["🔌️PluginRuntime/📬️typed-result/🟦️.ts", "🔌️PluginRuntime/🔁️turn-settle/🟦️.ts", "🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts"];
const originals = await Promise.all(paths.map(p => readFile(join(root,p), "utf8")));
const hash = (s:string) => createHash("sha256").update(s).digest("hex");
const initialHashes = ["a1ccd450b88a1e6e9c9a700cc6dbcc7979fd5e3ddd8f4404e7ec26a840c29eba","d3ecb53d4418c4021064ceea41e3ff4548f98390a2c3a95e1074a32748b75067","997398471729bd8fb5063023600bc3dfc8e6a024a7f75f03969590fb5641c1ec"];
const previousHashes = ["1c96b5f5621460e6f43596a31c766aa60c0ab7928d62ad9a5ac45e0e0960a067","e2790e4028050553062a08dcf26fabbb4a512ebbc99b983b493ea7c381309e16","2550d3b27a1cd10da7d5ba14bc63a612ec731a2aa55a17f49aadcc04a74cfab6"];
const resultHashes = ["d201d4813807bce385db782721d08e4fe370a01473e60e9a5fbd5166000d8b34",previousHashes[1],previousHashes[2]];
const matches = (hashes: readonly string[]) => originals.every((source,i) => hash(source) === hashes[i]);
if (matches(resultHashes)) { console.log(JSON.stringify({ok:true,alreadyApplied:true,target,outputs:resultHashes})); process.exit(0); }
const initial = matches(initialHashes), previous = matches(previousHashes);
if (!initial && !previous) throw Error("candidate baseline mismatch or partial application");
const expected = initial ? initialHashes : previousHashes;
const once = (s:string, old:string, next:string) => { if (!s.includes(old) || s.indexOf(old)!==s.lastIndexOf(old)) throw Error("anchor mismatch: "+old.slice(0,100)); return s.replace(old,next); };
let [typed, settle, host] = originals;
if (initial) {
const marker = "export const operationTerminalFanouts = new Map<number, OperationDiagnosticObservers<TypedOperationToken>>();";
typed = once(typed!,marker,marker+`
const acknowledgedImportTerminals = new Map<number, OperationDiagnosticObservers<{ token: TypedOperationToken; lane: "terminal" | "fault" }>>();
export function subscribeAcknowledgedImportTerminal(receiver: number, listener: (event: { token: TypedOperationToken; lane: "terminal" | "fault" }) => void): () => void {
  const observers = acknowledgedImportTerminals.get(receiver) ?? new OperationDiagnosticObservers<{ token: TypedOperationToken; lane: "terminal" | "fault" }>(64, error => console.error("plugin.acknowledged-terminal-observer-failed", error));
  acknowledgedImportTerminals.set(receiver, observers);
  const dispose = observers.subscribe(listener);
  return () => { dispose(); if (!observers.size && acknowledgedImportTerminals.get(receiver) === observers) acknowledgedImportTerminals.delete(receiver); };
}
export function publishAcknowledgedImportTerminals(results: readonly WireTurnResult[], sent: readonly ShardEventEnvelope[]): void {
  const acknowledgements = new Set(sent.map(event => JSON.stringify(event)));
  for (const result of results) for (const effect of result.effects) {
    const page = typedOperationResult(effect);
    if (!page || (page.lane !== TYPED_OPERATION_LANE_TERMINAL && page.lane !== TYPED_OPERATION_LANE_FAULT) || !acknowledgements.has(JSON.stringify(page.acknowledgement))) continue;
    acknowledgedImportTerminals.get(page.token.receiver)?.publish({ token: page.token, lane: page.lane === TYPED_OPERATION_LANE_TERMINAL ? "terminal" : "fault" });
  }
}`);
settle = once(settle!,"import { consumeTypedOperationEffects, typedOperationAcknowledgements, TypedOperationCall }","import { publishAcknowledgedImportTerminals, consumeTypedOperationEffects, typedOperationAcknowledgements, TypedOperationCall }");
settle = once(settle,"  const results: WireTurnResult[] = [initial];\n  let cancellationSent=false;","  const results: WireTurnResult[] = [initial];\n  const sentAcknowledgements: ShardEventEnvelope[] = [];\n  let cancellationSent=false;");
settle = once(settle,"    const continued = await submitPluginTurn(actorId, [...acknowledgements,...cancellationEvents], lane, undefined, undefined, activation);","    const sent = acknowledgements;\n    const continued = await submitPluginTurn(actorId, [...sent,...cancellationEvents], lane, undefined, undefined, activation);\n    sentAcknowledgements.push(...sent);");
settle = once(settle,"  if(cancelled())throw cancellation!.signal.reason??new Error(\"staging.cancelled\");\n  report?.({","  if(cancelled())throw cancellation!.signal.reason??new Error(\"staging.cancelled\");\n  if (!deferredPending()) publishAcknowledgedImportTerminals(results, sentAcknowledgements);\n  report?.({");
settle = once(settle,"  const continued = await settlePluginTurn(actorId, initial, \"Interactive\", new Set(), (turn) => turn === initial ? acknowledgements : acceptPatches?.(turn) ?? [], false, activation, call);\n  return {","  const continued = await settlePluginTurn(actorId, initial, \"Interactive\", new Set(), (turn) => turn === initial ? acknowledgements : acceptPatches?.(turn) ?? [], false, activation, call);\n  publishAcknowledgedImportTerminals(results, acknowledgements);\n  return {");
const barrier = (await readFile(join(ticket,"pinned-import-barrier.ts"),"utf8")).replace("export async function waitForImportTerminal","async function waitForImportTerminal");
host = once(host!,"import type { DocumentLoadOperationV1 } from \"../../🏁️operation-settle/🟦️.ts\";","import { startedTypedOperationV1, type DocumentLoadOperationV1 } from \"../../🏁️operation-settle/🟦️.ts\";\nimport { subscribeAcknowledgedImportTerminal } from \"../../../🔌️PluginRuntime/📬️typed-result/🟦️.ts\";");
host = once(host,"/**\n * 📦️ Loads a pack",barrier+"\n/**\n * 📦️ Loads a pack");
const old = "      ? selectedFileDispatchV1(selectedFileOperations, core.openDocumentSessionsRef.current, pluginEntry.handle, baseSession.instanceId, () => isCurrentEffectOwner(effectOwner), [pluginEntry, baseSession, applyDeferredResponse, () => isCurrentEffectOwner(effectOwner), resolvedTargetViewState, { causedBy: effectOwner.inputSeq, windowId: baseSession.viewState.windowId ?? null }])";
const next = `      ? async (action, values) => waitForImportTerminal({
        signal: task.signal, current: () => isCurrentEffectOwner(effectOwner), timeoutMs: 30000,
        subscribeTerminal: listener => subscribeAcknowledgedImportTerminal(baseSession.instanceId, event => listener({ operation: event.token.operation, lane: event.lane })),
        subscribeCompletion: listener => pluginEntry.handle.subscribeOperationCompletions(baseSession.instanceId, listener),
        dispatch: admit => selectedFileDispatchV1(selectedFileOperations, core.openDocumentSessionsRef.current, pluginEntry.handle, baseSession.instanceId, () => isCurrentEffectOwner(effectOwner), [pluginEntry, baseSession, async (response, target) => { admit(startedTypedOperationV1(response.output)?.operation); await applyDeferredResponse(response, target); }, () => isCurrentEffectOwner(effectOwner), resolvedTargetViewState, { causedBy: effectOwner.inputSeq, windowId: baseSession.viewState.windowId ?? null }])(action, values),
      })`;
host = once(host,old,next);
}
const oldComparator = `  const acknowledgements = new Set(sent.map(event => JSON.stringify(event)));
  for (const result of results) for (const effect of result.effects) {
    const page = typedOperationResult(effect);
    if (!page || (page.lane !== TYPED_OPERATION_LANE_TERMINAL && page.lane !== TYPED_OPERATION_LANE_FAULT) || !acknowledgements.has(JSON.stringify(page.acknowledgement))) continue;
    acknowledgedImportTerminals.get(page.token.receiver)?.publish({ token: page.token, lane: page.lane === TYPED_OPERATION_LANE_TERMINAL ? "terminal" : "fault" });
  }`;
const safeComparator = `  for (const result of results) for (const effect of result.effects) {
    const page = typedOperationResult(effect);
    if (!page || (page.lane !== TYPED_OPERATION_LANE_TERMINAL && page.lane !== TYPED_OPERATION_LANE_FAULT)) continue;
    const expected = page.acknowledgement.payload;
    const crossed = sent.some(event => {
      if (event.kind !== "message" || typeof event.payload !== "object" || event.payload === null) return false;
      const payload = event.payload as { source?: { tag?: unknown; val?: unknown }; payload?: unknown };
      return payload.source?.tag === expected.source.tag && payload.source.val === expected.source.val && Array.isArray(payload.payload) && payload.payload.length === expected.payload.length && payload.payload.every((byte, index) => byte === expected.payload[index]);
    });
    if (crossed) acknowledgedImportTerminals.get(page.token.receiver)?.publish({ token: page.token, lane: page.lane === TYPED_OPERATION_LANE_TERMINAL ? "terminal" : "fault" });
  }`;
typed = once(typed!, oldComparator, safeComparator);
const candidates = [typed,settle,host];
for (const source of candidates) new Bun.Transpiler({loader:"ts"}).transformSync(source!);
const out = join(ticket,"🗑️generated/pinned-terminal-candidate"); await mkdir(out,{recursive:true});
const patch = candidates.map((source,i) => createTwoFilesPatch("a/"+paths[i],"b/"+paths[i],originals[i]!,source!,"baseline "+expected[i],"unapplied candidate",{context:3})).join("\n");
await writeFile(join(out,"candidate.patch"),patch);
if (candidates.some((source,i) => hash(source!) !== resultHashes[i])) throw Error("candidate output hash changed");
if (apply) {
  const staging = join(out, "staging-" + process.pid); await mkdir(staging, { recursive: false });
  const targets = paths.map(path => join(root, path));
  let preserveStaging = false;
  try {
    const stageDevice = (await stat(staging)).dev;
    for (const targetPath of targets) if ((await stat(targetPath)).dev !== stageDevice) throw Error("staging and target must share a filesystem");
    for (let i=0;i<targets.length;i++) { await writeFile(join(staging,`new-${i}`),candidates[i]!); await chmod(join(staging,`new-${i}`),(await stat(targets[i]!)).mode); await writeFile(join(staging,`old-${i}`),originals[i]!); await chmod(join(staging,`old-${i}`),(await stat(targets[i]!)).mode); }
    if ((await Promise.all(targets.map(path => readFile(path,"utf8")))).some((source,i) => hash(source)!==expected[i])) throw Error("baseline changed during staging");
    try {
      await installVerifiedFiles({
        count: targets.length,
        install: i => rename(join(staging,`new-${i}`),targets[i]!),
        verify: async () => { if ((await Promise.all(targets.map(path => readFile(path,"utf8")))).some((source,i) => hash(source)!==resultHashes[i])) throw Error("candidate output verification failed"); },
        restore: i => rename(join(staging,`old-${i}`),targets[i]!),
      });
    } catch (error) {
      preserveStaging = (error as { rollbackIncomplete?: boolean }).rollbackIncomplete === true;
      if (preserveStaging) console.error("rollback incomplete; retained backups at " + staging);
      throw error;
    }
  } finally { if (!preserveStaging) await rm(staging,{recursive:true,force:true}); }
}
console.log(JSON.stringify({ok:true,applied:apply,target,paths,baseline:expected,outputs:resultHashes,patch:join(out,"candidate.patch")}));
