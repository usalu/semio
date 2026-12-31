/** 📡️ The operation completion, diagnostic and progress subscriptions of the host effects hook.
 *
 * 🧱️ Child hook module of {@link ../🟦️.ts | useApplyHostEffects}: runs the original `useEffect` statements in order. */
import { currentShellLocaleV1 } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { diagnosticSentenceV1 } from "../../../🛠️ShellHelpers/🗯️fault-sentences/🟦️.ts";
import { operationFaultIsQuietV1, operationFaultIsSettlingV1 } from "../../../🔌️PluginRuntime/📬️typed-result/🟦️.ts";
import type { PluginOperationCompletion } from "../../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";
import { backgroundWorkOvertakenV1 } from "../../🏁️operation-settle/background-fault.ts";
import { createProgressRefreshPacerV1 } from "../../../🛠️ShellHelpers/🔄️ui-refresh/⏱️progress-pacer/🟦️.ts";
import { mergeUiDirtyScopeV1 } from "../../../🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import { settleShellOperationCauseV1, shellOperationCauseV1 } from "../../🚧️agent-replacement-guard/🟦️";
import { subscribeContributorOperationLeasesV1 } from "./🎟️contributors/🟦️.ts";
import { useEffect } from "../../../⚛️react-port/🟦️.ts";
import { type Effect, type UiDirtyScope } from "@semio-tech/framework";
import { spawnedProgramViewStateV1 } from "../../🪟️spawned-program/🟦️.ts";
import { type ActiveSession } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { settledFaultNoticeV1 } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { typedOperationCompletionRefreshV1 } from "../../../🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import { operationProgressPartsV1, type OperationProgressV1 } from "../../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import { logUnlessRetiredV1 } from "../../🧱️built-node-stores/🟦️.ts";
import type { ShellCoreAfterSpawnedSession } from "../../🛫️spawned-session/🟦️.ts";
import { completionFaultNotifiesV1, refusedCompletionNoticeV1 } from "../../🎯️input-ledger/🟦️.ts";

const shellFaultSubscribers = new Map<number, number>();

/** 🧬️ Gives a completion's effects the input that started its operation, so what that input caused stays attributed. */
function attributedEffectOwnerV1<Owner extends { inputSeq: number | null }>(owner: Owner, target: Readonly<{ pluginId: string; instanceId: number }>, operation: bigint): Owner {
  owner.inputSeq = shellOperationCauseV1(target.pluginId, target.instanceId, operation) ?? owner.inputSeq;
  return owner;
}

/**
 * 🛰️ Applies terminal operation publications and shows the operation diagnostics for the active and spawned receivers.
 *
 * 🏁️ Applies one retained typed operation's terminal publication. The command that started the
 * operation resolved on its FIRST reactor turn — its `InvocationResult` carries no outcome at all —
 * so a selection like "open the Nakagin example" used to leave the outliner, the inspection panel
 * and the History list showing the previous document forever. `PluginWasmHandle
 * .subscribeOperationCompletions` is the only carrier of that outcome: the operation's own history
 * delta, its final `UiDirtyScope`, and every host effect its continuation turns requested.
 *
 * 🫥️ What this pass is owed is decided by {@link typedOperationCompletionRefreshV1}, never by the
 * admitting reply: an admission reports `mutationCount: 0` for every typed operation, and a completion
 * that dirtied nothing, patched no history and requested no effect owes no pass at all — a retained
 * operation completes on every drain poll, so paying for those is a refresh storm (wave B27 §2).
 *
 * 🏁️🪟️ The SAME terminal-publication subscription, for every spawned program. The session effect
 * subscribes `session.pluginId`/`session.instanceId` and nothing else, so a spawned foreign editor's
 * typed operations completed into the void: no history delta, no final `UiDirtyScope`, none of the
 * continuation turns' effects — and `settleOperation` was never called, so every `onAction` on a
 * spawned program waited out the full {@link OPERATION_SETTLE_WATCHDOG_MS} watchdog.
 *
 * 🧯️ Measured live inside `s`: `addLayer` on a spawned `draw` DID add the layer, and the window kept
 * reading `1 layer · 0 selected` until the next unrelated interaction re-fetched it
 * (`🗑️generated/s5-action-{8,11}.txt`, ticket 26/09/18 S5 §4.3). `applyHostEffects` on a spawned base
 * session already routes to `refreshSpawnedUi`, so the completion pass needs no spawned-specific
 * branch of its own — only an owner.
 */
export function useOperationCompletionSubscriptions({ session, loadedPluginsRef, settleOperation, applyHistoryPatch, captureProgramEffectOwner, applyLeftoverInteractionView, dropForRetiredInstance, isCurrentEffectOwner, hostMode, spawnedAppsRef, spawnedRosterKey, spawnedWorkspacesRef, showTransientNoticeRef, uiTerminologyRef, contributorInstancesRef, contributorRosterKey, applyHostEffects }: Pick<ShellCoreAfterSpawnedSession, "session" | "loadedPluginsRef" | "settleOperation" | "applyHistoryPatch" | "captureProgramEffectOwner" | "applyLeftoverInteractionView" | "dropForRetiredInstance" | "isCurrentEffectOwner" | "hostMode" | "spawnedAppsRef" | "spawnedRosterKey" | "spawnedWorkspacesRef" | "showTransientNoticeRef" | "contributorInstancesRef" | "uiTerminologyRef"> & {
  readonly contributorRosterKey: string;
  readonly applyHostEffects: (effects: readonly Effect[], baseSession: ActiveSession, uiScope: UiDirtyScope | undefined, effectOwner: ReturnType<ShellCoreAfterSpawnedSession["captureEffectOwner"]>) => Promise<void>;
}) {
  /** 🧯️ The one place every finished operation passes: a fault is never only a console line. */
  const sayRefused = (completion: PluginOperationCompletion): void => {
    const { instanceId, operation } = completion;
    const quiet = operationFaultIsQuietV1(instanceId, operation);
    const settling = operationFaultIsSettlingV1(instanceId, operation);
    const text = refusedCompletionNoticeV1(completion, document.documentElement.lang, !completionFaultNotifiesV1(quiet, settling, shellFaultSubscribers.has(instanceId)));
    if (text !== null) showTransientNoticeRef.current(text, "error", completion!.fault!.fault.code);
  };

  useEffect(() => {
    if (!session) return;
    const plugin = loadedPluginsRef.current.find((entry) => entry.handle.pluginId === session.pluginId)?.handle;
    if (!plugin) return;
    const target = session;
    try {
      return plugin.subscribeOperationCompletions(target.instanceId, (completion) => {
        settleOperation(plugin, completion);
        sayRefused(completion);
        applyHistoryPatch(completion.historyPatch, false, { pluginId: target.pluginId, instanceId: target.instanceId });
        const refresh = typedOperationCompletionRefreshV1(completion);
        const owner = captureProgramEffectOwner(target);
        if (refresh === null) return;
        void applyHostEffects(completion.requestedEffects, target, refresh, attributedEffectOwnerV1(owner, target, completion.operation)).catch(logUnlessRetiredV1("typed-operation completion effects failed"));
        settleShellOperationCauseV1(target.pluginId, target.instanceId, completion.operation, completion.fault !== undefined);
      });
    } catch (error) {
      return;
    }
  }, [applyHistoryPatch, applyLeftoverInteractionView, applyHostEffects, captureProgramEffectOwner, dropForRetiredInstance, isCurrentEffectOwner, session, settleOperation]);

  useEffect(() => {
    if (!hostMode || !session) return;
    const disposers: (() => void)[] = [];
    for (const spawned of spawnedAppsRef.current) {
      const entry = loadedPluginsRef.current.find((candidate) => candidate.handle.pluginId === spawned.pluginId);
      const app = entry?.manifest.apps.find((candidate) => candidate.id === spawned.appId);
      if (!entry || !app) continue;
      const liveTarget = (): ActiveSession | null => {
        const workspace = spawnedWorkspacesRef.current.read(spawned);
        return workspace ? { pluginId: spawned.pluginId, instanceId: spawned.instanceId, app, viewState: spawnedProgramViewStateV1(session.viewState, app, workspace.activeModeId) } : null;
      };
      try {
        const dispose = entry.handle.subscribeOperationCompletions(spawned.instanceId, (completion) => {
          settleOperation(entry.handle, completion);
          sayRefused(completion);
          applyHistoryPatch(completion.historyPatch, false, { pluginId: spawned.pluginId, instanceId: spawned.instanceId });
          const refresh = typedOperationCompletionRefreshV1(completion);
          const target = liveTarget();
          if (refresh === null || !target) return;
          void applyHostEffects(completion.requestedEffects, target, refresh, attributedEffectOwnerV1(captureProgramEffectOwner(target), target, completion.operation)).catch(logUnlessRetiredV1("spawned typed-operation completion effects failed"));
          settleShellOperationCauseV1(target.pluginId, target.instanceId, completion.operation, completion.fault !== undefined);
        });
        if (typeof dispose === "function") disposers.push(dispose);
      } catch (error) {
        console.warn(`[os-shell] spawned operation-completion subscription refused for ${spawned.pluginId}#${spawned.instanceId}`, error);
      }
    }
    return () => {
      for (const dispose of disposers) dispose();
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [hostMode, session, spawnedRosterKey, applyHistoryPatch, applyHostEffects, captureProgramEffectOwner, settleOperation]);

  useEffect(() => {
    if (!session) return;
    return subscribeContributorOperationLeasesV1(contributorInstancesRef, (lease, instanceId, current) => {
      const entry = loadedPluginsRef.current.find(candidate => candidate.handle.pluginId === lease.pluginId);
      const app = entry?.manifest.apps.find(candidate => candidate.id === lease.appId);
      if (!entry || !app) return;
      const target = (): ActiveSession | null => current() && lease.viewState ? { pluginId: lease.pluginId, instanceId, app, viewState: lease.viewState } : null;
      const dispose = entry.handle.subscribeOperationCompletions(instanceId, completion => {
        const receiver = target();
        if (!receiver) return;
        const owner = captureProgramEffectOwner(receiver);
        if (!isCurrentEffectOwner(owner)) return;
        settleOperation(entry.handle, completion);
        sayRefused(completion);
        applyHistoryPatch(completion.historyPatch, false, { pluginId: lease.pluginId, instanceId });
        const refresh = typedOperationCompletionRefreshV1(completion);
        if (refresh !== null) void applyHostEffects(completion.requestedEffects, receiver, refresh, attributedEffectOwnerV1(owner, receiver, completion.operation)).catch(logUnlessRetiredV1("contributor typed-operation completion effects failed"));
        settleShellOperationCauseV1(receiver.pluginId, receiver.instanceId, completion.operation, completion.fault !== undefined);
      });
      let diagnostics: (() => void) | undefined;
      try {
        diagnostics = entry.handle.subscribeOperationDiagnostics(instanceId, ({ token, diagnostic }) => {
          const receiver = target();
          if (!receiver || token.receiver !== instanceId || !isCurrentEffectOwner(captureProgramEffectOwner(receiver))) return;
          showTransientNoticeRef.current(diagnosticSentenceV1(diagnostic, currentShellLocaleV1()), diagnostic.severity === "fatal" ? "error" : diagnostic.severity, diagnostic.code);
        });
      } catch (error) { dispose(); throw error; }
      return () => { dispose(); diagnostics?.(); };
    }, logUnlessRetiredV1("contributor operation-completion subscription failed"));
  }, [session, contributorInstancesRef, contributorRosterKey, loadedPluginsRef, settleOperation, applyHistoryPatch, captureProgramEffectOwner, isCurrentEffectOwner, applyHostEffects, showTransientNoticeRef]);

  useEffect(() => {
    if (!session) return;
    const instances = [{ pluginId: session.pluginId, instanceId: session.instanceId, appId: session.app.id }, ...(hostMode ? spawnedAppsRef.current : [])];
    const disposers: (() => void)[] = [];
    for (const instance of instances) {
      const loaded = loadedPluginsRef.current.find(entry => entry.handle.pluginId === instance.pluginId);
      const plugin = loaded?.handle;
      if (!plugin) continue;
      disposers.push(plugin.subscribeOperationDiagnostics(instance.instanceId, ({ token, diagnostic }) => {
        if (token.receiver !== instance.instanceId) return;
        const severity = diagnostic.severity === "fatal" ? "error" : diagnostic.severity;
        showTransientNoticeRef.current(diagnosticSentenceV1(diagnostic, currentShellLocaleV1()), severity, diagnostic.code);
      }));
      const app = loaded?.manifest.apps.find(candidate => candidate.id === instance.appId);
      const disposeFault = plugin.subscribeOperationFaults(instance.instanceId, error => {
        if (backgroundWorkOvertakenV1(error.fault.code)) { console.debug(`[os-shell] background work overtaken by a newer document: ${error.fault.message}`); return; }
        const notice = settledFaultNoticeV1(error.fault, app, uiTerminologyRef.current);
        showTransientNoticeRef.current(notice.text, notice.kind === "fatal" ? "error" : notice.kind, notice.code);
      });
      shellFaultSubscribers.set(instance.instanceId, (shellFaultSubscribers.get(instance.instanceId) ?? 0) + 1);
      disposers.push(() => { disposeFault(); const count = shellFaultSubscribers.get(instance.instanceId) ?? 0; if (count <= 1) shellFaultSubscribers.delete(instance.instanceId); else shellFaultSubscribers.set(instance.instanceId, count - 1); });
    }
    return () => { for (const dispose of disposers) dispose(); };
  }, [hostMode, session, spawnedRosterKey]);
}

/**
 * 📈️ Renders a running operation's process through the ui-refresh lane for the session and every spawned program.
 *
 * 🎞️ Renders a running operation's process while it runs: every mid-operation refresh a tool run asks for (its trace,
 * provisional pieces, progress) goes through the ui-refresh lane, whose coalescer merges what arrives while a pass is in
 * flight — the operation never waits on the renderer, and the renderer shows as much of the process as it keeps up with.
 *
 * 🎞️🪟️ The SAME mid-operation progress lane, for every spawned program. The session effect
 * subscribes `session.instanceId` alone, so a spawned editor's running operation — a tool run's
 * trace, a mounted analysis's provisional pieces, a fill plan's progress — reached no window at
 * all: the human watched a frozen canvas until the terminal completion landed. Measured as
 * still-session-only by S6 (§2, `🏛️ShellHost` `subscribeOperationProgress`/
 * `subscribeSpawnedJobProgress`), which is the last of the six session-only decision sites S5
 * started on.
 */
export function useOperationProgressSubscriptions({ session, loadedPluginsRef, applyHistoryPatch, captureProgramEffectOwner, dropForRetiredInstance, hostMode, spawnedAppsRef, spawnedRosterKey, spawnedWorkspacesRef, contributorInstancesRef, contributorRosterKey, isCurrentEffectOwner, applyHostEffects }: Pick<ShellCoreAfterSpawnedSession, "session" | "loadedPluginsRef" | "applyHistoryPatch" | "captureProgramEffectOwner" | "dropForRetiredInstance" | "hostMode" | "spawnedAppsRef" | "spawnedRosterKey" | "spawnedWorkspacesRef" | "contributorInstancesRef" | "isCurrentEffectOwner"> & {
  readonly contributorRosterKey: string;
  readonly applyHostEffects: (effects: readonly Effect[], baseSession: ActiveSession, uiScope: UiDirtyScope | undefined, effectOwner: ReturnType<ShellCoreAfterSpawnedSession["captureEffectOwner"]>) => Promise<void>;
}) {
  useEffect(() => {
    if (!session) return;
    const plugin = loadedPluginsRef.current.find((entry) => entry.handle.pluginId === session.pluginId)?.handle;
    if (!plugin) return;
    const target = session;
    const paced = createProgressRefreshPacerV1<UiDirtyScope>({ merge: mergeUiDirtyScopeV1, apply: (scope) => applyHostEffects([], target, scope, captureProgramEffectOwner(target)).catch(logUnlessRetiredV1("typed-operation progress refresh failed")) });
    try {
      const unsubscribeOperations = plugin.subscribeOperationProgress(target.instanceId, (progress: OperationProgressV1) => {
        const { scope, historyPatch } = operationProgressPartsV1(progress);
        applyHistoryPatch(historyPatch, false, { pluginId: target.pluginId, instanceId: target.instanceId });
        if (scope.kind === "none") return;
        paced.request(scope);
      });
      const unsubscribeJobs = plugin.subscribeSpawnedJobProgress?.(target.instanceId, () => {
        void applyHostEffects([], target, { kind: "full" }, captureProgramEffectOwner(target)).catch(logUnlessRetiredV1("spawned job progress refresh failed"));
      });
      const unsubscribeEffects = plugin.subscribeUnsolicitedHostEffects?.(target.instanceId, effects => {
        const owner = captureProgramEffectOwner(target);
        if (!isCurrentEffectOwner(owner)) return false;
        void applyHostEffects(effects, target, { kind: "none" }, owner).catch(logUnlessRetiredV1("unsolicited host effects failed"));
        return true;
      });
      return () => {
        unsubscribeOperations();
        unsubscribeJobs?.();
        unsubscribeEffects?.();
        paced.dispose();
      };
    } catch (error) {
      return;
    }
  }, [applyHistoryPatch, applyHostEffects, captureProgramEffectOwner, dropForRetiredInstance, isCurrentEffectOwner, session]);

  useEffect(() => {
    if (!hostMode || !session) return;
    const disposers: (() => void)[] = [];
    for (const spawned of spawnedAppsRef.current) {
      const entry = loadedPluginsRef.current.find((candidate) => candidate.handle.pluginId === spawned.pluginId);
      const app = entry?.manifest.apps.find((candidate) => candidate.id === spawned.appId);
      if (!entry || !app) continue;
      const liveTarget = (): ActiveSession | null => {
        const workspace = spawnedWorkspacesRef.current.read(spawned);
        return workspace ? { pluginId: spawned.pluginId, instanceId: spawned.instanceId, app, viewState: spawnedProgramViewStateV1(session.viewState, app, workspace.activeModeId) } : null;
      };
      const paced = createProgressRefreshPacerV1<UiDirtyScope>({ merge: mergeUiDirtyScopeV1, apply: async (scope) => {
        const target = liveTarget();
        if (target) await applyHostEffects([], target, scope, captureProgramEffectOwner(target)).catch(logUnlessRetiredV1("spawned typed-operation progress refresh failed"));
      } });
      try {
        const unsubscribeOperations = entry.handle.subscribeOperationProgress(spawned.instanceId, (progress: OperationProgressV1) => {
          const { scope, historyPatch } = operationProgressPartsV1(progress);
          applyHistoryPatch(historyPatch, false, { pluginId: spawned.pluginId, instanceId: spawned.instanceId });
          if (scope.kind !== "none") paced.request(scope);
        });
        const unsubscribeJobs = entry.handle.subscribeSpawnedJobProgress?.(spawned.instanceId, () => {
          const target = liveTarget();
          if (!target) return;
          void applyHostEffects([], target, { kind: "full" }, captureProgramEffectOwner(target)).catch(logUnlessRetiredV1("spawned job progress refresh failed"));
        });
        const unsubscribeEffects = entry.handle.subscribeUnsolicitedHostEffects?.(spawned.instanceId, effects => {
          const target = liveTarget();
          if (!target) return false;
          const owner = captureProgramEffectOwner(target);
          if (!isCurrentEffectOwner(owner)) return false;
          void applyHostEffects(effects, target, { kind: "none" }, owner).catch(logUnlessRetiredV1("spawned unsolicited host effects failed"));
          return true;
        });
        disposers.push(() => {
          unsubscribeOperations();
          unsubscribeJobs?.();
          unsubscribeEffects?.();
          paced.dispose();
        });
      } catch (error) {
        console.warn(`[os-shell] spawned operation-progress subscription refused for ${spawned.pluginId}#${spawned.instanceId}`, error);
      }
    }
    return () => {
      for (const dispose of disposers) dispose();
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [hostMode, session, spawnedRosterKey, applyHistoryPatch, applyHostEffects, captureProgramEffectOwner, isCurrentEffectOwner]);
  useEffect(() => {
    if (!session) return;
    return subscribeContributorOperationLeasesV1(contributorInstancesRef, (lease, instanceId, current) => {
      const entry = loadedPluginsRef.current.find(candidate => candidate.handle.pluginId === lease.pluginId);
      const app = entry?.manifest.apps.find(candidate => candidate.id === lease.appId);
      if (!entry || !app) return;
      const target = (): ActiveSession | null => current() && lease.viewState ? { pluginId: lease.pluginId, instanceId, app, viewState: lease.viewState } : null;
      const operations = entry.handle.subscribeOperationProgress(instanceId, progress => {
        const receiver = target();
        if (!receiver) return;
        const owner = captureProgramEffectOwner(receiver);
        if (!isCurrentEffectOwner(owner)) return;
        const { scope, historyPatch } = operationProgressPartsV1(progress);
        applyHistoryPatch(historyPatch, false, { pluginId: lease.pluginId, instanceId });
        if (scope.kind !== "none") void applyHostEffects([], receiver, scope, owner).catch(logUnlessRetiredV1("contributor typed-operation progress refresh failed"));
      });
      let jobs: (() => void) | undefined;
      let effects: (() => void) | undefined;
      try {
        effects = entry.handle.subscribeUnsolicitedHostEffects?.(instanceId, requested => {
          const receiver = target();
          if (!receiver) return false;
          const owner = captureProgramEffectOwner(receiver);
          if (!isCurrentEffectOwner(owner)) return false;
          void applyHostEffects(requested, receiver, { kind: "none" }, owner).catch(logUnlessRetiredV1("contributor unsolicited host effects failed"));
          return true;
        });
        jobs = entry.handle.subscribeSpawnedJobProgress?.(instanceId, () => {
          const receiver = target();
          if (!receiver) return;
          const owner = captureProgramEffectOwner(receiver);
          if (isCurrentEffectOwner(owner)) void applyHostEffects([], receiver, { kind: "full" }, owner).catch(logUnlessRetiredV1("contributor spawned-job progress refresh failed"));
        });
      } catch (error) { operations(); effects?.(); throw error; }
      return () => { operations(); jobs?.(); effects?.(); };
    }, logUnlessRetiredV1("contributor operation-progress subscription failed"));
  }, [session, contributorInstancesRef, contributorRosterKey, loadedPluginsRef, applyHistoryPatch, captureProgramEffectOwner, isCurrentEffectOwner, applyHostEffects]);

}
