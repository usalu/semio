import { parsePanelState } from "../../../🛠️ShellHelpers/📌️panel/🟦️.ts";
import type { ActiveSession } from "../../📦️program-sessions/🟦️.ts";
import type { CommandDraftsV1, CommandPanelState } from "../../🗃️state-shapes/🟦️.ts";

/** 🗄️ Retain program drafts only while their document is open. Shell commands follow the shell. */
export function switchCommandDraftsV1(state: CommandPanelState, previous: string, next: string, live: ReadonlySet<string>): CommandPanelState {
  const inactive: Record<string, CommandDraftsV1> = Object.fromEntries(Object.entries(state.inactive ?? {}).filter(([key]) => live.has(key)));
  if (previous === next) return Object.keys(inactive).length === Object.keys(state.inactive ?? {}).length ? state : { ...state, inactive };
  const shared = state.expandedCommandId?.startsWith("os:");
  const entries = Object.entries(state.stagedArgsByCommandId);
  if (live.has(previous)) {
    const staged = entries.filter(([key]) => !key.startsWith("os:"));
    const expandedCommandId = shared ? null : state.expandedCommandId;
    if (expandedCommandId || staged.length) inactive[previous] = { expandedCommandId, stagedArgsByCommandId: Object.fromEntries(staged) };
  }
  const restored = inactive[next];
  delete inactive[next];
  return {
    inactive,
    expandedCommandId: shared ? state.expandedCommandId : restored?.expandedCommandId ?? null,
    stagedArgsByCommandId: { ...restored?.stagedArgsByCommandId, ...Object.fromEntries(entries.filter(([key]) => key.startsWith("os:"))) },
  };
}

function roster(session: ActiveSession | null) {
  const panel = session && parsePanelState(session.viewState);
  const primary = session ? JSON.stringify([session.pluginId, session.app.id, session.instanceId]) : "";
  const live = new Set([primary]);
  let active = primary;
  for (const app of panel?.spawnedApps ?? []) {
    const id = JSON.stringify([app.pluginId, app.appId, app.instanceId]);
    live.add(id);
    if (app.id === panel?.activeSpawnedId) active = id;
  }
  return { live, active };
}

/** 🪟️ Change the visible command draft in the same reducer turn as the document switch. */
export function commandDraftsForSessionV1(state: CommandPanelState, before: ActiveSession | null, after: ActiveSession | null, replaced: boolean): CommandPanelState {
  if (!replaced && before?.viewState.panelJson === after?.viewState.panelJson) return state;
  const next = roster(after);
  return switchCommandDraftsV1(state, roster(before).active, next.active, next.live);
}
