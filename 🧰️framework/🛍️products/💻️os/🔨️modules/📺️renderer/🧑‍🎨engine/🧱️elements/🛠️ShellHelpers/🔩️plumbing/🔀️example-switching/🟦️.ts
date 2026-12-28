/** 🔀️ Shell plumbing, example switching: the active-example action id, whether an app switches or offers examples, the active-example action builder and the remembered and navbar example ids read back from dispatches and history upserts. */
import { type ActionDescriptor, type HistoryEntry } from "@semio-tech/framework";
import { undeclaredActionDiagnostic, type WindowKindActionDeclaration } from "../🆔️action-ids/🟦️.ts";

//#region ShellHelpers
/** 🔄 Catalog example switch does not carry a history_patch on the first Invocation; chrome must re-snapshot. */
export function historyRefreshNeededV1(actionId: string, patch: Readonly<{ upserts?: readonly unknown[] }> | undefined): boolean {
  return actionId === SET_ACTIVE_EXAMPLE_ACTION_ID && (patch?.upserts?.length ?? 0) === 0;
}

/** ∅ The canonical id of the empty document every app's picker offers first-class: the wire id the guests' `EMPTY_EXAMPLE_ID` constants and the picker's "No example" row share. */
export const EMPTY_EXAMPLE_ID = "";

/** 🎨️ The program action the navbar example picker dispatches. */
export const SET_ACTIVE_EXAMPLE_ACTION_ID = "setActiveExample";

/** 📚️ Whether the app itself declares `setActiveExample`, as an action or as an app or mode command (the example switch affects the whole artifact, so it is a command). The navbar no longer uses this as the
 * visibility gate: an editor loads its registered catalogue even when the verb was never declared. */
export function appSwitchesExamples(appId: string, windowKinds: readonly WindowKindActionDeclaration[], appActions: readonly { readonly id: string }[] = [], appCommands: readonly { readonly id: string }[] = []): boolean {
  return appCommands.some((entry) => entry.id === SET_ACTIVE_EXAMPLE_ACTION_ID) || undeclaredActionDiagnostic(appId, SET_ACTIVE_EXAMPLE_ACTION_ID, windowKinds, null, appActions) === null;
}

/** 🌐️ The examples of one interface language. An example declares its language by an `@<language>` suffix of its id; where a
 * counterpart of an example exists in `language` it takes that example's place, every other counterpart is left out. */
export function examplesForLanguageV1<Example extends { readonly id: string }>(examples: readonly Example[], language: string): Example[] {
  const tag = `@${language.split("-")[0]!.toLowerCase()}`, byId = new Map(examples.map((example) => [example.id, example]));
  return examples.filter((example) => !example.id.includes("@")).map((example) => byId.get(`${example.id}${tag}`) ?? example);
}

/** 🎨️ Keeps a published catalog icon, with the shared file icon for a missing one. */
export function exampleOptionIconV1<T extends string>(icon: T | null | undefined): T | "file" { return icon ?? "file"; }

/** 📚️ Whether the navbar lists registered examples. An editor always does when the catalogue is
 * non-empty — the framework loads the body. A viewer lists them only when it declares the action,
 * because it does not own the editor's example documents. */
export function appOffersRegisteredExamples(
  app: {
    readonly id: string;
    readonly role?: string;
    readonly windowKinds: readonly WindowKindActionDeclaration[];
    readonly actions?: readonly { readonly id: string }[];
    readonly commands?: readonly { readonly id: string }[];
    readonly modes?: readonly { readonly commands?: readonly { readonly id: string }[] }[];
  },
  exampleCount: number,
): boolean {
  if (exampleCount <= 0) return false;
  if (app.role === "editor") return true;
  return appSwitchesExamples(app.id, app.windowKinds, app.actions ?? [], [...(app.commands ?? []), ...(app.modes ?? []).flatMap((mode) => mode.commands ?? [])]);
}

/** 🎨️ An editor may dispatch `setActiveExample` without declaring it. The guest loads the registered catalogue. */
export function frameworkOwnsExampleSwitch(role: string | undefined, action: string): boolean {
  return role === "editor" && action === SET_ACTIVE_EXAMPLE_ACTION_ID;
}

/** 🎨️ Builds the `setActiveExample` descriptor the navbar example picker dispatches through the standard
 * `onAction` funnel. The settled outcome drives the picker label; {@link EMPTY_EXAMPLE_ID} asks the program to load its empty document. */
export function buildActiveExampleAction(controllerId: string, exampleId: string, targetProgram?: Readonly<{ pluginId: string; appId: string; instanceId: number; spawnedId: string | null }>): ActionDescriptor & { targetProgram?: typeof targetProgram } {
  return { controllerId, action: SET_ACTIVE_EXAMPLE_ACTION_ID, args: { exampleId }, ...(targetProgram === undefined ? {} : { targetProgram }) };
}

/** 🎨️ The example id a `setActiveExample` dispatch requested, the empty document included; `undefined` for any other action or a missing id. */
export function requestedExampleIdV1(action: { readonly action: string; readonly args?: unknown }): string | undefined {
  if (action.action !== SET_ACTIVE_EXAMPLE_ACTION_ID) return undefined;
  const requested = typeof action.args === "object" && action.args !== null ? (action.args as { exampleId?: unknown }).exampleId : undefined;
  return typeof requested === "string" ? requested : undefined;
}

/** 🎨️ Keeps the explicit example from an applied action, the empty document included, so a redone history row can recover its label. */
export function rememberedExampleIdFromDispatchV1(action: { readonly action: string; readonly args?: unknown }, remembered: string | undefined): string | undefined {
  return requestedExampleIdV1(action) ?? remembered;
}

export type CommittedExampleV1 = Readonly<{ exampleId: string; inputSeq: number }>;

/** 🎨️ What the picker and the committed memory return to when the load an example pick started ended without a document: the example before that pick, at the pick's own input; nothing to restore when the pick never committed. */
export function exampleRestoredAfterUnappliedLoadV1(before: string | undefined, committed: CommittedExampleV1 | undefined): { readonly memory: CommittedExampleV1; readonly visibleExampleId: string } | undefined {
  return before === undefined ? undefined : { memory: { exampleId: before, inputSeq: committed?.inputSeq ?? 0 }, visibleExampleId: before };
}

/** 🧭️ The shell command an undo or redo of a document load sends ahead of the restored document. */
export const DOCUMENT_RESTORED_ACTION_ID = "shell.documentRestored";

type ExampleWayV1 = { readonly back: string[]; readonly forward: string[] };

const exampleWaysV1 = new WeakMap<object, Map<string, ExampleWayV1>>();

function exampleWayV1(owner: object, key: string): ExampleWayV1 {
  const ways = exampleWaysV1.get(owner) ?? new Map<string, ExampleWayV1>();
  exampleWaysV1.set(owner, ways);
  const way = ways.get(key) ?? { back: [], forward: [] };
  ways.set(key, way);
  return way;
}

/** 📌️ Notes the example a document load replaced, so that undoing the load shows it again; a new load ends the way forward. */
export function noteReplacedExampleV1(owner: object, key: string, replaced: string): void {
  const way = exampleWayV1(owner, key);
  way.back.push(replaced);
  way.forward.length = 0;
}

/** ⏪️ The example an undone (`redo` false) or redone load returns to, `shown` becoming the way the other direction; nothing when no load was noted. */
export function restoredExampleV1(owner: object, key: string, redo: boolean, shown: string): string | undefined {
  const way = exampleWayV1(owner, key);
  const restored = (redo ? way.forward : way.back).pop();
  if (restored !== undefined) (redo ? way.back : way.forward).push(shown);
  return restored;
}

/** 🧾️ Applies an example only after its input settles, keeping the last successful explicit example for redo. */
export function exampleSelectionAfterInputV1(
  action: { readonly action: string; readonly args?: unknown },
  outcome: { readonly kind: string; readonly inputSeq: number },
  previous: CommittedExampleV1 | undefined,
  bootExampleId: string,
  focused: boolean,
): { readonly memory: CommittedExampleV1; readonly visibleExampleId?: string } | undefined {
  if (action.action !== SET_ACTIVE_EXAMPLE_ACTION_ID || outcome.kind !== "applied" || (previous && previous.inputSeq >= outcome.inputSeq)) return;
  const requested = requestedExampleIdV1(action);
  const memory = { exampleId: requested ?? previous?.exampleId ?? bootExampleId, inputSeq: outcome.inputSeq };
  return focused ? { memory, visibleExampleId: requested ?? bootExampleId } : { memory };
}

/** 🧭️ The picker value an applied example shows, whichever route loaded it (navbar, action form, history): the example itself when the picker offers it, else the empty example, because a value the picker does not offer renders blank or falls back to the boot example. */
export function offeredVisibleExampleIdV1(exampleId: string, offered: readonly { readonly id: string }[]): string {
  return offered.some((option) => option.id === exampleId) ? exampleId : EMPTY_EXAMPLE_ID;
}

/** 🚦️ Routes example selection, mutation and clipboard commands through the input funnel: it settles their operations and attaches the retained clipboard fragment to a paste. */
export function commandRoutesThroughInputFunnelV1(commandId: string, kind?: string): boolean {
  return commandId === SET_ACTIVE_EXAMPLE_ACTION_ID || kind === "mutation" || kind === "clipboard";
}

/** 🎨️ Restores the picker from the applied state of example edits. Whole-document load commands
 * record a history row without an edit, so their settled input supplies the example label. */
export function navbarExampleIdFromHistoryUpserts(
  upserts: readonly Pick<HistoryEntry, "actionId" | "applied" | "editId" | "transitionId" | "transaction" | "opCount">[] | undefined,
  rememberedExampleId: string | undefined,
  bootExampleId: string,
): string | undefined {
  const rows = (upserts ?? []).filter((entry) => entry.actionId === SET_ACTIVE_EXAMPLE_ACTION_ID
    && entry.applied !== undefined
    && (entry.editId !== undefined || entry.transitionId !== undefined || entry.transaction !== undefined || (entry.opCount ?? 0) > 0));
  if (rows.length === 0) return undefined;
  if (rows.some((entry) => entry.applied)) return rememberedExampleId;
  return bootExampleId;
}
//#endregion ShellHelpers
