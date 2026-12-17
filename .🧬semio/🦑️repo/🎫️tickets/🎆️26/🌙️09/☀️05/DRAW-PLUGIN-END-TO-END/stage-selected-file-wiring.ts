/** 🧵️ Builds a reviewable patch in memory against the current shell files. */
import { createTwoFilesPatch } from "diff";
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/";
const ticket = new URL("./", import.meta.url);
const helper = root + "⚡️host-effects/🎟️selected-file-operations/";
const replace = (source: string, before: string, after: string) => {
 if (source.split(before).length !== 2) throw Error(`expected one anchor: ${before.slice(0,100)}`);
 return source.replace(before, after);
};
const files: Array<[string,string,string]> = [];
const hostPath = root + "⚡️host-effects/🟦️.ts";
const hostOld = await Bun.file(hostPath).text();
let host = replace(hostOld, 'import { useCallback } from "../../⚛️react-port/🟦️.ts";', 'import { useCallback, useState } from "../../⚛️react-port/🟦️.ts";\nimport { SelectedFileOperationsV1 } from "./🎟️selected-file-operations/🧾️registry.ts";\nimport type { SelectedFileRegistryV1 } from "./🎟️selected-file-operations/🟦️.ts";\nimport type { OpenDocumentSession } from "../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";');
host = replace(host, 'export function useApplyHostEffects(core: ShellCoreAfterSpawnedSession) {', 'export function useApplyHostEffects(core: ShellCoreAfterSpawnedSession) {\n  const [selectedFileOperations] = useState<SelectedFileRegistryV1<OpenDocumentSession["plugin"], OpenDocumentSession>>(() => new SelectedFileOperationsV1());');
host = replace(host, 'baseSession, effect, core, effectOwner, ...(operation === undefined', 'baseSession, effect, core, effectOwner, selectedFileOperations, ...(operation === undefined');
host = replace(host, 'await applyRequestFileOpenEffect({ loadedPlugins, isCurrentEffectOwner, resolvedTargetViewState, effect, baseSession, core, applyDeferredResponse, effectOwner });', 'await applyRequestFileOpenEffect({ loadedPlugins, isCurrentEffectOwner, resolvedTargetViewState, effect, baseSession, core, applyDeferredResponse, effectOwner, selectedFileOperations });');
host = replace(host, 'showTransientNoticeRef, uiTerminologyRef, applyHostEffects });\n\n  useOperationProgressSubscriptions', 'showTransientNoticeRef, uiTerminologyRef, applyHostEffects, selectedFileOperations });\n\n  useOperationProgressSubscriptions');
files.push([hostPath,hostOld,host]);
const loadPath = root + "⚡️host-effects/📥️document-load-effects/🟦️.ts";
const loadOld = await Bun.file(loadPath).text();
let load = replace(loadOld, 'import type { DocumentLoadOperationV1 } from "../../🏁️operation-settle/🟦️.ts";', 'import type { DocumentLoadOperationV1 } from "../../🏁️operation-settle/🟦️.ts";\nimport type { OpenDocumentSession } from "../../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";\nimport { selectedFileDispatchV1, scheduleSelectedReplacementV1, type SelectedFileRegistryV1 } from "../🎟️selected-file-operations/🟦️.ts";');
load = replace(load, 'baseSession, effect, core, effectOwner, operation }: Pick', 'baseSession, effect, core, effectOwner, operation, selectedFileOperations }: Pick');
load = replace(load, '  readonly operation?: DocumentLoadOperationV1;\n})', '  readonly operation?: DocumentLoadOperationV1;\n  readonly selectedFileOperations: SelectedFileRegistryV1<OpenDocumentSession["plugin"], OpenDocumentSession>;\n})');
load = replace(load, '      ownedLoad?.finish(loaded);', '      ownedLoad?.finish(loaded);\n      const persistenceCurrent = () => current() && effectOwner.plugin === pluginEntry.handle && effectOwner.session.pluginId === baseSession.pluginId && effectOwner.session.instanceId === baseSession.instanceId;\n      void scheduleSelectedReplacementV1(selectedFileOperations, core.openDocumentSessionsRef.current, pluginEntry.handle, baseSession.instanceId, operation, loaded, persistenceCurrent, core.failDocumentBackbone);');
load = replace(load, 'effect, baseSession, core, applyDeferredResponse, effectOwner }: Pick', 'effect, baseSession, core, applyDeferredResponse, effectOwner, selectedFileOperations }: Pick');
load = replace(load, '  readonly applyDeferredResponse: EffectInvocationSink;\n  readonly effectOwner:', '  readonly applyDeferredResponse: EffectInvocationSink;\n  readonly selectedFileOperations: SelectedFileRegistryV1<OpenDocumentSession["plugin"], OpenDocumentSession>;\n  readonly effectOwner:');
load = replace(load, '  if (!pluginEntry) return;\n\n  const transfers', '  if (!pluginEntry || (actor === null && (effectOwner.plugin !== pluginEntry.handle || effectOwner.session.pluginId !== baseSession.pluginId || effectOwner.session.instanceId !== baseSession.instanceId))) return;\n\n  const transfers');
load = replace(load, 'makeEffectDispatchOne(pluginEntry, baseSession, applyDeferredResponse, () => isCurrentEffectOwner(effectOwner), resolvedTargetViewState, { causedBy: effectOwner.inputSeq, windowId: baseSession.viewState.windowId ?? null })', 'selectedFileDispatchV1(selectedFileOperations, core.openDocumentSessionsRef.current, pluginEntry.handle, baseSession.instanceId, () => isCurrentEffectOwner(effectOwner), [pluginEntry, baseSession, applyDeferredResponse, () => isCurrentEffectOwner(effectOwner), resolvedTargetViewState, { causedBy: effectOwner.inputSeq, windowId: baseSession.viewState.windowId ?? null }])');
files.push([loadPath,loadOld,load]);
const subscriptionsPath = root + "⚡️host-effects/📡️operation-subscriptions/🟦️.ts";
const subscriptionsOld = await Bun.file(subscriptionsPath).text();
let subscriptions = replace(subscriptionsOld, 'import type { ShellCoreAfterSpawnedSession } from "../../🛫️spawned-session/🟦️.ts";', 'import type { ShellCoreAfterSpawnedSession } from "../../🛫️spawned-session/🟦️.ts";\nimport type { OpenDocumentSession } from "../../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";\nimport type { SelectedFileRegistryV1 } from "../🎟️selected-file-operations/🟦️.ts";');
subscriptions = replace(subscriptions, 'uiTerminologyRef, contributorInstancesRef, contributorRosterKey, applyHostEffects }: Pick', 'uiTerminologyRef, contributorInstancesRef, contributorRosterKey, applyHostEffects, selectedFileOperations }: Pick');
const rosterAnchor = '  readonly contributorRosterKey: string;\n  readonly applyHostEffects:';
if (subscriptions.split(rosterAnchor).length !== 3) throw Error("expected both completion and progress subscription signatures");
subscriptions = subscriptions.replace(rosterAnchor, '  readonly contributorRosterKey: string;\n  readonly selectedFileOperations: SelectedFileRegistryV1<OpenDocumentSession["plugin"], OpenDocumentSession>;\n  readonly applyHostEffects:');
subscriptions = replace(subscriptions, '        if (refresh === null) return;\n        void applyHostEffects(completion.requestedEffects, target, refresh, owner).catch(logUnlessRetiredV1("typed-operation completion effects failed"));', '        const retire = () => selectedFileOperations.retire(plugin, target.instanceId, completion.operation);\n        if (refresh === null) { retire(); return; }\n        void applyHostEffects(completion.requestedEffects, target, refresh, owner).catch(logUnlessRetiredV1("typed-operation completion effects failed")).finally(retire);');
subscriptions = replace(subscriptions, '          if (refresh === null || !target) return;\n          void applyHostEffects(completion.requestedEffects, target, refresh, captureProgramEffectOwner(target)).catch(logUnlessRetiredV1("spawned typed-operation completion effects failed"));', '          const retire = () => selectedFileOperations.retire(entry.handle, spawned.instanceId, completion.operation);\n          if (refresh === null || !target) { retire(); return; }\n          void applyHostEffects(completion.requestedEffects, target, refresh, captureProgramEffectOwner(target)).catch(logUnlessRetiredV1("spawned typed-operation completion effects failed")).finally(retire);');
subscriptions = replace(subscriptions, '        const receiver = target();\n        if (!receiver) return;\n        const owner = captureProgramEffectOwner(receiver);\n        if (!isCurrentEffectOwner(owner)) return;\n        settleOperation(completion);', '        const receiver = target();\n        const retire = () => selectedFileOperations.retire(entry.handle, instanceId, completion.operation);\n        if (!receiver) { retire(); return; }\n        const owner = captureProgramEffectOwner(receiver);\n        if (!isCurrentEffectOwner(owner)) { retire(); return; }\n        settleOperation(completion);');
subscriptions = replace(subscriptions, '        if (refresh !== null) void applyHostEffects(completion.requestedEffects, receiver, refresh, owner).catch(logUnlessRetiredV1("contributor typed-operation completion effects failed"));', '        if (refresh !== null) void applyHostEffects(completion.requestedEffects, receiver, refresh, owner).catch(logUnlessRetiredV1("contributor typed-operation completion effects failed")).finally(retire);\n        else retire();');
files.push([subscriptionsPath,subscriptionsOld,subscriptions]);
const registry = await Bun.file(new URL("selected-file-operation-candidate.ts",ticket)).text();
let coordinator = await Bun.file(new URL("selected-file-dispatch-candidate.ts",ticket)).text();
coordinator = replace(coordinator, './selected-file-operation-candidate', './🧾️registry.ts');
coordinator = replace(coordinator, '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏁️operation-settle/🟦️.ts', '../../🏁️operation-settle/🟦️.ts');
coordinator = replace(coordinator, '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts', '../../../🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts');
files.push([helper+"🧾️registry.ts","",registry],[helper+"🟦️.ts","",coordinator]);
const transpiler = new Bun.Transpiler({loader:"ts"});
for (const [, , after] of files) transpiler.transformSync(after);
const output = files.map(([path,before,after])=>createTwoFilesPatch(before ? "a/"+path : "/dev/null","b/"+path,before,after,"","",{context:3})).join("");
const approval=process.argv.slice(2).find(arg=>arg.startsWith("--apply-sha="));
if(approval===undefined){
  await Bun.write(new URL("selected-file-wiring-candidate.patch",ticket),output);
  console.log(`staged ${files.length} files; no production files written`);
}else{
  const { existsSync, mkdirSync, readFileSync, writeFileSync }=await import("node:fs");
  const { dirname }=await import("node:path");
  const expected=approval.slice("--apply-sha=".length);
  const digest=new Bun.CryptoHasher("sha256").update(output).digest("hex");
  if(digest!==expected)throw Error(`Selected-file patch changed: ${digest}`);
  const verify=(path:string,before:string)=>{
    const present=existsSync(path);
    if(present!==(before.length>0)||(present&&readFileSync(path,"utf8")!==before))throw Error(`Shared source changed: ${path}`);
  };
  for(const [path,before] of files)verify(path,before);
  for(const [path,before,after] of files){
    verify(path,before);
    if(before.length===0)mkdirSync(dirname(path),{recursive:true});
    writeFileSync(path,after,{flag:before.length===0?"wx":"w"});
    console.log(path);
  }
}
