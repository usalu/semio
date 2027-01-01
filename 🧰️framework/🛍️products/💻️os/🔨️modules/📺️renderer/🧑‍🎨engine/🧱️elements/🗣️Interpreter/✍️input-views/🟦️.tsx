/** ✍️ The editable retained views: input with its draft and shared colour picker, select, toggle, slider, number stepper, ring and icon select.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | Interpreter}; importers import this module directly.
 */

import { localDocumentAttachedV1, type LocalDocumentOwnerV1 } from "../🧭️local-document-owner/🟦️.ts";
import {
  useEffect,
  useRef,
  useState,
  useId,
  useSyncExternalStore,
  type KeyboardEvent as ReactKeyboardEvent,
  type ReactElement,
} from "../../⚛️react-port/🟦️.ts";
import catalog from "../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/🎛️functions/🔣️.json";
import { formulaCompletion } from "./formula-completion";
import { formulaSignature, signatureLabel } from "./formula-signature";
import signatures from "../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/🎛️functions/signatures.json";
import signatureLabels from "../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/🎛️functions/signature-labels.json";

const formulaNames = Object.keys(catalog);

import { HexColourField } from "../🎨️hex-field/🟦️.tsx";
import { INPUT_COMMIT_CAPACITY_V1, inputCommitLaneV1 } from "../🎯️commit-lane/🟦️.ts";
import { inputCommitReceiptMatchesPublicationV1, type InputOutcomeV1 } from "../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import {
  Button,
  IconSelector,
  ColourPicker,
  SharedBorderRow,
  Swatch,
  recordRecentColor,
  Input,
  Popover,
  PopoverContent,
  PopoverTrigger,
  Ring,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
  Slider,
  Stepper,
  Textarea,
  Toggle,
  ToggleGroup,
  TreeCheckbox,
  classifyIconSelectorMode,
  useLabel,
  useUiTranslation
} from "@semio-tech/ui-react";
import { type ContinuousGestureLane } from "@semio-tech/framework";
import { type Component, type InputKind, type UiNodeRecord, type UiValue } from "@semio-tech/framework";
import { uiAccessibilityValueV1 } from "@semio-tech/ui-contract/presentation/accessibility";
import { formatUiNumber, formatUiNumberFixed, uiNumberLocaleText, uiNumberStoredText } from "@semio-tech/ui-contract/presentation/number-format";
import {
  uiNumberCrossedBound,
  uiNumberDisplayText,
  uiNumberFieldKey,
  uiNumberKeyValue,
  uiNumberTypedValue,
  uiReversibleSubmitKey,
  uiTextInputKey,
  uiTextInputKeyOf,
  uiTextWithinMaxLength
} from "@semio-tech/ui-contract/component";
import { UI_DECIMAL_QUAD_COMMIT, UI_EXPECTED_VALUE_COMMIT, UI_NUMBER_TEXT_COMMIT, UI_RETAINED_TEXT_BODY_COMMIT, UI_RETAINED_TEXT_COMMIT, retainedUiTextInput, uiDecimalQuad, uiInputCommitsOnBlur, uiNumberInputTransport } from "@semio-tech/ui-contract/component";
import { interpLabel } from "../🧷️interpreter-context/🟦️.ts";
import { resolveControlIconNode, toUiValue, useContinuousTriggerLane } from "../⚡️action-dispatch/🟦️.tsx";
import { controlDomId } from "../🪪️stable-dom-ids/🟦️.ts";
import { dispatchControlTrigger as dispatchTrigger, type UiControlCompletion, type UiControlContext } from "../🎛️control-port/🟦️.ts";
import { blurCommitsV1, restoreFocusAfterCommitV1 } from "../../🎯️focus-return/🟦️.ts";
import { selectOptionDomId } from "../🎛️control-port/label-target.ts";
import { DraftPreviewLane } from "../🔍️draft-preview/🟦️.ts";
import { FileAnswerField } from "../📎️file-answer/🟦️.tsx";

//#region 🔖️UiInterpreter
//#region ComponentRenderers
type DraftPending = { value: string; raw: string; baseRevision: string | null; cancelled: boolean; settled: boolean; outcome: InputOutcomeV1 | undefined };
type DraftSender = (value: string, active: () => boolean, subscribeActive: (listener: () => void) => () => void, expected: string | null) => UiControlCompletion;
type DraftState = { scope: string; lifetime: object; listeners: Set<() => void>; guard: string; revision: string | null; published: string; draft: string; committed: string; queue: { value: string; publication: string; expected: string | null }[]; witness: string | null; awaiting: DraftPending | null; busy: boolean; conflicted: boolean; instances: number; renders: Set<() => void>; sender: DraftSender };
const DRAFT_NO_LIFETIME: object = {};
/** ⌛️ How long an applied commit may wait to be shown; one an undo or a later edit has overtaken is never shown and must not hold the field. */
const DRAFT_OVERTAKEN_AFTER_MS = 2500;
const draftOwners = new WeakMap<object, Map<string, DraftState>>();

/** 🔢️ Shortens an idle number when rounding preserves a finite, nonzero value or the original zero. */
export function uiIdleNumberTextV1(value: string): string | null {
  const number = Number(value);
  if (value.trim() === "" || !Number.isFinite(number)) return null;
  const roundedValue = Math.round(number * 1000) / 1000;
  if (!Number.isFinite(roundedValue) || (roundedValue === 0 && number !== 0)) return null;
  const text = String(roundedValue);
  return text === value ? null : text;
}

/** 🧷️ A draft is owned by its document lifetime and authored target, never by the element that happens to show it, so a node the host replaces (a window re-centred, a body re-minted) keeps the typed value and its queued commit. */
function draftStateOf(lifetime: object, scope: string, create: () => DraftState): DraftState {
  let scopes = draftOwners.get(lifetime);
  if (!scopes) { scopes = new Map(); draftOwners.set(lifetime, scopes); }
  let state = scopes.get(scope);
  if (!state) { state = create(); scopes.set(scope, state); }
  return state;
}

/** 🔗️ Re-registers a draft that was forgotten between its render and its mount: a replacing node renders before the node it replaces unmounts, so the old node's release can drop the entry the new node already holds. */
function adoptDraftState(state: DraftState): void {
  let scopes = draftOwners.get(state.lifetime);
  if (!scopes) { scopes = new Map(); draftOwners.set(state.lifetime, scopes); }
  if (!scopes.has(state.scope)) scopes.set(state.scope, state);
}

/** 🚚️ Moves a draft to the owner its document goes on under, unless another field of the same target already did. */
function moveDraftState(state: DraftState, lifetime: object): DraftState {
  const scopes = draftOwners.get(state.lifetime);
  if (scopes?.get(state.scope) === state) scopes.delete(state.scope);
  const moved = draftStateOf(lifetime, state.scope, () => state);
  if (moved === state) state.lifetime = lifetime;
  return moved;
}

/** 🔗️ Whether a draft of `previous` goes on under `next`: the document was attached to its storage meanwhile. */
function draftContinues(previous: object, next: object): boolean {
  const identities = [previous, next].map((owner) => (owner as Partial<LocalDocumentOwnerV1>).identity);
  return previous !== next && identities[0]?.runtimeKey !== undefined && identities[1]?.runtimeKey !== undefined && localDocumentAttachedV1(identities[0], identities[1]);
}

/** 🧹️ Forgets a draft once nothing shows it and nothing is left to settle; an applied commit is settled even when its target left before publishing it. */
function releaseDraftState(state: DraftState): void {
  if (state.instances > 0 || state.busy || state.queue.length > 0 || state.conflicted) return;
  const landed = state.awaiting?.settled === true && state.awaiting.outcome?.kind === "applied" && state.draft === state.awaiting.raw;
  if (!landed && (state.awaiting !== null || state.draft !== state.published)) return;
  const scopes = draftOwners.get(state.lifetime);
  if (scopes?.get(state.scope) === state) scopes.delete(state.scope);
}

/** 🖊️ Queues commits for one authored target and preserves newer drafts across acknowledgements and node replacement.
 * External changes retain a conflicting draft until discarded; a target change starts a fresh draft. */
function useCommitDraft(published: string, scope: string, guard: string, revision: string | null, send: DraftSender, publication: (value: string) => string, lifetime?: object | null, witness?: string, nextWitness?: (value: string) => string): [string, (next: string) => void, (value: string) => void, () => void, boolean] {
  const [, render] = useState(0);
  const rerender = useRef(() => {});
  rerender.current = () => render((value) => value + 1);
  const owner = lifetime ?? DRAFT_NO_LIFETIME;
  const held = useRef<DraftState | null>(null);
  const state = held.current !== null && held.current.scope === scope && draftContinues(held.current.lifetime, owner) ? moveDraftState(held.current, owner) : draftStateOf(owner, scope, () => ({ scope, lifetime: owner, listeners: new Set<() => void>(), guard, revision, published, draft: published, committed: published, queue: [], witness: null, awaiting: null, busy: false, conflicted: false, instances: 0, renders: new Set<() => void>(), sender: send }));
  held.current = state;
  state.sender = send;
  useEffect(() => {
    const show = () => rerender.current();
    state.instances += 1;
    adoptDraftState(state);
    state.renders.add(show);
    return () => {
      state.instances -= 1;
      state.renders.delete(show);
      for (const listener of state.listeners) listener();
      releaseDraftState(state);
    };
  }, [state]);
  const acknowledge = (): boolean => {
    const pending = state.awaiting;
    if (!pending || !pending.settled) return false;
    const matches = pending.baseRevision === null ? pending.value === state.published : pending.outcome !== undefined && inputCommitReceiptMatchesPublicationV1(pending.outcome, state.revision);
    if (matches) {
      state.awaiting = null;
      state.committed = state.published;
      if (state.draft === pending.raw) state.draft = state.published;
      if (state.draft === state.published && state.queue.length === 0) state.witness = null;
      return true;
    }
    if (pending.outcome?.kind === "applied" && !pending.outcome.commit && state.revision === pending.baseRevision) {
      state.awaiting = null;
      state.committed = state.published;
      if (state.draft === pending.raw) state.draft = state.published;
      if (state.draft === state.published && state.queue.length === 0) state.witness = null;
      return true;
    }
    if (pending.baseRevision !== null && (!pending.outcome || pending.outcome.kind !== "applied" || !pending.outcome.commit || state.revision !== pending.baseRevision)) state.conflicted = true;
    return false;
  };
  if (state.published !== published || state.guard !== guard || state.revision !== revision) {
    const previous = state.published;
    state.published = published;
    state.guard = guard;
    state.revision = revision;
    const accepted = acknowledge();
    if (state.draft === previous && state.queue.length === 0) { state.draft = published; state.committed = published; }
    else if (!accepted && !state.awaiting) state.conflicted = state.draft !== published;
    if (state.draft === state.published && !state.awaiting && state.queue.length === 0) state.witness = null;
  }
  const update = () => { for (const show of [...state.renders]) show(); };
  const overtake = (pending: DraftPending) => {
    if (state.awaiting !== pending || state.conflicted) return;
    state.awaiting = null;
    if (state.queue.length === 0) state.committed = state.published;
    if (state.draft === pending.raw) state.draft = state.published;
    update();
  };
  const drain = async () => {
    if (state.busy || state.awaiting !== null || state.queue.length === 0 || state.conflicted) return;
    state.busy = true;
    try {
      while (state.queue.length > 0 && !state.conflicted && state.awaiting === null) {
        const next = state.queue.shift()!;
        const pending: DraftPending = { value: next.publication, raw: next.value, baseRevision: state.revision, cancelled: false, settled: false, outcome: undefined };
        state.awaiting = pending;
        const outcome = await state.sender(next.value, () => !pending.cancelled, (listener) => { state.listeners.add(listener); return () => { state.listeners.delete(listener); }; }, next.expected);
        if (pending.cancelled) { state.awaiting = null; continue; }
        if (outcome?.kind === "refused" && outcome.draftDisposition === "discard") {
          state.awaiting = null;
          state.queue = [];
          state.committed = state.published;
          if (!pending.cancelled && state.draft === next.value) state.draft = state.published;
          state.conflicted = state.draft !== state.published;
          break;
        }
        if (outcome && outcome.kind !== "applied") throw new Error(outcome.kind);
        pending.outcome = outcome || undefined;
        pending.settled = true;
        if (!acknowledge()) setTimeout(() => overtake(pending), DRAFT_OVERTAKEN_AFTER_MS);
      }
    } catch (error) {
      const cancelled = state.awaiting?.cancelled === true;
      state.awaiting = null;
      if (!cancelled) { state.queue = []; state.committed = state.published; state.conflicted = true; }
    } finally { state.busy = false; update(); releaseDraftState(state); }
  };
  useEffect(() => { void drain(); });
  return [state.draft, (next) => { if (witness !== undefined && state.witness === null && next !== state.published) state.witness = witness; state.draft = next; update(); }, (value) => {
    if (state.conflicted || value === state.committed) return;
    if (state.queue.length + Number(state.awaiting !== null) >= INPUT_COMMIT_CAPACITY_V1) { state.queue = []; state.committed = state.published; state.conflicted = true; update(); return; }
    state.committed = value;
    state.queue.push({ value, publication: publication(value), expected: state.witness });
    state.witness = nextWitness?.(value) ?? null;
    void drain();
  }, () => { state.queue = []; if (state.awaiting?.settled && state.conflicted) state.awaiting = null; else if (state.awaiting) state.awaiting.cancelled = true; state.draft = state.published; state.committed = state.published; state.witness = null; state.conflicted = false; for (const listener of state.listeners) listener(); update(); }, state.conflicted];
}

/** 📢️ Announces, in the user's language, a refused edit of a control that keeps no draft to show it. */
function useRefusedEdit(): readonly [ReactElement | null, (completion: UiControlCompletion) => void] {
  const label = useLabel("ui.host.inputRefused");
  const [refused, setRefused] = useState(false);
  return [refused ? <span role="alert" className="text-xs text-destructive">{label}</span> : null, (completion) => { setRefused(false); void completion?.then((outcome) => setRefused(outcome?.kind === "refused")); }];
}

/** 🪪️ Authored semantic identity separates a control target from changing command guards. A swatch shares its field's command but never its draft. */
function inputDraftScope(record: UiNodeRecord): string {
  const input = record.component as Extract<Component, { type: "input" }>;
  const target = record.bindings?.length ? record.bindings : [record.key, record.id];
  return input.draftTarget ?? JSON.stringify(input.commit === "swatch" ? [target, input.value] : target);
}

const HTML_INPUT_TYPES: Readonly<Record<Exclude<InputKind, "file" | "longText" | "color">, string>> = { text: "text", number: "text", date: "date", email: "email", url: "url", tel: "tel", time: "time", dateTime: "datetime-local" };

/** 🪪️ The autofill token of each input kind that asks for the user's own contact data; every other kind stays off. */
const AUTOFILL_TOKENS: Partial<Record<InputKind, string>> = { email: "email", url: "url", tel: "tel" };

export function InputView({ record, context }: { readonly record: UiNodeRecord; readonly context: UiControlContext }) {
  const component = record.component as Extract<Component, { type: "input" }>;
  const commitOnBlur = uiInputCommitsOnBlur(component.commit);
  const decimalQuad = component.kind === "text" && component.commit === UI_DECIMAL_QUAD_COMMIT;
  const textForPublication = (text: string) => decimalQuad ? uiDecimalQuad(text) ?? text : text;
  const draftScope = inputDraftScope(record);
  const latestId = useRef(record.id);
  latestId.current = record.id;
  const resolve = (): UiNodeRecord | undefined => {
    const owns = (candidate: UiNodeRecord) => candidate.component.type === "input" && inputDraftScope(candidate) === draftScope;
    const current = context.controls.read(latestId.current);
    if (current && owns(current)) return current;
    const moved = context.controls.find?.(owns);
    if (moved) latestId.current = moved.id;
    return moved;
  };
  const draftConflictLabel = useLabel("ui.host.inputDraftConflict");
  const draftDiscardLabel = useLabel("ui.host.inputDraftDiscard");
  const documentColorLabel = useLabel("ui.host.documentColor");
  const factor = component.kind === "number" ? (component.displayFactor ?? null) : null;
  const mountedValue = useSyncExternalStore(context.controls.subscribe, () => context.controls.value(record), () => context.controls.value(record));
  const lastValue = useRef("");
  if (mountedValue !== undefined || component.commit !== UI_RETAINED_TEXT_BODY_COMMIT) lastValue.current = mountedValue ?? component.value;
  const value = lastValue.current;
  const storedNumber = Number(value);
  const shownText = (stored: number): string => (factor == null ? (component.precision == null ? formatUiNumber(stored) : formatUiNumberFixed(stored, component.precision)) : uiNumberDisplayText(stored, factor, component.precision));
  const { i18n } = useUiTranslation();
  const localized = (text: string) => (component.kind === "number" && i18n.language ? uiNumberLocaleText(text, i18n.language) : text);
  const localizedIdle = (text: string | null) => (text === null ? null : localized(text));
  const published = localized(factor != null && value.trim() !== "" && Number.isFinite(storedNumber) ? shownText(storedNumber) : textForPublication(value));
  const [refusal, setRefusal] = useState<{ readonly message: string | null } | null>(null);
  const [focused, setFocused] = useState(false);
  const [typing, setTyping] = useState<string | null>(null);
  const [completionCaret, setCompletionCaret] = useState(0);
  const [completionIndex, setCompletionIndex] = useState(0);
  const [completionDismissed, setCompletionDismissed] = useState(false);
  const lane = useContinuousTriggerLane(context, record);
  const [refusedEdit, watchEdit] = useRefusedEdit();
  /** 🚧️ The stored number a typed text means, or the refusal it earns: unreadable text, or a value crossing a hard bound (the
   * field's `limits`, else its inclusive `min`/`max`) — a refused value is never dispatched and the draft is kept. */
  const typedNumber = (raw: string): number | { readonly refused: string | null } => {
    const typed = Number(uiNumberStoredText(raw.trim()));
    if (raw.trim() === "" || !Number.isFinite(typed)) return { refused: null };
    const stored = commitOnBlur && factor == null && component.precision == null
      ? typed
      : uiNumberTypedValue(typed, factor, component.precision, [storedNumber, ...(component.snaps ?? [])]);
    const crossed = uiNumberCrossedBound(stored, component.min, component.max, component.limits);
    return crossed ? { refused: crossed.refusal ?? null } : stored;
  };
  const draftPublication = (raw: string): string => {
    const number = component.kind === "number" ? typedNumber(raw) : null;
    return typeof number === "number" ? localized(factor == null ? String(uiNumberInputTransport(uiNumberStoredText(raw), number, component.commit)) : shownText(number)) : raw;
  };
  const [draft, setDraft, commitDraft, discardDraft, draftConflict] = useCommitDraft(published, draftScope, JSON.stringify(record.bindings), component.publicationRevision ?? null, (raw, active, subscribeActive, expected) => {
    const read = () => {
      const current = resolve();
      if (!current || context.controls.disabled(current) || current.component.type !== "input" || inputDraftScope(current) !== draftScope) return null;
      const input = current.component;
      if (decimalQuad !== (input.kind === "text" && input.commit === UI_DECIMAL_QUAD_COMMIT)) return null;
      const value = context.controls.value(current) ?? input.value;
      return { target: JSON.stringify([draftScope, input.kind, input.displayFactor, input.precision]), value: localized(factor != null && value.trim() !== "" && Number.isFinite(Number(value)) ? shownText(Number(value)) : textForPublication(value)), revision: input.publicationRevision ?? "" };
    };
    const send = () => {
      const current = resolve();
      if (!active() || !read() || !current) throw new Error("Input command target changed");
      const number = component.kind === "number" ? typedNumber(raw) : null;
      const input = typeof number === "number" ? toUiValue(uiNumberInputTransport(uiNumberStoredText(raw), number, component.commit)) : (component.commit === UI_RETAINED_TEXT_COMMIT || component.commit === UI_RETAINED_TEXT_BODY_COMMIT) ? retainedUiTextInput(raw) as UiValue : toUiValue(raw);
      if (component.commit === UI_EXPECTED_VALUE_COMMIT) {
        if (expected === null) throw new Error("Input edit has no original value");
        return dispatchTrigger(context, current, "commit", { value: input, expectedValue: expected });
      }
      return dispatchTrigger(context, current, "commit", input);
    };
    return context.localDocumentOwner && component.publicationRevision != null
      ? inputCommitLaneV1(context.localDocumentOwner).submit({ read, send, active, expected: draftPublication(raw), subscribe: (listener) => { const publication = context.controls.subscribe(listener); const lifecycle = subscribeActive(listener); return () => { publication(); lifecycle(); }; } })
      : send();
  }, draftPublication, context.localDocumentOwner ?? context.controls.identity, component.commit === UI_EXPECTED_VALUE_COMMIT ? value : undefined, component.commit === UI_EXPECTED_VALUE_COMMIT ? raw => { if (component.kind !== "number") return raw; const number = typedNumber(raw); return typeof number === "number" ? String(number) : raw; } : undefined);
  const [preview, setPreview] = useState<{ owner: object; target: string; revision: string; draft: string; value: string } | null>(null);
  const previewQuery = useRef((text: string, signal: AbortSignal): Promise<string | undefined> => Promise.resolve(undefined));
  previewQuery.current = (text, signal) => {
    const current = resolve();
    return current && context.controls.queryDraft ? context.controls.queryDraft(current, text, signal) : Promise.resolve(undefined);
  };
  const previewLane = useRef<DraftPreviewLane<string | undefined> | null>(null);
  if (!previewLane.current) previewLane.current = new DraftPreviewLane((request, signal) => previewQuery.current(request.draft, signal));
  const previewOwner = context.localDocumentOwner ?? context.controls.identity;
  const previewRevision = component.publicationRevision ?? null;
  useEffect(() => {
    const lane = previewLane.current!;
    setPreview(null);
    if (focused && (component.completion === "xlsx-formula-en" || component.completion === "xlsx-formula-de") && context.controls.queryDraft && previewRevision !== null && draft !== published && draft.startsWith("=")) {
      const request = { owner: previewOwner, target: draftScope, revision: previewRevision, draft };
      lane.request(request, value => {
        const current = resolve();
        if (value !== undefined && current && !context.controls.disabled(current) && current.component.type === "input" && current.component.publicationRevision === request.revision) setPreview({ ...request, value });
      });
    } else lane.cancel();
    return () => lane.cancel();
  }, [focused, component.completion, context.controls.queryDraft, previewOwner, draftScope, previewRevision, draft, published]);
  const continuous = component.kind === "number" && !commitOnBlur;
  const committedByEnterRef = useRef<string | null>(null);
  const within = (text: string) => uiTextWithinMaxLength(text, component.maxLength);
  const typedText = (event: { target: { value: string }; nativeEvent: Event }) => (event.nativeEvent as InputEvent).isComposing ? event.target.value : within(event.target.value);
  const commitValue = (entered: string) => {
    const raw = within(entered);
    if (!commitOnBlur) setTyping(raw);
    if (decimalQuad) {
      const canonical = uiDecimalQuad(raw);
      if (canonical === undefined) { setRefusal({ message: null }); return; }
      setRefusal(null);
      setDraft(canonical);
      commitDraft(canonical);
      return;
    }
    const number = component.kind === "number" && !(component.commit === UI_NUMBER_TEXT_COMMIT && raw === "") ? typedNumber(raw) : null;
    if (number !== null && typeof number !== "number") {
      setRefusal({ message: number.refused });
      return;
    }
    setRefusal(null);
    if (commitOnBlur) { commitDraft(raw); return; }
    const value: UiValue = typeof number === "number" ? toUiValue(uiNumberInputTransport(uiNumberStoredText(raw), number, component.commit)) : toUiValue(raw);
    if (continuous) {
      lane.offer(value);
      return;
    }
    watchEdit(dispatchTrigger(context, record, "change", value));
  };
  /** ⌨️ A draft's keys follow the shared text-control law (design §22.7, `uiTextInputKey`, corpus `🧫️text-controls`): Escape
   * drops the draft; a single-line field commits on Enter without waiting for focus to leave — the gesture a keyboard-only
   * user has; a multi-line field keeps Enter for its line break and commits on Ctrl/⌘+Enter. A key pressed while an input
   * method composes belongs to the composition. */
  const draftKey = (event: ReactKeyboardEvent<HTMLInputElement | HTMLTextAreaElement>) => {
    const pressed = event.nativeEvent.isComposing ? null : uiTextInputKeyOf(event);
    if (pressed !== null && (record.bindings ?? []).some((binding) => binding.trigger === "submit" && (binding.args as { readonly reversible?: unknown } | null | undefined)?.reversible === true)) {
      const field = event.target as HTMLInputElement | HTMLTextAreaElement;
      const submit = uiReversibleSubmitKey(pressed.key, pressed.modifiers, field.value !== published);
      if (submit !== null) {
        event.preventDefault();
        if (submit === "commit") {
          committedByEnterRef.current = field.value;
          commitValue(field.value);
          if (field.id !== "") restoreFocusAfterCommitV1(document, field.id);
        } else void dispatchTrigger(context, record, "submit", { value: field.value, reverse: submit === "submitReverse" });
        return;
      }
    }
    const action = pressed === null ? null : uiTextInputKey(component.kind ?? "text", pressed.key, pressed.modifiers);
    if (action === "revert") { event.preventDefault(); event.stopPropagation(); discardDraft(); setRefusal(null); return; }
    if (action !== "commit") return;
    event.preventDefault();
    const field = event.target as HTMLInputElement | HTMLTextAreaElement;
    committedByEnterRef.current = field.value;
    commitValue(field.value);
    if (field.id !== "") restoreFocusAfterCommitV1(document, field.id);
  };
  /** 📌️ A number field's keys follow the shared keyboard law (design §18, `uiNumberFieldKey`): arrows one step (Shift: ten)
   * then the detent within tolerance, page keys the adjacent detent (`snaps`) else ten steps, Home/End a bound the field has —
   * staged in the draft of a blur-committed field, offered on the lane of a continuous one. */
  const lawKey = (event: ReactKeyboardEvent<HTMLInputElement | HTMLTextAreaElement>): boolean => {
    if (event.nativeEvent.isComposing) return false;
    const typed = Number(uiNumberStoredText(commitOnBlur ? draft : (event.target as HTMLInputElement).value));
    const key = component.kind === "number" ? uiNumberFieldKey(event.key, event.shiftKey, component.min, component.max) : null;
    if (key === null || !Number.isFinite(typed)) return false;
    event.preventDefault();
    const current = uiNumberTypedValue(typed, factor, component.precision, [storedNumber, ...(component.snaps ?? [])]);
    const next = uiNumberKeyValue(current, component.min ?? null, component.max ?? null, component.step ?? 0, component.precision ?? null, factor, component.snaps ?? [], key.key, key.large);
    const text = localized(shownText(next));
    if (commitOnBlur) setDraft(text);
    else commitValue(text);
    return true;
  };
  const pressNumber = continuous && component.kind === "number";
  /** 🎹️ A continuous number field's press ends by keyboard like it does by pointer: Enter releases the open press with the last typed value and keeps focus (the next input opens a new press); Escape cancels it (the host drops it with zero trace); blur releases. `onInput` rather than `onChange` so a value typed back to what the controlled field shows still ticks. */
  const pressKey = (event: ReactKeyboardEvent<HTMLInputElement | HTMLTextAreaElement>) => {
    if (event.nativeEvent.isComposing || !lane.open()) return;
    if (event.key === "Enter") { event.preventDefault(); lane.commit(); return; }
    if (event.key === "Escape") { event.preventDefault(); event.stopPropagation(); setTyping(null); lane.abort("blur"); }
  };
  const provider = component.completion;
  const completion = focused && !completionDismissed && (provider === "xlsx-formula-en" || provider === "xlsx-formula-de") ? formulaCompletion(draft, completionCaret, formulaNames) : null;
  const signature = focused && (provider === "xlsx-formula-en" || provider === "xlsx-formula-de") ? formulaSignature(draft, completionCaret, signatures) : null;
  const selectedCompletion = completion?.candidates[Math.min(completionIndex, completion.candidates.length - 1)];
  const completionListId = `${controlDomId(context, record)}-completion`;
  const acceptCompletion = (field: HTMLInputElement, name: string) => {
    if (!completion) return;
    const suffix = draft.slice(completion.end);
    const insert = name + (suffix.startsWith("(") ? "" : "(");
    const next = draft.slice(0, completion.start) + insert + suffix;
    const position = completion.start + insert.length + (suffix.startsWith("(") ? 1 : 0);
    setDraft(next); setCompletionCaret(position); setCompletionDismissed(true);
    requestAnimationFrame(() => { field.focus(); field.setSelectionRange(position, position); });
  };
  const completionKey = (event: ReactKeyboardEvent<HTMLInputElement>): boolean => {
    if (!completion || event.nativeEvent.isComposing) return false;
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault(); event.stopPropagation();
      setCompletionIndex((index) => (index + (event.key === "ArrowDown" ? 1 : completion.candidates.length - 1)) % completion.candidates.length);
      return true;
    }
    if (event.key === "Escape") { event.preventDefault(); event.stopPropagation(); setCompletionDismissed(true); return true; }
    if ((event.key === "Enter" || event.key === "Tab") && selectedCompletion) { event.preventDefault(); event.stopPropagation(); acceptCompletion(event.currentTarget, selectedCompletion); return true; }
    return false;
  };
  const draftConflictId = `${controlDomId(context, record)}-draft-conflict`;
  const idlePresentation = !focused && (!commitOnBlur || draft === published) ? component.presentation ?? (component.kind === "number" && component.commit !== UI_NUMBER_TEXT_COMMIT && factor == null && component.precision == null ? localizedIdle(uiIdleNumberTextV1(uiNumberStoredText(published))) : null) : null;
  const recovery = draftConflict ? <>
    <span id={draftConflictId} role="alert" className="sr-only">{draftConflictLabel}</span>
    <Popover>
      <PopoverTrigger asChild><Button id={`${draftConflictId}-explain`} icon={resolveControlIconNode("triangle-alert")} aria-label={draftConflictLabel} title={draftConflictLabel} className="shrink-0 text-destructive" /></PopoverTrigger>
      <PopoverContent aria-label={draftConflictLabel} className="max-w-sm whitespace-normal">
        <p className="p-single text-sm">{draftConflictLabel}</p>
        <Button id={`${draftConflictId}-discard`} icon={resolveControlIconNode("undo-2")} text={draftDiscardLabel} onClick={() => { discardDraft(); setRefusal(null); }} />
      </PopoverContent>
    </Popover>
  </> : null;
  if (component.kind === "color" && component.commit === "swatch") {
    return <Swatch color={component.value} label={documentColorLabel} disabled={context.controls.disabled(record)} onPick={(color) => { recordRecentColor(color); dispatchTrigger(context, record, "commit", toUiValue(color)); }} />;
  }
  if (component.kind === "longText") {
    return (<>
      <Textarea
        id={controlDomId(context, record)}
        data-ui-node-id={record.id} data-ui-node-key={record.key} data-draft-dirty={commitOnBlur && draft !== published ? "true" : undefined}
        aria-label={record.accessibility.label ?? undefined}
        aria-labelledby={context.field?.label}
        aria-required={context.field?.required || undefined}
        aria-invalid={draftConflict || context.field?.invalid || undefined}
        aria-errormessage={context.field?.invalid ? context.field.error : undefined}
        aria-describedby={[context.field?.describedBy, draftConflict ? draftConflictId : undefined].filter(Boolean).join(" ") || undefined}
        disabled={context.controls.disabled(record)}
        className="min-h-[4.5rem] w-full min-w-0"
        value={idlePresentation ?? (commitOnBlur ? draft : typing ?? published)}
        placeholder={idlePresentation != null ? undefined : component.placeholder ?? undefined}
        onFocus={() => setFocused(true)}
        onChange={commitOnBlur ? (event) => setDraft(typedText(event)) : (event) => commitValue(event.target.value)}
        onKeyDown={commitOnBlur ? draftKey : undefined}
        onBlur={(event) => { setFocused(false); setTyping(null); if (commitOnBlur && blurCommitsV1(committedByEnterRef.current, event.target.value)) commitValue(event.target.value); committedByEnterRef.current = null; }}
      />
      {recovery}
      {refusedEdit}
    </>);
  }
  if (component.kind === "file") {
    return (
      <FileAnswerField
        id={controlDomId(context, record)}
        dataUiNodeId={record.id}
        dataUiNodeKey={record.key}
        value={value}
        accept={component.accept}
        maxBytes={component.maxBytes}
        disabled={context.controls.disabled(record)}
        label={record.accessibility.label ?? undefined}
        labelledBy={context.field?.label}
        describedBy={context.field?.describedBy}
        errorId={context.field?.error}
        required={context.field?.required}
        invalid={context.field?.invalid}
        send={async (args) => {
          const current = resolve();
          if (!current || context.controls.disabled(current) || !current.bindings?.some((binding) => binding.trigger === "change")) return false;
          const outcome = await dispatchTrigger(context, current, "change", args as unknown as UiValue);
          return !outcome || outcome.kind === "applied";
        }}
      />
    );
  }
  if (component.kind === "color") {
    const id = controlDomId(context, record);
    const disabled = context.controls.disabled(record);
    const label = record.accessibility.label ?? undefined;
    const pick = (hex: string) => {
      if (commitOnBlur) {
        commitDraft(hex);
        return;
      }
      const value = toUiValue(hex);
      if (!lane.open()) lane.offer(value);
      lane.commit(value);
    };
    return (
      <SharedBorderRow as="span" key={draftScope} className="w-full" data-ui-node-id={record.id} data-ui-node-key={record.key}>
        <ColourPicker id={id} swatchOnly sharedBorderCell label={label} labelledBy={context.field?.label}
          describedBy={[context.field?.describedBy, draftConflict ? draftConflictId : null].filter(Boolean).join(" ") || undefined}
          invalid={!!draftConflict || context.field?.invalid} value={commitOnBlur ? draft : published} disabled={disabled}
          onPreview={commitOnBlur ? undefined : colour => lane.offer(toUiValue(colour))}
          onCancel={reason => lane.abort(reason)} onPick={pick} />
        <HexColourField id={`${id}-hex`} value={published} label={label} labelledBy={context.field?.label} disabled={disabled}
          onCommit={hex => { recordRecentColor(hex); pick(hex); }} />
        {recovery}
      </SharedBorderRow>
    );
  }
  const inputType = HTML_INPUT_TYPES[component.kind ?? "text"];
  const shown = (value: number | null | undefined): number | undefined => (value == null ? undefined : factor == null ? value : value * factor);
  const refusalId = `${controlDomId(context, record)}-refusal`;
  const input = (
    <Input
      id={controlDomId(context, record)}
      data-ui-node-id={record.id} data-ui-node-key={record.key} data-draft-dirty={commitOnBlur && draft !== published ? "true" : undefined}
      role={component.kind === "number" ? "spinbutton" : provider ? "combobox" : undefined}
      aria-autocomplete={provider ? "list" : undefined}
      aria-expanded={provider ? !!completion : undefined}
      aria-controls={completion ? completionListId : undefined}
      aria-activedescendant={completion ? `${completionListId}-${Math.min(completionIndex, completion.candidates.length - 1)}` : undefined}
      aria-label={record.accessibility.label ?? undefined}
      aria-labelledby={context.field?.label}
      aria-required={context.field?.required || undefined}
      aria-invalid={refusal || draftConflict || context.field?.invalid ? true : undefined}
      aria-errormessage={context.field?.invalid ? context.field.error : undefined}
      aria-describedby={[context.field?.describedBy, refusal?.message ? refusalId : null, draftConflict ? draftConflictId : null].filter(Boolean).join(" ") || undefined}
      disabled={context.controls.disabled(record)}
      type={inputType}
      inputMode={component.kind === "number" ? "decimal" : undefined}
      autoComplete={AUTOFILL_TOKENS[component.kind ?? "text"]}
      {...(component.kind === "number" ? { "aria-valuenow": value.trim() !== "" && Number.isFinite(storedNumber) ? shown(storedNumber) : undefined, "aria-valuemin": shown(component.min), "aria-valuemax": shown(component.max) } : {})}
      className={context.tableCellId === record.id ? "min-h-0 w-full min-w-0 py-0" : "min-h-[var(--tree-inline-control-height,var(--size-medium))] w-full min-w-0"}
      value={idlePresentation ?? (commitOnBlur ? draft : typing ?? published)}
      placeholder={idlePresentation != null ? undefined : component.placeholder ?? undefined}
      onFocus={(event) => { setFocused(true); setCompletionCaret(event.currentTarget.selectionStart ?? 0); }}
      onSelect={(event) => { setCompletionCaret(event.currentTarget.selectionStart ?? 0); }}
      min={shown(component.min)}
      max={shown(component.max)}
      step={shown(component.step) ?? (component.kind === "number" && component.precision != null ? 10 ** -component.precision : undefined)}
      onChange={commitOnBlur ? (event) => { setDraft(typedText(event)); setCompletionCaret(event.target.selectionStart ?? 0); setCompletionIndex(0); setCompletionDismissed(false); } : pressNumber ? () => undefined : (event) => commitValue(event.target.value)}
      onInput={pressNumber ? (event) => commitValue(event.currentTarget.value) : undefined}
      onKeyDown={(event) => { if (completionKey(event)) return; if (lawKey(event)) return; if (commitOnBlur) draftKey(event); else if (pressNumber) pressKey(event); }}
      onBlur={(event) => { setFocused(false); setTyping(null); if (commitOnBlur) { const text = event.target.value; if (blurCommitsV1(committedByEnterRef.current, text)) commitValue(text); committedByEnterRef.current = null; } else if (continuous) lane.commit(); }}
    />
  );
  const field = (
    <span data-shared-border-cells={context.tableCellId === record.id ? "" : undefined} className="relative flex w-full min-w-0">
      {input}
      {completion ? <ul id={completionListId} role="listbox" aria-label={provider === "xlsx-formula-de" ? "Funktionsvorschläge" : "Function suggestions"} className="absolute left-0 top-full z-50 max-h-48 overflow-auto bg-background text-foreground">
        {completion.candidates.map((name, index) => <li id={`${completionListId}-${index}`} key={name} role="option" aria-selected={index === Math.min(completionIndex, completion.candidates.length - 1)} className={index === Math.min(completionIndex, completion.candidates.length - 1) ? "bg-accent" : undefined} onMouseDown={(event) => { event.preventDefault(); event.stopPropagation(); const field = document.getElementById(controlDomId(context, record)); if (field instanceof HTMLInputElement) acceptCompletion(field, name); }}>{name}</li>)}
      </ul> : null}
      {signature ? <SharedBorderRow role="status" aria-live="polite" aria-label={provider === "xlsx-formula-de" ? "Funktionsargumente" : "Function arguments"} className="absolute left-0 top-full z-40 bg-background text-foreground"><span data-shared-border-cell="">
        {signature.name}( {signature.parameters.map((parameter, index) => <span key={index}>{index > 0 ? ", " : ""}{index === Math.min(signature.argument, signature.parameters.length - 1) ? <strong aria-current="true">{provider === "xlsx-formula-de" ? signatureLabel(parameter, signatureLabels) : parameter}<span className="sr-only">{provider === "xlsx-formula-de" ? " (aktives Argument)" : " (active argument)"}</span></strong> : provider === "xlsx-formula-de" ? signatureLabel(parameter, signatureLabels) : parameter}</span>)} )
      </span></SharedBorderRow> : null}
      {recovery}
      {refusedEdit}
      {preview && preview.owner === previewOwner && preview.target === draftScope && preview.revision === previewRevision && preview.draft === draft ? <span role="status" aria-live="polite">{component.completion === "xlsx-formula-de" ? "Vorschau" : "Preview"}: {preview.value}</span> : null}
      {refusal?.message ? (
        <span id={refusalId} role={context.field?.error && document.getElementById(context.field.error)?.textContent?.trim() === refusal.message ? undefined : "alert"} data-slot="input-refusal" className="text-destructive block w-full text-xs leading-tight">
          {refusal.message}
        </span>
      ) : null}
    </span>
  );
  return field;
}

/** 🔽️ A select as its `appearance` says: a menu that opens its options, or — `segmented` — every option at once as a radio
 * group (`ToggleGroup` under radio semantics): one checked option, arrow keys move the choice, the chosen one never presses
 * off. Both dispatch the picked value on `Trigger::Change`.
 * A value that names no item (the empty value of an "add" or "delete" select) keeps the select CONTROLLED and unset, so the
 * placeholder shows and every item, the first included, is a change; an undefined value would make the menu uncontrolled and
 * show (and swallow the pick of) its first item. */
export function SelectView({ record, context }: { readonly record: UiNodeRecord; readonly context: UiControlContext }) {
  const component = record.component as Extract<Component, { type: "select" }>;
  const value = context.controls.value(record) ?? component.value;
  const scope = JSON.stringify([context.localDocumentOwner?.id, context.controls.surface(), context.domScope, record.key, component.appearance, (record.bindings ?? []).filter(binding => binding.trigger === "change")]);
  const lifetime = context.localDocumentOwner ?? context.controls.identity;
  const [opening, setOpening] = useState({ scope, lifetime, open: false });
  if (opening.scope !== scope || opening.lifetime !== lifetime) setOpening({ scope, lifetime, open: false });
  const [refusedEdit, watchEdit] = useRefusedEdit();
  if (component.appearance === "segmented") {
    return (<>
      <ToggleGroup
        id={controlDomId(context, record)}
        kind="single"
        semantics="radio"
        data-ui-node-id={record.id}
        data-ui-node-key={record.key}
        aria-label={record.accessibility.label ?? undefined}
        aria-labelledby={context.field?.label}
        aria-describedby={context.field?.describedBy}
        aria-required={context.field?.required || undefined}
        aria-invalid={context.field?.invalid || undefined}
        aria-errormessage={context.field?.invalid ? context.field.error : undefined}
        disabled={context.controls.disabled(record)}
        value={value}
        onValueChange={(value) => watchEdit(dispatchTrigger(context, record, "change", toUiValue(value)))}
        items={component.items.map((item, index) => ({ id: selectOptionDomId(controlDomId(context, record), index), value: item.value, icon: "circle-dot" as const, text: item.label }))}
      />
      {refusedEdit}
    </>);
  }
  return (<>
    <Select id={`${controlDomId(context, record)}-select`} disabled={context.controls.disabled(record)} value={value} open={opening.scope === scope && opening.lifetime === lifetime && opening.open} onOpenChange={(open) => setOpening({ scope, lifetime, open })} onValueChange={(value) => watchEdit(dispatchTrigger(context, record, "change", toUiValue(value)))}>
      <SelectTrigger id={controlDomId(context, record)} aria-label={record.accessibility.label ?? undefined} aria-labelledby={context.field?.label} aria-describedby={context.field?.describedBy} aria-required={context.field?.required || undefined} aria-invalid={context.field?.invalid || undefined} aria-errormessage={context.field?.invalid ? context.field.error : undefined} data-ui-node-id={record.id} data-ui-node-key={record.key} className="min-h-[var(--tree-inline-control-height,var(--size-medium))] w-full min-w-0" size="sm">
        <SelectValue placeholder={component.placeholder ?? interpLabel("ui.common.select")} />
      </SelectTrigger>
      <SelectContent>
        {component.items.map((item, index) => (
          <SelectItem key={`${record.id}:${index}:${item.value}`} value={item.value}>
            {item.label}
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
    {refusedEdit}
  </>);
}

export function ToggleView({ record, context }: { readonly record: UiNodeRecord; readonly context: UiControlContext }) {
  const component = record.component as Extract<Component, { type: "toggle" }>;
  const requiredLabel = useLabel("ui.blockList.required");
  const conflictLabel = useLabel("ui.host.inputDraftConflict");
  const discardLabel = useLabel("ui.host.inputDraftDiscard");
  const requiredId = useId();
  const conflictId = `${controlDomId(context, record)}-draft-conflict`;
  const field = context.field;
  const scopeOf = (candidate: UiNodeRecord) => JSON.stringify(["toggle", context.domScope ?? null, candidate.key, candidate.bindings]);
  const scope = scopeOf(record);
  const [draft, setDraft, commitDraft, discardDraft, conflicted] = useCommitDraft(String(component.on), scope, JSON.stringify(record.bindings), null, (raw, active) => {
    const current = context.controls.read(record.id);
    const target = current?.component.type === "toggle" && scopeOf(current) === scope ? current : context.controls.find?.(candidate => candidate.component.type === "toggle" && scopeOf(candidate) === scope);
    if (!active() || !target || context.controls.disabled(target)) throw new Error("Toggle command target changed");
    return dispatchTrigger(context, target, "change", toUiValue(raw === "true"));
  }, value => value, context.localDocumentOwner ?? context.controls.identity);
  const onChange = (next: boolean) => { const value = String(next); setDraft(value); commitDraft(value); };
  const errorMessage = field?.invalid ? field.error : undefined;
  const describedBy = [field?.describedBy, field?.required && component.appearance !== "checkbox" ? requiredId : undefined, conflicted ? conflictId : undefined].filter(Boolean).join(" ") || undefined;
  const disabled = context.controls.disabled(record) || conflicted;
  const recovery = conflicted ? <><span id={conflictId} role="alert" className="sr-only">{conflictLabel}</span><Button id={`${conflictId}-discard`} icon={resolveControlIconNode("undo-2")} text={discardLabel} onClick={discardDraft} /></> : null;
  if (component.appearance === "checkbox") return <><TreeCheckbox id={controlDomId(context, record)} checked={draft === "true"} disabled={disabled} text={component.text ?? undefined} ariaLabel={record.accessibility.label ?? component.text ?? undefined} ariaLabelledBy={component.text ? undefined : field?.label} ariaDescribedBy={describedBy} ariaRequired={field?.required} ariaInvalid={field?.invalid || conflicted} ariaErrorMessage={errorMessage} onCheckedChange={onChange} />{recovery}</>;
  return (
    <>
      <Toggle className="h-auto max-w-full shrink text-start [&_[data-slot=inline-label]]:whitespace-normal [&>button]:h-auto [&>button]:min-w-0 [&>button]:shrink [&>button]:grow [&>button]:whitespace-normal [&>button]:text-start" id={controlDomId(context, record)} data-ui-node-id={record.id} data-ui-node-key={record.key} pressed={draft === "true"} text={component.text ?? undefined} icon={component.icon ? resolveControlIconNode(component.icon) : undefined} disabled={disabled} aria-label={record.accessibility.label ?? component.text ?? undefined} aria-labelledby={field?.label} aria-describedby={describedBy} aria-invalid={field?.invalid || conflicted || undefined} aria-errormessage={errorMessage} onPressedChange={onChange} />
      {field?.required ? <span id={requiredId} className="sr-only">{requiredLabel}</span> : null}
      {recovery}
    </>
  );
}

export function SliderView({ record, context }: { readonly record: UiNodeRecord; readonly context: UiControlContext }) {
  const component = record.component as Extract<Component, { type: "slider" }>;
  const lane = useContinuousTriggerLane(context, record);
  const scalar = (values: readonly number[]) => toUiValue(values[0] ?? component.value);
  return (
    <Slider
      unit={component.displayUnit ?? component.unit}
      id={controlDomId(context, record)}
      data-ui-node-id={record.id} data-ui-node-key={record.key}
      aria-label={record.accessibility.label ?? undefined}
      aria-labelledby={context.field?.label}
      aria-describedby={context.field?.describedBy}
      aria-required={context.field?.required || undefined}
      aria-invalid={context.field?.invalid || undefined}
      aria-errormessage={context.field?.invalid ? context.field.error : undefined}
      aria-valuetext={uiAccessibilityValueV1(component).valueText ?? undefined}
      className="w-full min-w-0"
      disabled={context.controls.disabled(record)}
      max={component.max}
      min={component.min}
      step={component.step}
      snapValues={component.snaps}
      scale={component.scale ?? "linear"}
      appearance={component.appearance ?? "track"}
      displayFactor={component.displayFactor ?? null}
      precision={component.precision ?? null}
      limits={component.limits ?? null}
      value={[component.value]}
      onValueChange={(values) => lane.offer(toUiValue(values[0] ?? component.value))}
      onValueCommit={(values) => lane.commit(scalar(values))}
      onValueTypedCommit={(values) => lane.commitExact(scalar(values))}
      onPointerCancel={() => lane.abort("captureLost")}
      onBlur={() => lane.abort("blur")}
    />
  );
}

export function NumberStepperView({ record, context }: { readonly record: UiNodeRecord; readonly context: UiControlContext }) {
  const component = record.component as Extract<Component, { type: "numberStepper" }>;
  const lane = useContinuousTriggerLane(context, record);
  return (
    <Stepper
      id={controlDomId(context, record)}
      aria-label={record.accessibility.label ?? undefined}
      aria-labelledby={context.field?.label}
      aria-describedby={context.field?.describedBy}
      aria-required={context.field?.required || undefined}
      aria-invalid={context.field?.invalid || undefined}
      aria-errormessage={context.field?.invalid ? context.field.error : undefined}
      disabled={context.controls.disabled(record)}
      step={component.step}
      min={component.min ?? undefined}
      max={component.max ?? undefined}
      precision={component.precision ?? undefined}
      snapValues={component.snaps ?? []}
      displayFactor={component.displayFactor ?? null}
      unit={component.displayUnit ?? component.unit ?? null}
      limits={component.limits ?? null}
      aria-valuetext={uiAccessibilityValueV1(component).valueText ?? undefined}
      value={component.uniform ? component.value : undefined}
      mixed={!component.uniform}
      onChange={(value) => lane.offer(toUiValue(value))}
      onPointerUp={() => lane.commit()}
      onPointerCancel={() => lane.commit()}
      onEditCancel={() => lane.abort("blur")}
      onDelta={(record.bindings ?? []).some((binding) => binding.trigger === "delta") ? (delta) => dispatchTrigger(context, record, "delta", toUiValue(delta)) : undefined}
    />
  );
}

/** 🧭️ Only the ring that owns the input can finish or cancel its press. */
export function RingView({ record, context }: { readonly record: UiNodeRecord; readonly context: UiControlContext }) {
  const component = record.component as Extract<Component, { type: "ring" }>;
  const lane = useContinuousTriggerLane(context, record);
  return (
    <Ring id={controlDomId(context, record)} onOrbChange={(_id, _old, value) => lane.offer(toUiValue(value))}
      onOrbCommit={() => lane.commit()} onOrbCancel={() => lane.abort("captureLost")}
      orbs={[{ disabled: context.controls.disabled(record), id: component.orbId, label: record.accessibility.label ?? undefined, selected: true, t: component.t }]} />
  );
}

/** 🖼️ An icon picker named by its record's label (its kind select and its field both read it) and locked while the record
 * is disabled — an editor control like any other, dispatching the picked icon on `Trigger::Change`. */
export function IconSelectView({ record, context }: { readonly record: UiNodeRecord; readonly context: UiControlContext }) {
  const component = record.component as Extract<Component, { type: "iconSelect" }>;
  const id = controlDomId(context, record);
  const label = record.accessibility.label ?? null;
  return (
    <>
      {label === null ? null : (
        <span id={`${id}.label`} className="sr-only">
          {label}
        </span>
      )}
      <IconSelector
        aria-labelledby={label === null ? context.field?.label : `${id}.label`}
        classifyIconSelectorMode={component.classifierKind === "puzzle2d" ? classifyIconSelectorMode : undefined}
        disabled={context.controls.disabled(record)}
        id={id}
        onChange={(next) => dispatchTrigger(context, record, "change", toUiValue(next))}
        uniform={component.uniform}
        value={context.controls.value(record) ?? component.value}
      />
    </>
  );
}
//#endregion ComponentRenderers
//#endregion 🔖️UiInterpreter
