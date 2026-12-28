import { encodeAppCommandInvocation, windowActionInvocation } from "../📨️window-invocation/🟦️.ts";
import { declareAgentDispatchV1, type AgentDispatchV1 } from "../🚧️agent-replacement-guard/🟦️";
import { ownedCallerViewContextV1 } from "../📨️program-invocation/🟦️.ts";
import { windowViewContext, parseResolvedPluginViewState, type AppDefinition, type ResolvedPluginViewState } from "@semio-tech/framework";
/** 🌉️ Runs live agent artifact commands through the shell's owned action lane. */
import { encodeChannelBase64, LIVE_REPLACEMENT_WARNING_V1, shellAppFault, type ShellAppFrameV1, type ShellAppCommandV1 } from "@semio-tech/framework/mcp/channel";
import { guestWindowIdV1, programArtifactRefV1, spawnedIdOfWindowInstanceV1, spawnedWindowInstanceIdV1 } from "../🪟️spawned-program/🟦️.ts";
import type { InputOutcomeV1, ShellInputActionV1 } from "../🎯️input-ledger/🟦️.ts";
import type { ActiveSession } from "../../🐚️Shell/📦️program-sessions/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { answerAgentGuestCallV1, defaultAgentTiming, type AgentArtifactTimingV1, type AgentGuestOperationV1, type AgentPluginPortsV1 } from "./📖️guest-calls/🟦️.ts";

export type { AgentArtifactTimingV1 } from "./📖️guest-calls/🟦️.ts";

type RefV1<T> = Readonly<{ current: T }>;
type VerbV1 = Readonly<{ id: string }>;
type AppV1 = AppDefinition;
type ActionLifecycleV1 = Readonly<{ started: (control: Readonly<{ operationId: string; generation: string; cancel: () => void | Promise<unknown> }>) => void }>;
export type AgentArtifactPortsV1 = Readonly<{
  agentDeferredPlansRef: RefV1<Map<string, string>>;
  sessionRef: RefV1<Readonly<Pick<ActiveSession, "pluginId" | "instanceId" | "app" | "viewState">> | null | undefined>;
  spawnedAppsRef: RefV1<readonly Readonly<{ id: string; pluginId: string; appId: string; instanceId: number }>[]>;
  loadedPluginsRef: RefV1<readonly Readonly<{ handle: AgentPluginPortsV1; manifest: Readonly<{ apps: readonly AppV1[]; commands?: readonly VerbV1[] }> }>[]>;
  onActionRef: RefV1<(action: ShellInputActionV1, origin?: undefined, propagate?: false, lifecycle?: ActionLifecycleV1) => Promise<InputOutcomeV1>>;
  activeWindowIdRef: RefV1<string | null | undefined>;
  ownsWindow?: (instanceId: string, pluginId: string, windowId: string, windowKindId?: string) => boolean;
  viewStateOf?: (instanceId: number) => ResolvedPluginViewState | null;
  changeMode?: (instanceId: number, modeId: string) => boolean;
}>;

type InvocationKindV1 = "action" | "appCommand" | "modeCommand" | "pluginCommand";
type AgentDeferredPlanV1 = Readonly<{ pluginId: string; appId: string; instanceId: string; windowKindId: string; deferredAction: string; invocationKind: InvocationKindV1; modeId: string; args: Record<string, unknown>; context?: ResolvedPluginViewState; ownerWindowId?: string }>;

/** 🧫️ Validates the language-neutral deferred plan before the shell acknowledges preparation. */
export function decodeAgentDeferredPlanV1(text: string): AgentDeferredPlanV1 | null {
  try {
    const value: unknown = JSON.parse(text);
    if (value === null || typeof value !== "object" || Array.isArray(value)) return null;
    const plan = value as Record<string, unknown>;
    if (![8, 9, 10].includes(Object.keys(plan).length) || Object.keys(plan).some(key => !["pluginId","appId","instanceId","windowKindId","deferredAction","invocationKind","modeId","args","context","ownerWindowId"].includes(key)) || !["pluginId", "appId", "instanceId", "windowKindId", "deferredAction"].every(key => typeof plan[key] === "string" && plan[key].length > 0)) return null;
    if (typeof plan.invocationKind !== "string" || !["action", "appCommand", "modeCommand", "pluginCommand"].includes(plan.invocationKind) || typeof plan.modeId !== "string") return null;
    if (plan.args === null || typeof plan.args !== "object" || Array.isArray(plan.args)) return null;
    if (plan.ownerWindowId !== undefined && (typeof plan.ownerWindowId !== "string" || !plan.ownerWindowId.trim())) return null;
    if (plan.context !== undefined) plan.context = parseResolvedPluginViewState(plan.context);
    return plan as AgentDeferredPlanV1;
  } catch {
    return null;
  }
}

/** 🎚️ Which open session a mode switch moves: a spawned one by its id, the primary one as `null`, or none. */
export function agentModeTargetV1(primaryInstanceId: number | undefined, spawned: readonly Readonly<{ id: string; instanceId: number }>[], instanceId: number, declaredModes: readonly string[], modeId: string): Readonly<{ spawnedId: string | null }> | null {
  if (!declaredModes.includes(modeId)) return null;
  if (primaryInstanceId === instanceId) return { spawnedId: null };
  const target = spawned.find((entry) => entry.instanceId === instanceId);
  return target ? { spawnedId: target.id } : null;
}

/** 🗿️ Creates an instance-addressed route without mounting the shell chrome. */
export function createAgentArtifactRouteV1({ agentDeferredPlansRef, sessionRef, spawnedAppsRef, loadedPluginsRef, onActionRef, activeWindowIdRef, ownsWindow, viewStateOf, changeMode }: AgentArtifactPortsV1, timing: AgentArtifactTimingV1 = defaultAgentTiming): (request: Readonly<{ seq: bigint; instanceId: string; command: ShellAppCommandV1 }>, notice: (frame: ShellAppFrameV1) => void) => Promise<readonly ShellAppFrameV1[]> {
    const deferred = agentDeferredPlansRef.current;
    const approvedReplacements = new Set<string>();
    const announcedReplacements = new Set<string>();
    const followUps = new Map<string, AgentDispatchV1>();
    const pending = new Map<string, { cancelled: boolean; cancel?: () => void | Promise<unknown> }>();
    const commandKey = (instanceId: string, seq: bigint | number | string): string => JSON.stringify([instanceId, String(seq)]);
    return async (request, notice): Promise<readonly ShellAppFrameV1[]> => {
      const reportFinal = (run: AgentDispatchV1, txnId: string): void => run.reportedFinal(() => notice({ kind: "state", state: { lateReplacement: { txnId } } }));
      if (request.command.kind === "cancel") {
        const operation = pending.get(commandKey(request.instanceId, request.command.cancelSeq));
        if (!operation) return [shellAppFault("app.command.rejected", `command ${request.command.cancelSeq} has no cancellable shell action for this instance`)];
        if (!operation.cancelled) {
          operation.cancelled = true;
          await operation.cancel?.();
        }
        return [shellAppFault("budget.exceeded", `the gateway cancelled command ${request.command.cancelSeq}`)];
      }
      const session = sessionRef.current;
      if (!session) return [shellAppFault("plugin.unavailable", "no plugin session is established in this shell — open an artifact here before driving it from an agent")];
      const spawnedTarget = spawnedAppsRef.current.find((entry) => String(entry.instanceId) === request.instanceId);
      const spawnedTargetApp = spawnedTarget ? loadedPluginsRef.current.find((entry) => entry.handle.pluginId === spawnedTarget.pluginId)?.manifest.apps.find((candidate) => candidate.id === spawnedTarget.appId) : undefined;
      const live =
        request.instanceId === String(session.instanceId)
          ? { pluginId: session.pluginId, instanceId: session.instanceId, app: session.app }
          : spawnedTarget && spawnedTargetApp
            ? { pluginId: spawnedTarget.pluginId, instanceId: spawnedTarget.instanceId, app: spawnedTargetApp }
            : null;
      if (!live) {
        const open = [`${session.pluginId}:${session.app.id}:${session.instanceId}`, ...spawnedAppsRef.current.map((entry) => `${entry.pluginId}:${entry.appId}:${entry.instanceId}`)].join(", ");
        return [shellAppFault("plugin.unavailable", `this shell has no open instance \`${request.instanceId}\` — the agent addressed an instance this shell has closed (open: ${open})`)];
      }
      const ownsPlan = (plan: AgentDeferredPlanV1): boolean => plan.pluginId === live.pluginId && plan.appId === live.app.id && plan.instanceId === String(live.instanceId);
      const ownsAddressedWindow = (windowId: string, windowKindId: string): boolean =>
        ownsWindow?.(String(live.instanceId), live.pluginId, windowId, windowKindId === "*" ? undefined : windowKindId) === true;
      const actionWindowKind = (action: string, windowId: string | undefined): string | null => {
        const kinds = live.app.windowKinds.filter(kind => kind.actions?.some(declared => declared.id === action));
        if (!kinds.length) return live.app.actions?.some(declared => declared.id === action) ? "*" : null;
        return kinds.find(kind => windowId && ownsAddressedWindow(windowId, kind.id))?.id ?? null;
      };
      const holdsOwner = (owner: Readonly<{ ownerPluginId?: string; ownerWindowId?: string; ownerArtifactRef?: string }>, windowKindId: string): boolean =>
        owner.ownerPluginId === live.pluginId && !!owner.ownerWindowId && owner.ownerArtifactRef === programArtifactRefV1(live.pluginId, live.app.id, live.instanceId) && ownsAddressedWindow(owner.ownerWindowId, windowKindId);
      const ownerRefusal = (): ShellAppFrameV1 => shellAppFault("app.command.rejected", "the named plugin, window and artifact do not own this call — Plugin, Fenster und Artefakt gehören nicht zu diesem Aufruf");
      const declaredPlan = (plan: AgentDeferredPlanV1): boolean => {
        if (plan.ownerWindowId && (!ownsAddressedWindow(plan.ownerWindowId, plan.windowKindId) || (plan.context?.windowId && plan.context.windowId !== plan.ownerWindowId))) return false;
        if (!plan.ownerWindowId && plan.windowKindId !== "*" && plan.context?.windowId && !ownsAddressedWindow(plan.context.windowId, plan.windowKindId)) return false;
        if (plan.invocationKind === "action") return plan.modeId === "" && actionWindowKind(plan.deferredAction, plan.ownerWindowId ?? plan.context?.windowId) === plan.windowKindId;
        if (plan.windowKindId !== "*") return false;
        if (plan.invocationKind === "modeCommand") return (live.app.modes ?? []).some(mode => mode.id === plan.modeId && mode.commands?.some(command => command.id === plan.deferredAction));
        if (plan.modeId !== "") return false;
        const commands = plan.invocationKind === "appCommand" ? live.app.commands : loadedPluginsRef.current.find(entry => entry.handle.pluginId === live.pluginId)?.manifest.commands;
        return commands?.some(command => command.id === plan.deferredAction) ?? false;
      };
      const transactionKey = (txnId: string): string => JSON.stringify([live.pluginId, live.app.id, String(live.instanceId), txnId]);
      const guestCall = (command: ShellAppCommandV1, operation: AgentGuestOperationV1 = { cancelled: false }): Promise<ShellAppFrameV1> =>
        answerAgentGuestCallV1(loadedPluginsRef.current.find((entry) => entry.handle.pluginId === live.pluginId)?.handle, { pluginId: live.pluginId, instanceId: live.instanceId, artifactRef: `${live.pluginId}:${live.app.id}:${live.instanceId}` }, command, operation, timing);
      const readHistory = (): Promise<ShellAppFrameV1> => guestCall({ kind: "readHistory" });
      let settledOutput: unknown;
      let dispatched: AgentDispatchV1 | undefined;
      const replacesDocument = async (invocationKind: InvocationKindV1, windowKindId: string, verb: string, args: Record<string, unknown>, context: ResolvedPluginViewState | undefined, requestedWindowId: string): Promise<boolean> => {
        const preview = loadedPluginsRef.current.find((entry) => entry.handle.pluginId === live.pluginId)?.handle.previewReplacement;
        const actions = windowKindId === "*" ? live.app.actions : live.app.windowKinds.find(kind => kind.id === windowKindId)?.actions;
        const declared = invocationKind === "action" ? actions?.find(action => action.id === verb)
          : invocationKind === "appCommand" ? live.app.commands?.find(command => command.id === verb) : undefined;
        if (!preview || !declared?.semantics?.effects.destructive) return false;
        const ids = spawnedAppsRef.current.map(app => app.id);
        const guestWindow = guestWindowIdV1(requestedWindowId, ids);
        const guestKind = windowKindId === "*"
          ? live.app.windowKinds.find(kind => ownsAddressedWindow(requestedWindowId, kind.id))?.id
          : windowKindId;
        const windows = guestWindow && guestKind ? [{ id: guestWindow, windowKindId: guestKind }] : [];
        const retained = viewStateOf?.(live.instanceId) ?? (spawnedTarget ? undefined : session.viewState);
        const view = retained ?? context;
        if (!view) return false;
        const projected = guestWindow && guestKind
          ? windowViewContext({ ...view, windowInstances: view.windowInstances ?? windows }, guestWindow)
          : view;
        if (!projected) return false;
        const previewView = context ? ownedCallerViewContextV1(context, projected, spawnedTarget?.id ?? null, ids) : parseResolvedPluginViewState(projected);
        if (!previewView) return false;
        const invocation = invocationKind === "action"
          ? { action: windowActionInvocation({ ...session, pluginId: live.pluginId, instanceId: live.instanceId, app: live.app, viewState: previewView }, { controllerId: live.app.controllerId, action: verb, args }, windows, guestWindow) }
          : { command: JSON.parse(encodeAppCommandInvocation(live.pluginId, live.app, verb, args)) };
        try {
          return await preview(live.instanceId, invocation, previewView);
        } catch (error) {
          console.warn("[os-shell] replacement preview failed; the run is asked about when it starts", live.pluginId, verb, error);
          return false;
        }
      };
      const dispatchVerb = async (action: string, args: Record<string, unknown>, windowKindId = "*", plan?: AgentDeferredPlanV1, approved = false, expectsLoad = false): Promise<ShellAppFrameV1 | null> => {
        const active = activeWindowIdRef.current;
        const spawnedIds = spawnedAppsRef.current.map(entry => entry.id);
        const activeOwner = active ? spawnedIdOfWindowInstanceV1(active, spawnedIds) : null;
        const ownsActive = spawnedTarget ? activeOwner === spawnedTarget.id : activeOwner === null;
        const useActive = windowKindId === "*" && active && ownsActive;
        const windowId = windowKindId === "*" ? live.app.windowKinds[0]?.id : windowKindId;
        const targetWindow = plan?.ownerWindowId ?? plan?.context?.windowId ?? (useActive ? active : windowId && spawnedTarget ? spawnedWindowInstanceIdV1(spawnedTarget.id, windowId) : windowId);
        if (!targetWindow) return shellAppFault("channel.not-wired", `app \`${live.app.id}\` declares no window through which this shell can dispatch an agent action`);
        const key = commandKey(request.instanceId, request.seq);
        if (pending.has(key)) return shellAppFault("transaction.instance-busy", `command ${request.seq} is already executing for this instance`);
        const operation: { cancelled: boolean; cancel?: () => void | Promise<unknown> } = { cancelled: false };
        pending.set(key, operation);
        const actionWindow = !plan || plan.invocationKind === "action" ? targetWindow : undefined;
        const replacement = declareAgentDispatchV1(args, approved, { key: JSON.stringify([live.pluginId, live.app.id, String(live.instanceId), plan?.invocationKind ?? "action", plan?.modeId, windowKindId, actionWindow, action, args]), expectsLoad });
        dispatched = replacement;
        try {
          const commandAddress: ShellInputActionV1["commandAddress"] = !plan || plan.invocationKind === "action" ? undefined : { commandId: action, owner: plan.invocationKind === "pluginCommand" ? { plugin: { pluginId: live.pluginId } } : plan.invocationKind === "modeCommand" ? { mode: { pluginId: live.pluginId, appId: live.app.id, modeId: plan.modeId } } : { app: { pluginId: live.pluginId, appId: live.app.id } } };
          const outcome = await onActionRef.current({ controllerId: live.app.controllerId, action: commandAddress ? `command:${action}` : action, ...(commandAddress ? { commandAddress } : {}), args, ...(plan?.context ? { callerViewState: plan.context } : {}), provenance: { origin: "agent", windowId: targetWindow, causedBy: null } }, undefined, false, { started: control => {
            operation.cancel = control.cancel;
            if (operation.cancelled) void Promise.resolve(control.cancel()).catch(() => undefined);
          } });
          if (operation.cancelled) return shellAppFault("budget.exceeded", `the gateway cancelled command ${request.seq}`);
          if (!plan && !replacement.refused()) replacement.reportedFinal(() => notice({ kind: "state", state: { lateReplacement: { verb: action } } }));
          if (replacement.refused()) return shellAppFault("approval.required", `\`${action}\` replaces the whole document; nothing was applied`);
          if (outcome.kind === "refused" && outcome.reason === "completion-unconfirmed" && replacement.state() === "running") return null;
          if (outcome.kind === "refused") return shellAppFault(outcome.reason === "viewer-read-only" ? "viewer.read-only" : outcome.reason === "mutation-rejected" ? "app.command.rejected" : "channel.not-wired", `the shell refused \`${action}\`: ${outcome.reason}${outcome.detail ? ` (${outcome.detail})` : ""}`);
          if (outcome.kind !== "applied") return shellAppFault("app.command.rejected", `the shell superseded \`${action}\` before it was applied`);
          settledOutput = outcome.output;
          return null;
        } finally {
          pending.delete(key);
        }
      };
      if ((request.command.kind === "readHistory" || request.command.kind === "readArtifact" || request.command.kind === "readLocalInteraction") && !holdsOwner(request.command, "*")) return [ownerRefusal()];
      switch (request.command.kind) {
        case "readHistory":
          return [await readHistory()];
        case "historyVerb": {
          const refusal = await dispatchVerb(request.command.verb, { ...request.command.args });
          return [refusal ?? await guestCall(request.command)];
        }
        case "readDecodedState": {
          const followed = (request.command.query as Readonly<{ followUp?: unknown }> | null)?.followUp;
          if (typeof followed === "string") {
            const key = transactionKey(followed);
            const state = followUps.get(key)?.state() ?? "refused";
            const run = followUps.get(key);
            if (run && state !== "running") {
              followUps.delete(key);
              if (state === "applied") reportFinal(run, followed);
            }
            return [{ kind: "state", state: { state } }];
          }
          return [await guestCall(request.command)];
        }
        case "readHistoryPatch":
        case "readSnapshotPack":
        case "readConflictState":
        case "resolveConflict":
        case "setMergePolicy":
        case "readConfigState":
        case "readDraftState":
        case "readWindowConfigState":
        case "readArtifact":
        case "readChildHeads":
          return [await guestCall(request.command)];
        case "readViewState": {
          const view = viewStateOf?.(live.instanceId);
          return [view ? { kind: "state", state: view } : shellAppFault("plugin.unavailable", "this shell publishes no view state for this instance")];
        }
        case "viewRun": {
          if ("modeId" in request.command) {
            return [changeMode?.(live.instanceId, request.command.modeId) ? { kind: "state", state: { modeId: request.command.modeId } } : shellAppFault("app.command.rejected", `this shell cannot switch this instance to mode \`${request.command.modeId}\``)];
          }
          const args = request.command.input ?? {};
          if (typeof args !== "object" || Array.isArray(args)) return [shellAppFault("app.command.rejected", "the shell action arguments must be an object")];
          const verb = request.command.capabilityId.replace(/^framework\./, "");
          const refusal = await dispatchVerb(verb, args as Record<string, unknown>);
          return [refusal ?? { kind: "state", state: { output: settledOutput ?? null } }];
        }
        case "frameworkHistory": {
          const action = request.command.action;
          const refusal = await dispatchVerb(action.kind, action.kind === "createAlternative" ? { name: action.name } : action.message === null ? {} : { message: action.message });
          return [refusal ?? await readHistory()];
        }
        case "pureCommand": {
          const prefix = `${live.pluginId}.${live.app.id}.`;
          let verb = request.command.capabilityId.startsWith(prefix) ? request.command.capabilityId.slice(prefix.length) : "";
          let invocationKind: InvocationKindV1 = "action", modeId = "", windowKindId = actionWindowKind(verb, request.command.ownerWindowId);
          if (windowKindId === null) {
            const appCommand = live.app.commands?.find(command => request.command.kind === "pureCommand" && request.command.capabilityId === `${prefix}cmd.${command.id}`);
            const mode = live.app.modes?.find(mode => mode.commands?.some(command => request.command.kind === "pureCommand" && request.command.capabilityId === `${prefix}mode.${mode.id}.${command.id}`));
            const modeCommand = mode?.commands?.find(command => request.command.kind === "pureCommand" && request.command.capabilityId === `${prefix}mode.${mode.id}.${command.id}`);
            const pluginCommand = loadedPluginsRef.current.find(entry => entry.handle.pluginId === live.pluginId)?.manifest.commands?.find(command => request.command.kind === "pureCommand" && request.command.capabilityId === `${live.pluginId}.cmd.${command.id}`);
            if (appCommand) { invocationKind = "appCommand"; verb = appCommand.id; windowKindId = "*"; }
            else if (mode && modeCommand) { invocationKind = "modeCommand"; modeId = mode.id; verb = modeCommand.id; windowKindId = "*"; }
            else if (pluginCommand) { invocationKind = "pluginCommand"; verb = pluginCommand.id; windowKindId = "*"; }
          }
          if (windowKindId === null) {
            return [shellAppFault("capability.not-found", `app \`${live.app.id}\` declares no action \`${verb}\` (from capability \`${request.command.capabilityId}\`)`)];
          }
          const args = request.command.input ?? {};
          if (typeof args !== "object" || Array.isArray(args)) return [shellAppFault("app.command.rejected", "the shell action arguments must be an object")];
          let context: ResolvedPluginViewState | undefined;
          try { context = request.command.context == null ? undefined : parseResolvedPluginViewState(request.command.context); } catch { return [shellAppFault("app.command.rejected", "invalid explicit caller context")]; }
          if (context?.activeModeId && !(live.app.modes ?? []).some(mode => mode.id === context.activeModeId)) return [shellAppFault("app.command.rejected", "caller mode belongs to no declared mode of this app")];
          if (invocationKind === "modeCommand" && context && context.activeModeId !== modeId) return [shellAppFault("app.command.rejected", "caller mode does not own this command")];
          if (context?.windowId) {
            const owner = spawnedIdOfWindowInstanceV1(context.windowId, spawnedAppsRef.current.map(entry => entry.id));
            if (spawnedTarget ? owner !== spawnedTarget.id : owner !== null) return [shellAppFault("app.command.rejected", "caller window belongs to another live instance")];
            if (windowKindId !== "*" && !ownsAddressedWindow(context.windowId, windowKindId)) return [shellAppFault("app.command.rejected", "caller window does not own this action")];
          }
          const ownerWindowId = request.command.ownerWindowId!;
          if (!holdsOwner(request.command, windowKindId) || (context?.windowId && context.windowId !== ownerWindowId)) return [ownerRefusal()];
          const plan = new TextEncoder().encode(JSON.stringify({ pluginId: live.pluginId, appId: live.app.id, instanceId: String(live.instanceId), windowKindId, invocationKind, modeId, deferredAction: verb, args, ...(context ? { context } : {}), ownerWindowId }));
          const replaces = await replacesDocument(invocationKind, windowKindId, verb, args as Record<string, unknown>, context, ownerWindowId);
          if (replaces) announcedReplacements.add(new TextDecoder().decode(plan));
          return [{ kind: "emit", ops: { document: [plan], config: [], draft: [] }, warnings: ["This live shell prepares a deferred action; domain argument validation and mutation occur at commit.", ...(replaces ? [LIVE_REPLACEMENT_WARNING_V1] : [])] }];
        }
        case "transactionPrepare": {
          const ops = request.command.ops;
          if (ops.document.length !== 1 || ops.config.length !== 0 || ops.draft.length !== 0) return [shellAppFault("app.command.rejected", "the shell route requires exactly one deferred document plan and no config or draft operations")];
          const text = new TextDecoder().decode(ops.document[0]);
          const plan = decodeAgentDeferredPlanV1(text);
          if (!plan || !ownsPlan(plan) || !declaredPlan(plan)) return [shellAppFault("app.command.rejected", "the deferred plan does not name a declared invocation of this live instance")];
          const key = transactionKey(request.command.txnId);
          if (deferred.has(key)) return [shellAppFault("transaction.generation-mismatch", "this live instance already holds a prepared plan for this transaction")];
          deferred.set(key, text);
          return [{ kind: "transactionPrepared", txnId: request.command.txnId }];
        }
        case "transactionRollback":
          deferred.delete(transactionKey(request.command.txnId));
          return [{ kind: "transactionRolledBack", txnId: request.command.txnId }];
        case "approveReplacement": {
          const key = transactionKey(request.command.txnId);
          if (!deferred.has(key)) return [shellAppFault("transaction.generation-mismatch", `this shell holds no prepared plan for transaction \`${request.command.txnId}\``)];
          approvedReplacements.add(key);
          return [{ kind: "transactionPrepared", txnId: request.command.txnId }];
        }
        case "transactionCommit": {
          const key = transactionKey(request.command.txnId);
          const plan = deferred.get(key);
          const approved = approvedReplacements.has(key);
          approvedReplacements.delete(key);
          if (plan === undefined) return [shellAppFault("transaction.generation-mismatch", `this shell holds no prepared plan for transaction \`${request.command.txnId}\``)];
          const parsed = decodeAgentDeferredPlanV1(plan);
          if (!parsed || !ownsPlan(parsed) || !declaredPlan(parsed)) {
            deferred.delete(key);
            return [shellAppFault("app.command.rejected", "the prepared plan no longer names a declared invocation of this live instance")];
          }
          dispatched = undefined;
          const refusal = await dispatchVerb(parsed.deferredAction, parsed.args, parsed.windowKindId, parsed, approved, announcedReplacements.has(plan));
          if (refusal?.kind !== "error" || refusal.code !== "approval.required") deferred.delete(key);
          if (refusal) return [refusal];
          const after = await readHistory();
          if (after.kind !== "historySnapshot") return [after];
          const run = dispatched as AgentDispatchV1 | undefined;
          const open = run?.state() === "running";
          if (open) followUps.set(key, run!);
          else if (run) reportFinal(run, request.command.txnId);
          return [{ kind: "transactionCommitted", txnId: request.command.txnId, editId: after.headEditId, ...(open ? { followUp: true } : {}), ...(settledOutput === undefined ? {} : { output: settledOutput }) }];
        }
        case "transactionUndo":
        case "transactionRedo": {
          const verb = request.command.kind === "transactionUndo" ? "undo" : "redo";
          const refusal = await dispatchVerb(verb, {});
          if (refusal) return [refusal];
          return request.command.kind === "transactionUndo" ? [{ kind: "transactionUndone", groupId: request.command.groupId }] : [{ kind: "transactionRedone", groupId: request.command.groupId }];
        }
        case "readLocalInteraction":
        case "exportMedia": {
          const key = commandKey(request.instanceId, request.seq);
          if (pending.has(key)) return [shellAppFault("transaction.instance-busy", `command ${request.seq} is already executing for this instance`)];
          const operation: AgentGuestOperationV1 = { cancelled: false };
          pending.set(key, operation);
          try {
            const frame = await guestCall(request.command, operation);
            const stillLive = spawnedTarget ? spawnedAppsRef.current.some(entry => entry.id === spawnedTarget.id && entry.instanceId === live.instanceId && entry.pluginId === live.pluginId && entry.appId === live.app.id) : sessionRef.current?.instanceId === live.instanceId && sessionRef.current.pluginId === live.pluginId && sessionRef.current.app.id === live.app.id;
            return [frame.kind !== "localInteraction" || stillLive ? frame : shellAppFault("plugin.unavailable", "the addressed instance closed during the interaction read — die Instanz wurde während des Lesens geschlossen")];
          } finally {
            pending.delete(key);
          }
        }
      }
    };

}
