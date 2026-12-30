/** 🎛️ The source authority ordinary controls use without owning a document projection. */
import type { ActionBinding, SurfaceId, UiIntent, UiNodeId, UiNodeRecord, Trigger as UiTrigger, UiValue } from "../../../../../../../../🔨️modules/🛂️manifest/🤖️generated/📜️ui-contract/🟦️.ts";
import type { LocalDocumentOwnerV1 } from "../🧭️local-document-owner/🟦️.ts";
import { UI_RETAINED_TEXT_BODY_COMMIT } from "@semio-tech/ui-contract/component";
import { retainedTextBody } from "../🚚️surface-scene-lanes/🟦️.ts";
import { inputRefusedV1, type InputOutcomeV1 } from "../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";

export type UiControlCompletion = void | Promise<void | InputOutcomeV1>;

export interface UiControlPort {
  readonly identity: object;
  surface(): SurfaceId;
  read(id: UiNodeId): UiNodeRecord | undefined;
  find?(predicate: (record: UiNodeRecord) => boolean): UiNodeRecord | undefined;
  subscribe(listener: () => void): () => void;
  disabled(record: UiNodeRecord): boolean;
  value(record: UiNodeRecord): string | undefined;
  dispatch(record: UiNodeRecord, trigger: UiTrigger, input?: UiValue): UiControlCompletion;
  queryDraft?(record: UiNodeRecord, draft: string, signal: AbortSignal): Promise<string | undefined>;
}

export interface UiControlScope {
  readonly localDocumentOwner?: LocalDocumentOwnerV1 | null;
  /** 🪪️ The DOM id of the row this subtree renders inside — a tree row or a table row. A node key is unique only among its
   * siblings, so a row's inline controls and cells are addressed under their row ({@link uiNodeDomId}). */
  readonly domScope?: string;
  /** 🧱 The direct control sharing its grid cell's frame. */
  readonly tableCellId?: UiNodeId;
}

export interface UiControlContext extends UiControlScope {
  readonly controls: UiControlPort;
  readonly field?: UiControlField;
}

export interface UiControlField {
  readonly label?: string;
  readonly describedBy?: string;
  readonly error?: string;
  readonly required?: boolean;
  readonly invalid?: boolean;
}

export interface UiControlDocument {
  getState(): { readonly surface: SurfaceId; readonly revision: UiIntent["revision"] };
  getNodeSnapshot(id: UiNodeId): UiNodeRecord | undefined;
  findNode?(predicate: (record: UiNodeRecord) => boolean): UiNodeRecord | undefined;
  subscribeRevision(listener: () => void): () => void;
  buildIntent(record: UiNodeRecord, binding: ActionBinding, input?: UiValue): UiIntent;
}

/** 📃️ Adapts the real document's reads, publication and intent mint without copying its nodes. */
export function documentControlContext(context: UiControlScope & { readonly store: UiControlDocument; readonly onIntent: (intent: UiIntent) => UiControlCompletion; readonly queryDraft?: (record: UiNodeRecord, draft: string, signal: AbortSignal) => Promise<string | undefined> }): UiControlContext {
  const source = context.store;
  const read = (id: UiNodeId) => source.getNodeSnapshot(id);
  const hasBody = (record: UiNodeRecord) => record.component.type === "input" && record.component.commit === UI_RETAINED_TEXT_BODY_COMMIT;
  const bodies = new WeakMap<UiNodeRecord, string>();
  const value = (record: UiNodeRecord): string | undefined => {
    if (record.component.type !== "input" || !hasBody(record)) return undefined;
    const ready = bodies.get(record);
    if (ready !== undefined) return ready;
    const key = record.component.value;
    const descriptor = /^framework\.input\.value\.(0|[1-9][0-9]*)\.[0-9a-f]{16}$/.exec(key);
    const bytes = Number(descriptor?.[1]);
    const body = Number.isSafeInteger(bytes) ? retainedTextBody(read, record, key, bytes) : undefined;
    if (body !== undefined) bodies.set(record, body);
    return body;
  };
  const disabled = (record: UiNodeRecord) => record.disabled === true || read(record.id) !== record || (hasBody(record) && value(record) === undefined);
  return {
    localDocumentOwner: context.localDocumentOwner,
    domScope: context.domScope,
    tableCellId: context.tableCellId,
    controls: {
      identity: source,
      surface: () => source.getState().surface,
      read,
      find: (predicate) => source.findNode?.(predicate),
      subscribe: (listener) => source.subscribeRevision(listener),
      disabled,
      value,
      queryDraft: context.queryDraft ? (record, draft, signal) => disabled(record) || signal.aborted ? Promise.resolve(undefined) : context.queryDraft!(record, draft, signal) : undefined,
      dispatch: (record, trigger, input) => {
        if (disabled(record)) return;
        const matching = (record.bindings ?? []).filter((candidate) => candidate.trigger === trigger);
        if (matching.length === 1) return context.onIntent(source.buildIntent(record, matching[0]!, input));
        if (losesEdit(record, trigger)) {
          const detail = `control "${record.key}" binds ${matching.length} "${trigger}" actions (bound: ${(record.bindings ?? []).map((candidate) => `${candidate.trigger} ${candidate.action.name}`).join(", ") || "none"})`;
          console.error(`semio: edit refused, ${detail}`);
          return Promise.resolve(inputRefusedV1(0, "undeclared-action", detail));
        }
      },
    },
  };
}

/** 🕳️ Whether a value trigger without a binding would drop the user's edit: a field that answers `submit` keeps its draft for that gesture, every other editable control has lost it. */
function losesEdit(record: UiNodeRecord, trigger: UiTrigger): boolean {
  return (trigger === "commit" || trigger === "change") && (record.component.type === "input" || record.component.type === "select" || record.component.type === "toggle") && !record.bindings?.some((binding) => binding.trigger === "submit");
}

/** ⚡️ Consumes a control trigger through its original source authority. */
export function dispatchControlTrigger(context: UiControlContext, record: UiNodeRecord, trigger: UiTrigger, input?: UiValue): UiControlCompletion {
  return context.controls.dispatch(record, trigger, input);
}

/** 🐁️ Publishes a bound hover and clears the interaction channel when the pointer leaves. */
export function hoverPreviewEvents(record: UiNodeRecord, dispatch: (input?: UiValue) => UiControlCompletion) {
  const binding = (record.bindings ?? []).find(item => item.trigger === "hoverPreview");
  return {
    onPointerEnter: binding ? () => dispatch() : undefined,
    onPointerLeave: binding?.action.name === "interactionHover" ? () => dispatch({ targets: "[]" }) : undefined,
  };
}
