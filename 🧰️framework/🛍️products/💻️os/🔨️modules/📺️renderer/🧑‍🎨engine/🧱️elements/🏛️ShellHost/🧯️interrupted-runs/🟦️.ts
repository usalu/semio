// #region 🧲️Header
/** 🧯️ Tool runs that a page reload or a program restart interrupted. A run lives in guest memory only (provisional ops,
 * job and checkpoint), so it cannot be resumed; the shell keeps one marker per unfinished run in an event-sourced,
 * persisted local-only log, derived from the ToolRun panel the program itself renders, and offers the panel's own Start
 * again. Schema `🧬️schema/🔣️.json`, law `🧫️fixtures/🔣️.json`.
 * @see ./🪟️band/🟦️.tsx */
// #endregion 🧲️Header

// #region 🔌️Adapters
import type { ActionBinding, BuiltNode } from "@semio-tech/framework";
import { TOOL_RUN_ABORT_ACTION_ID, toolRunPanelGroupRun } from "@semio-tech/framework/tool-run";
// #endregion 🔌️Adapters

//#region 🔖️Journal
/** 🏷️ One unfinished run as the panel names it; `toolId` is `null` while the panel never offered its Start. */
export type UnfinishedRunV1 = Readonly<{ label: string; toolId: string | null }>;

export type InterruptedRunProgramV1 = Readonly<{ pluginId: string; appId: string; documentId: string }>;

/** 📍️ One run that was unfinished when its program instance (`session`) last rendered it. */
export type InterruptedRunMarkerV1 = InterruptedRunProgramV1 & UnfinishedRunV1 & Readonly<{ session: string }>;

export type InterruptedRunEventV1 =
  | (InterruptedRunProgramV1 & Readonly<{ mutation: "observeRuns"; session: string; runs: readonly UnfinishedRunV1[]; ended?: readonly string[] }>)
  | (InterruptedRunProgramV1 & Readonly<{ mutation: "dismissInterruptedRun"; label: string }>);

/** 🗃️ Where the log is kept: this device's shell storage. */
export interface InterruptedRunLogPortV1 {
  read(): string | undefined;
  write(text: string): void;
}

/** 📏️ Events the log holds before it is rewritten as the fewest events that fold to the same markers. */
export const INTERRUPTED_RUN_LOG_EVENTS_MAXIMUM = 64;

const sameDocument = (left: InterruptedRunProgramV1, right: InterruptedRunProgramV1): boolean => left.pluginId === right.pluginId && left.appId === right.appId && left.documentId === right.documentId;

/** 🧮️ An observation replaces everything its program instance held, and a run of the same tool seen again, running or
 * ended (`ended`), supersedes the marker an earlier instance of the program left, whichever document it read. */
export function applyInterruptedRunEventV1(markers: readonly InterruptedRunMarkerV1[], event: InterruptedRunEventV1): readonly InterruptedRunMarkerV1[] {
  if (event.mutation === "dismissInterruptedRun") return markers.filter((marker) => !(sameDocument(marker, event) && marker.label === event.label));
  const labels = new Set([...event.runs.map((run) => run.label), ...(event.ended ?? [])]);
  const kept = markers.filter((marker) => marker.session !== event.session && !(marker.pluginId === event.pluginId && marker.appId === event.appId && labels.has(marker.label)));
  const observed = [...new Map(event.runs.map((run) => [run.label, run])).values()].map((run) => ({ pluginId: event.pluginId, appId: event.appId, documentId: event.documentId, label: run.label, toolId: run.toolId, session: event.session }));
  return [...kept, ...observed];
}

const text = (value: unknown): value is string => typeof value === "string" && value.length <= 512;

function interruptedRunEventOfValueV1(value: unknown): InterruptedRunEventV1 | null {
  if (typeof value !== "object" || value === null) return null;
  const row = value as Record<string, unknown>;
  if (!text(row.pluginId) || !text(row.appId) || !text(row.documentId)) return null;
  if (row.mutation === "dismissInterruptedRun") return text(row.label) ? (row as unknown as InterruptedRunEventV1) : null;
  if (row.mutation !== "observeRuns" || !text(row.session) || !Array.isArray(row.runs)) return null;
  if (row.ended !== undefined && !(Array.isArray(row.ended) && row.ended.every(text))) return null;
  return row.runs.every((run: unknown) => typeof run === "object" && run !== null && text((run as Record<string, unknown>).label) && ((run as Record<string, unknown>).toolId === null || text((run as Record<string, unknown>).toolId))) ? (row as unknown as InterruptedRunEventV1) : null;
}

export function readInterruptedRunEventsV1(port: InterruptedRunLogPortV1): readonly InterruptedRunEventV1[] {
  const raw = port.read();
  if (raw === undefined) return [];
  try {
    const value = JSON.parse(raw) as { readonly version?: unknown; readonly events?: unknown };
    if (value.version !== 1 || !Array.isArray(value.events)) return [];
    const events = value.events.map(interruptedRunEventOfValueV1);
    return events.every((event) => event !== null) ? (events as InterruptedRunEventV1[]) : [];
  } catch {
    return [];
  }
}

export function replayInterruptedRunEventsV1(events: readonly InterruptedRunEventV1[]): readonly InterruptedRunMarkerV1[] {
  return events.reduce(applyInterruptedRunEventV1, [] as readonly InterruptedRunMarkerV1[]);
}

/** 🗜️ The fewest observations that fold to `markers`: one per program instance. */
export function compactInterruptedRunEventsV1(markers: readonly InterruptedRunMarkerV1[]): readonly InterruptedRunEventV1[] {
  const sessions = new Map<string, InterruptedRunMarkerV1[]>();
  for (const marker of markers) sessions.set(marker.session, [...(sessions.get(marker.session) ?? []), marker]);
  return [...sessions.values()].map((held) => ({ mutation: "observeRuns", pluginId: held[0]!.pluginId, appId: held[0]!.appId, documentId: held[0]!.documentId, session: held[0]!.session, runs: held.map((marker) => ({ label: marker.label, toolId: marker.toolId })) }));
}

const fingerprint = (markers: readonly InterruptedRunMarkerV1[]): string => markers.map((marker) => JSON.stringify([marker.pluginId, marker.appId, marker.documentId, marker.session, marker.label, marker.toolId])).sort().join("\n");

/** ✍️ Appends one event and answers the markers the log folds to; an event that changes nothing is not recorded. */
export function commitInterruptedRunEventV1(port: InterruptedRunLogPortV1, event: InterruptedRunEventV1): readonly InterruptedRunMarkerV1[] {
  const events = readInterruptedRunEventsV1(port);
  const before = replayInterruptedRunEventsV1(events);
  const after = applyInterruptedRunEventV1(before, event);
  if (fingerprint(after) === fingerprint(before)) return before;
  const appended = [...events, event];
  port.write(JSON.stringify({ version: 1, events: appended.length > INTERRUPTED_RUN_LOG_EVENTS_MAXIMUM ? compactInterruptedRunEventsV1(after) : appended }));
  return after;
}
//#endregion 🔖️Journal

//#region 🔖️Offer
/** 🔎️ The interrupted run to show for one program: a marker whose program instance is gone, preferring the open document. */
export function interruptedRunOfferV1(markers: readonly InterruptedRunMarkerV1[], program: InterruptedRunProgramV1, gone: (session: string) => boolean): InterruptedRunMarkerV1 | null {
  const interrupted = markers.filter((marker) => marker.pluginId === program.pluginId && marker.appId === program.appId && gone(marker.session));
  return interrupted.findLast((marker) => marker.documentId === program.documentId) ?? interrupted.at(-1) ?? null;
}

/** ▶️ The panel's own Start of a tool that holds no run yet. */
export type ToolRunReadyStartV1 = Readonly<{ label: string; toolId: string; binding: ActionBinding; disabled: boolean }>;

/** 🔁️ The Start to re-offer for `marker`: only on the document the run read, only for its own tool, only while the panel
 * allows it. */
export function interruptedRunRestartV1(marker: InterruptedRunMarkerV1, documentId: string, ready: ToolRunReadyStartV1 | null): ActionBinding | null {
  if (ready === null || ready.disabled || marker.documentId !== documentId) return null;
  return (marker.toolId === null ? ready.label === marker.label : ready.toolId === marker.toolId) ? ready.binding : null;
}
//#endregion 🔖️Offer

//#region 🔖️Panel
function panelNode(group: BuiltNode, key: string): BuiltNode | undefined {
  const pending = [...group.children];
  for (let node = pending.shift(); node; node = pending.shift()) {
    if (node.key === key) return node;
    pending.push(...node.children);
  }
  return undefined;
}

/** 🪧️ What a rendered ToolRun panel says: the runs that still hold unfinalized work (their group offers Abort, so a
 * completed run awaiting Finalize counts) and the Start it offers. */
export function toolRunPanelUnfinishedV1(body: BuiltNode): Readonly<{ labels: readonly string[]; ended: readonly string[]; ready: ToolRunReadyStartV1 | null }> {
  const labels: string[] = [];
  const ended: string[] = [];
  let ready: ToolRunReadyStartV1 | null = null;
  for (const group of body.children) {
    const label = group.accessibility.label ?? "";
    if (toolRunPanelGroupRun(group.key) !== null) {
      (panelNode(group, `${group.key}.${TOOL_RUN_ABORT_ACTION_ID}`) !== undefined ? labels : ended).push(label);
      continue;
    }
    const button = panelNode(group, `${group.key}.toolRunStart`);
    const binding = button?.bindings.find((candidate) => candidate.trigger === "activate");
    const toolId = (binding?.args as { readonly toolId?: unknown } | null | undefined)?.toolId;
    if (button && binding && typeof toolId === "string") ready = { label, toolId, binding, disabled: button.disabled };
  }
  return { labels, ended, ready };
}
//#endregion 🔖️Panel
