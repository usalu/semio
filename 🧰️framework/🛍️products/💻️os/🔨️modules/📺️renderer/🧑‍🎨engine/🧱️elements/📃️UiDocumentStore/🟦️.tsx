/// <reference types="vitest/importMeta" />
// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/📃️UiDocumentStore/component.tsx
/** 🗄️ `📃️UiDocumentStore` — the per-surface retained store for the semantic UI contract
 * (`semio-ui-contract`). Holds `{ revision, root, nodes: Map<UiNodeId, UiNodeRecord> }` and
 * applies a `UiPatch` **transactionally**: every op lands on a draft copy first, the draft is
 * validated against the same invariants the Rust `validate_snapshot`/`apply_patch` (`🦀️limits.rs`)
 * enforce, and only a fully-valid draft is swapped in. On ANY rejection the store is left
 * reference-identical to before — not just value-equal — so a rejected patch can never be mistaken
 * for a partial apply. This file is the TypeScript twin of that Rust algorithm: the React DOM
 * renderer, the GPU renderer, and every future renderer apply patches through logic that must agree,
 * and this is React's half of that agreement (see `🦀️limits.rs`'s own header doc for the Rust half).
 *
 * Subscriptions are per-node (`subscribeNode`/`useUiNode`, via `useSyncExternalStore`), so a
 * `SetComponent` on one node re-renders exactly the one component reading that node — never the
 * whole tree. `subscribeRoot`/`subscribeRevision` are separate channels for the rare consumer that
 * cares about tree shape or the document's own version rather than one node's content. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { useCallback, useSyncExternalStore } from "../⚛️react-port/🟦️.ts";
import { controlIsUnnamed, DEFAULT_UI_DOCUMENT_LIMITS, numberLimitValues, numberRangeIsValid, snapsAreValid } from "@semio-tech/ui-contract/limits";
export { DEFAULT_UI_DOCUMENT_LIMITS } from "@semio-tech/ui-contract/limits";
import { RetainedUiPatchCursor, RetainedUiSnapshotCursor, RetainedUiSurfaceOwner, type RetainedUiTransaction, type RetainedUiState } from "@semio-tech/framework";
import {
  type AccessibilitySpec,
  type ActionBinding,
  type BuiltNode,
  type Component,
  type MenuRef,
  type PatchRejection,
  type QuotaKind,
  type RowAction,
  type RowTarget,
  type StyleSpec,
  type SurfaceId,
  type UiContractViolation,
  type UiDocumentLimits,
  type UiNodeId,
  type UiNodeRecord,
  type UiPatch,
  type UiPatchOp,
  type UiRevision,
  type UiSnapshot,
  type UiTrigger,
  type UiActionId,
  type UiIntent,
  type UiValue,
} from "@semio-tech/framework";
// #endregion 🔌️Adapters

//#region 🔖️Limits
/** 🔢️ UTF-8 byte length, matching Rust's `str::len()` — `String.prototype.length` counts UTF-16 code
 * units and would silently disagree with the Rust side on any non-ASCII text. */
function utf8ByteLength(value: string): number {
  return new TextEncoder().encode(value).length;
}

function labelBytes(label: string | null | undefined): number {
  return label ? utf8ByteLength(label) : 0;
}

/** 📝️ Mirrors `🦦️limits.rs`'s `component_text_bytes` — scope-limited to the fields most likely to
 * carry large user-authored strings, not exhaustive over every field of every variant. */
function componentTextBytes(component: Component): number {
  switch (component.type) {
    case "container":
      return labelBytes(component.label) + (component.description?.length ? utf8ByteLength(component.description) : 0) + (component.error?.length ? utf8ByteLength(component.error) : 0);
    case "text":
      return utf8ByteLength(component.value);
    case "button":
      return utf8ByteLength(component.label);
    case "input":
      return utf8ByteLength(component.value) + labelBytes(component.placeholder);
    case "select":
      return component.items.reduce((sum, item) => sum + utf8ByteLength(item.label), 0) + labelBytes(component.placeholder);
    case "toggle":
      return labelBytes(component.text);
    case "keyValueList":
      return component.entries.reduce((sum, entry) => sum + utf8ByteLength(entry.label) + utf8ByteLength(entry.value), 0);
    case "treeSection":
      return labelBytes(component.label);
    case "treeItem":
      return utf8ByteLength(component.label) + (component.description?.length ? utf8ByteLength(component.description) : 0);
    case "image":
      return labelBytes(component.alt);
    case "progress":
      return utf8ByteLength(component.valueText);
    case "extension":
      return utf8ByteLength(component.extension);
    case "table":
      return utf8ByteLength(component.label) + component.columns.reduce((sum, column) => sum + utf8ByteLength(column), 0) + labelBytes(component.rowLabel) + labelBytes(component.columnLabel) + labelBytes(component.actionsLabel);
    case "tableRow":
      return component.cells.reduce((sum, cell) => sum + utf8ByteLength(cell), 0);
    case "separator":
    case "slider":
    case "numberStepper":
    case "ring":
    case "iconSelect":
    case "tree":
    case "surface":
      return 0;
  }
}

function accessibilityTextBytes(spec: AccessibilitySpec): number {
  return labelBytes(spec.label) + labelBytes(spec.description) + (spec.shortcut ? utf8ByteLength(spec.shortcut) : 0);
}

function bindingsTextBytes(bindings: readonly ActionBinding[]): number {
  return bindings.reduce((sum, binding) => sum + utf8ByteLength(binding.action.scope) + utf8ByteLength(binding.action.name) + (binding.capability ? utf8ByteLength(binding.capability) : 0), 0);
}

function menuTextBytes(menu: MenuRef | null | undefined): number {
  return menu ? utf8ByteLength(menu.id) : 0;
}

/** 🧮️ Mirrors `🦀️limits.rs`'s `patch_byte_estimate` — a rough, dependency-free proxy for wire cost. */
export function patchByteEstimate(patch: UiPatch): number {
  const OP_OVERHEAD_BYTES = 16;
  return patch.ops.reduce((sum, op) => sum + OP_OVERHEAD_BYTES + opTextBytes(op), 0);
}

function opTextBytes(op: UiPatchOp): number {
  switch (op.type) {
    case "upsert":
      return utf8ByteLength(op.key) + componentTextBytes(op.component) + accessibilityTextBytes(op.accessibility) + bindingsTextBytes(op.bindings ?? []) + menuTextBytes(op.menu);
    case "setComponent":
      return componentTextBytes(op.component);
    case "setChildren":
      return op.children.length * 8;
    case "setAccessibility":
      return accessibilityTextBytes(op.accessibility);
    case "setBindings":
      return bindingsTextBytes(op.bindings);
    case "setMenu":
      return menuTextBytes(op.menu);
    case "setLayout":
    case "setActivity":
    case "setStyle":
    case "remove":
    case "setRoot":
      return 0;
  }
}

function isFiniteOrUndefined(value: number | null | undefined): boolean {
  return value === null || value === undefined || Number.isFinite(value);
}

/** 🔢️ Mirrors `🦀️limits.rs`'s `component_is_finite`. */
function componentIsFinite(component: Component): boolean {
  switch (component.type) {
    case "slider":
      return [component.value, component.min, component.max, component.step, ...(component.snaps ?? []), ...(component.displayFactor == null ? [] : [component.displayFactor]), ...numberLimitValues(component.limits)].every(Number.isFinite);
    case "numberStepper":
      return [component.value, component.step, ...(component.snaps ?? []), ...(component.displayFactor == null ? [] : [component.displayFactor]), ...numberLimitValues(component.limits)].every(Number.isFinite);
    case "ring":
      return Number.isFinite(component.t);
    case "progress":
      return isFiniteOrUndefined(component.completed) && isFiniteOrUndefined(component.total);
    case "input":
      return isFiniteOrUndefined(component.min) && isFiniteOrUndefined(component.max) && isFiniteOrUndefined(component.step) && (component.snaps ?? []).every(Number.isFinite) && isFiniteOrUndefined(component.displayFactor) && numberLimitValues(component.limits).every(Number.isFinite);
    default:
      return true;
  }
}

/** 📏️ Mirrors `🦀️limits.rs`'s `component_number_range_is_valid`: travel, scale, display factor and limits agree. */
function componentNumberRangeIsValid(component: Component): boolean {
  if (component.type === "slider") return numberRangeIsValid(component.min, component.max, component.scale ?? "linear", component.displayFactor ?? null, component.limits ?? null, component.snaps ?? []);
  if (component.type === "numberStepper" || component.type === "input") return numberRangeIsValid(component.min ?? null, component.max ?? null, "linear", component.displayFactor ?? null, component.limits ?? null, component.snaps ?? []);
  return true;
}

/** 🧲️ Mirrors `🦀️limits.rs`'s `component_snaps_are_valid`: a slider's and a number field's detents obey the detent law. */
function componentSnapsAreValid(component: Component): boolean {
  if (component.type === "slider") return snapsAreValid(component.snaps ?? [], component.min, component.max);
  return (component.type !== "input" && component.type !== "numberStepper") || snapsAreValid(component.snaps ?? [], component.min ?? Number.NEGATIVE_INFINITY, component.max ?? Number.POSITIVE_INFINITY);
}

function isSection(component: Component): boolean {
  return component.type === "container" && component.role === "section";
}
//#endregion 🔖️Limits

//#region 🔖️Validate
type WalkFrame = { readonly kind: "enter"; readonly id: UiNodeId; readonly depth: number; readonly parentInSection: boolean; readonly parentRecord: UiNodeRecord | null } | { readonly kind: "exit"; readonly id: UiNodeId };

/** 🌲️ Mirrors `🦀️limits.rs`'s `validate_core` — same iterative preorder walk (explicit stack, never
 * recursive), same violation set, same short-circuit on an already-oversized node table. Generic over
 * a plain `ReadonlyMap` so it runs unmodified against either a freshly-received `UiSnapshot` or a
 * store's own retained state. */
export function validateUiDocumentCore(root: UiNodeId | null, nodes: ReadonlyMap<UiNodeId, UiNodeRecord>, limits: UiDocumentLimits): UiContractViolation[] {
  const violations: UiContractViolation[] = [];
  if (nodes.size > limits.maxNodes) {
    violations.push({ type: "nodeQuota", count: nodes.size, max: limits.maxNodes });
    return violations;
  }

  const visited = new Set<UiNodeId>();
  const onPath = new Set<UiNodeId>();

  if (root !== null && nodes.has(root)) {
    const stack: WalkFrame[] = [{ kind: "enter", id: root, depth: 0, parentInSection: false, parentRecord: null }];
    while (stack.length > 0) {
      const frame = stack.pop()!;
      if (frame.kind === "exit") {
        onPath.delete(frame.id);
        continue;
      }
      const { id, depth, parentInSection, parentRecord } = frame;
      if (onPath.has(id)) {
        violations.push({ type: "cycle", node: id });
        continue;
      }
      if (visited.has(id)) continue;
      visited.add(id);
      const record = nodes.get(id);
      if (!record) continue;

      if (controlIsUnnamed(record, parentRecord)) violations.push({ type: "unnamedControl", node: id });
      const inSection = parentInSection || isSection(record.component);
      if (parentInSection && isSection(record.component)) violations.push({ type: "sectionNested", node: id });
      if (!componentIsFinite(record.component)) violations.push({ type: "nonFiniteNumber", node: id });
      else if (!componentSnapsAreValid(record.component)) violations.push({ type: "invalidSnaps", node: id });
      else if (!componentNumberRangeIsValid(record.component)) violations.push({ type: "invalidNumberRange", node: id });
      if (depth > limits.maxDepth) {
        violations.push({ type: "depthQuota", node: id, depth, max: limits.maxDepth });
        continue;
      }

      onPath.add(id);
      stack.push({ kind: "exit", id });

      const seenKeys = new Set<string>();
      for (const childId of record.children ?? []) {
        const child = nodes.get(childId);
        if (!child) {
          violations.push({ type: "orphanChild", parent: id, child: childId });
          continue;
        }
        if (seenKeys.has(child.key)) violations.push({ type: "duplicateSiblingKey", parent: id, key: child.key });
        else seenKeys.add(child.key);
        stack.push({ kind: "enter", id: childId, depth: depth + 1, parentInSection: inSection, parentRecord: record });
      }
    }
  }

  for (const id of nodes.keys()) {
    if (!visited.has(id)) violations.push({ type: "danglingRoot", node: id });
  }
  return violations;
}
//#endregion 🔖️Validate

//#region 🔖️Apply
export type UiDocumentState = {
  readonly surface: SurfaceId;
  readonly revision: UiRevision;
  readonly root: UiNodeId | null;
  readonly nodes: ReadonlyMap<UiNodeId, UiNodeRecord>;
};

/** 🌱️ An empty document for `surface`, at revision zero with no root yet — mirrors
 * `crate::UiSnapshotState::new`. */
export function emptyUiDocumentState(surface: SurfaceId): UiDocumentState {
  return { surface, revision: 0, root: null, nodes: new Map() };
}

/** 📸️ Builds a retained state directly from a full `UiSnapshot` — the "whole-body replace" every
 * consumer uses to hydrate or resynchronize a surface, mirroring `From<UiSnapshot> for
 * UiSnapshotState` exactly, including that this does NOT validate (see `UiDocumentStore.loadSnapshot`'s
 * own doc for why that is the deliberately-correct behavior, not an oversight). A caller with a
 * genuinely untrusted whole snapshot in hand may still run {@link validateUiDocumentCore} itself. */
export function uiDocumentStateFromSnapshot(snapshot: UiSnapshot): UiDocumentState {
  const nodes = new Map<UiNodeId, UiNodeRecord>();
  for (const record of snapshot.nodes) nodes.set(record.id, record);
  return { surface: snapshot.surface, revision: snapshot.revision, root: snapshot.root, nodes };
}

function rejectQuota(quota: QuotaKind, actual: number, max: number): PatchRejection {
  return { type: "quotaExceeded", quota, actual, max };
}

/** 🩹️ Applies one op to `draft` (a fresh `Map`, safe to mutate in place — the caller already cloned
 * it), mirroring `🦀️limits.rs`'s `apply_op`. Returns a rejection instead of throwing so the caller can
 * bail out of the whole patch without having mutated the CALLER's real state (only `draft`, which is
 * discarded on rejection). */
function applyOp(draft: { root: UiNodeId | null; nodes: Map<UiNodeId, UiNodeRecord> }, op: UiPatchOp, limits: UiDocumentLimits): PatchRejection | null {
  const mutate = (id: UiNodeId): UiNodeRecord | PatchRejection => {
    const record = draft.nodes.get(id);
    return record ?? { type: "unknownNode", id };
  };

  switch (op.type) {
    case "upsert": {
      if ((op.children?.length ?? 0) > limits.maxChildren) return rejectQuota("children", op.children!.length, limits.maxChildren);
      const bytes = componentTextBytes(op.component);
      if (bytes > limits.maxTextBytes) return rejectQuota("textBytes", bytes, limits.maxTextBytes);
      const { type: _discardTag, ...record } = op;
      draft.nodes.set(op.id, record as UiNodeRecord);
      return null;
    }
    case "setComponent": {
      const bytes = componentTextBytes(op.component);
      if (bytes > limits.maxTextBytes) return rejectQuota("textBytes", bytes, limits.maxTextBytes);
      const record = mutate(op.id);
      if ("type" in record && record.type === "unknownNode") return record;
      draft.nodes.set(op.id, { ...(record as UiNodeRecord), component: op.component });
      return null;
    }
    case "setLayout": {
      const record = mutate(op.id);
      if ("type" in record && record.type === "unknownNode") return record;
      draft.nodes.set(op.id, { ...(record as UiNodeRecord), layout: op.layout });
      return null;
    }
    case "setActivity": {
      const record = mutate(op.id);
      if ("type" in record && record.type === "unknownNode") return record;
      draft.nodes.set(op.id, { ...(record as UiNodeRecord), activity: op.activity, disabled: op.disabled });
      return null;
    }
    case "setChildren": {
      if (op.children.length > limits.maxChildren) return rejectQuota("children", op.children.length, limits.maxChildren);
      const record = mutate(op.id);
      if ("type" in record && record.type === "unknownNode") return record;
      draft.nodes.set(op.id, { ...(record as UiNodeRecord), children: op.children });
      return null;
    }
    case "setStyle": {
      const record = mutate(op.id);
      if ("type" in record && record.type === "unknownNode") return record;
      draft.nodes.set(op.id, { ...(record as UiNodeRecord), style: op.style });
      return null;
    }
    case "setAccessibility": {
      const record = mutate(op.id);
      if ("type" in record && record.type === "unknownNode") return record;
      draft.nodes.set(op.id, { ...(record as UiNodeRecord), accessibility: op.accessibility });
      return null;
    }
    case "setBindings": {
      const record = mutate(op.id);
      if ("type" in record && record.type === "unknownNode") return record;
      draft.nodes.set(op.id, { ...(record as UiNodeRecord), bindings: op.bindings });
      return null;
    }
    case "setMenu": {
      const record = mutate(op.id);
      if ("type" in record && record.type === "unknownNode") return record;
      draft.nodes.set(op.id, { ...(record as UiNodeRecord), menu: op.menu });
      return null;
    }
    case "remove": {
      const stack: UiNodeId[] = [op.id];
      while (stack.length > 0) {
        const current = stack.pop()!;
        const record = draft.nodes.get(current);
        if (record) {
          draft.nodes.delete(current);
          stack.push(...(record.children ?? []));
        }
      }
      return null;
    }
    case "setRoot":
      draft.root = op.id;
      return null;
  }
}

/** 🩹️ Mirrors `🦀️limits.rs`'s `apply_patch` — totally transactional. `base_revision` must equal
 * `state.revision`; every op then applies to a draft `Map` CLONED from `state.nodes` up front, never
 * to `state` itself; the draft is validated via {@link validateUiDocumentCore}; only on success does
 * the caller's state swap to the draft. On any rejection path this function returns `{ok:false}` and
 * never mutates `state` — the returned object on success is a NEW `UiDocumentState`, so a caller that
 * discards it on rejection has touched nothing. */
export function applyUiPatch(state: UiDocumentState, patch: UiPatch, limits: UiDocumentLimits = DEFAULT_UI_DOCUMENT_LIMITS): { readonly ok: true; readonly state: UiDocumentState } | { readonly ok: false; readonly rejection: PatchRejection } {
  if (patch.baseRevision !== state.revision) return { ok: false, rejection: { type: "revisionMismatch", expected: state.revision, actual: patch.baseRevision } };
  if (patch.ops.length > limits.maxPatchOps) return { ok: false, rejection: rejectQuota("patchOps", patch.ops.length, limits.maxPatchOps) };
  const estimatedBytes = patchByteEstimate(patch);
  if (estimatedBytes > limits.maxPatchBytes) return { ok: false, rejection: rejectQuota("patchBytes", estimatedBytes, limits.maxPatchBytes) };

  const draft = { root: state.root, nodes: new Map(state.nodes) };
  for (const op of patch.ops) {
    const rejection = applyOp(draft, op, limits);
    if (rejection) return { ok: false, rejection };
  }

  const violations = validateUiDocumentCore(draft.root, draft.nodes, limits);
  if (violations.length > 0) return { ok: false, rejection: { type: "invariantViolated", violations } };

  return { ok: true, state: { surface: state.surface, revision: patch.revision, root: draft.root, nodes: draft.nodes } };
}
//#endregion 🔖️Apply

//#region 🔖️Reconcile
/** 🧬️ Mints one flat retained snapshot from an authored {@link BuiltNode} tree. A node with the key and component type of a child its parent already had in `previous` keeps that child's id, so a sibling that comes or goes never remounts it; every other node gets a new id. Patch-time transition hints intentionally start empty. */
export function builtNodeToSnapshot(surface: SurfaceId, root: BuiltNode, revision: UiRevision = 0, layoutEpoch: bigint = 0n, previous?: UiDocumentState): UiSnapshot {
  const nodes: UiNodeRecord[] = [];
  let nextId = 1;
  for (const id of previous?.nodes.keys() ?? []) nextId = Math.max(nextId, id + 1);
  const identity = (node: Pick<UiNodeRecord, "key" | "component">) => `${node.component.type}:${node.key}`;
  const held = (ids: readonly UiNodeId[]) => {
    const byIdentity = new Map<string, UiNodeRecord[]>();
    for (const id of ids) {
      const record = previous?.nodes.get(id);
      if (record) byIdentity.set(identity(record), [...(byIdentity.get(identity(record)) ?? []), record]);
    }
    return byIdentity;
  };
  const mint = (node: BuiltNode, siblings: Map<string, UiNodeRecord[]>): UiNodeId => {
    const prior = siblings.get(identity(node))?.shift();
    const id = prior?.id ?? nextId++;
    const priorChildren = held(prior?.children ?? []);
    const children = node.children.map((child) => mint(child, priorChildren));
    nodes.push({
      id,
      key: node.key,
      component: node.component,
      layout: node.layout,
      style: node.style,
      activity: node.activity,
      disabled: node.disabled,
      transition: null,
      accessibility: node.accessibility,
      bindings: node.bindings,
      menu: node.menu,
      children,
    });
    return id;
  };
  const rootId = mint(root, held(previous?.root == null ? [] : [previous.root]));
  return { surface, revision, root: rootId, nodes, layoutEpoch };
}
//#endregion 🔖️Reconcile

//#region 🔖️Store
type Listener = () => void;

/** 🟰️ Structural equality over plain JSON-like data, bigint and typed arrays, so a resynchronising snapshot keeps the previous record reference of every unchanged node. */
export function sameUiStructure(a: unknown, b: unknown): boolean {
  if (Object.is(a, b)) return true;
  if (typeof a !== "object" || typeof b !== "object" || a === null || b === null) return false;
  if (ArrayBuffer.isView(a) || ArrayBuffer.isView(b)) {
    if (!ArrayBuffer.isView(a) || !ArrayBuffer.isView(b) || a.byteLength !== b.byteLength) return false;
    const left = new Uint8Array(a.buffer, a.byteOffset, a.byteLength);
    const right = new Uint8Array(b.buffer, b.byteOffset, b.byteLength);
    return left.every((byte, index) => byte === right[index]);
  }
  if (Array.isArray(a) !== Array.isArray(b)) return false;
  if (Array.isArray(a) && Array.isArray(b)) return a.length === b.length && a.every((item, index) => sameUiStructure(item, b[index]));
  const left = a as Record<string, unknown>;
  const right = b as Record<string, unknown>;
  const keys = Object.keys(left);
  return keys.length === Object.keys(right).length && keys.every(key => Object.hasOwn(right, key) && sameUiStructure(left[key], right[key]));
}

/** 🗄️ A per-surface retained store — see this file's header doc for the transactional/subscription
 * contract. One instance per live surface; the caller (typically `PluginRuntime`) owns its lifetime. */
export class UiDocumentStore {
  private state: UiDocumentState;
  private readonly limits: UiDocumentLimits;
  private readonly nodeListeners = new Map<UiNodeId, Set<Listener>>();
  private readonly rootListeners = new Set<Listener>();
  private readonly revisionListeners = new Set<Listener>();
  private seq = 0n;

  constructor(surface: SurfaceId, limits: UiDocumentLimits = DEFAULT_UI_DOCUMENT_LIMITS) {
    this.state = emptyUiDocumentState(surface);
    this.limits = limits;
  }

  getState(): UiDocumentState {
    return this.state;
  }

  /** 📸️ Hydrates/resynchronizes the whole store from a freshly-received `UiSnapshot` — mirrors
   * `crate::UiSnapshotState`'s `From<UiSnapshot>` EXACTLY, including that conversion's own lack of
   * validation: this crate's one validated entry point is `apply_patch`'s draft-then-validate flow,
   * never a bare snapshot conversion (a `UiSnapshot` only ever originates from this contract's own
   * authoritative runtime, which built it through validated patches in the first place — a `UiPatch`
   * is the untrusted-input boundary this contract defends, not a whole-body replace). Confirmed
   * against the shared conformance corpus: every `🚫️rejection` fixture loads its `.snapshot.json`
   * unchecked and only asserts the FOLLOWING `.patch.json` is rejected. */
  loadSnapshot(snapshot: UiSnapshot): void {
    const previous = this.state;
    const next = uiDocumentStateFromSnapshot(snapshot);
    const nodes = new Map(next.nodes);
    const parentOf = new Map<UiNodeId, UiNodeId>();
    for (const [id, record] of next.nodes) for (const childId of record.children ?? []) parentOf.set(childId, id);
    const changed = new Set<UiNodeId>();
    for (const [id, record] of next.nodes) {
      const prior = previous.nodes.get(id);
      if (prior !== undefined && sameUiStructure(prior, record)) continue;
      for (let at: UiNodeId | undefined = id; at !== undefined && !changed.has(at); at = parentOf.get(at)) changed.add(at);
    }
    for (const id of next.nodes.keys()) {
      const prior = previous.nodes.get(id);
      if (prior !== undefined && !changed.has(id)) nodes.set(id, prior);
    }
    this.state = { ...next, nodes };
    this.notifyDiff(previous, this.state);
  }

  /** 🩹️ Applies `patch` transactionally via {@link applyUiPatch}. On success, notifies exactly the
   * per-node listeners whose record reference actually changed (never the whole tree), plus the
   * root/revision channels when those moved. On rejection, notifies nobody — the store is
   * reference-identical to before. */
  applyPatch(patch: UiPatch): { readonly ok: true } | { readonly ok: false; readonly rejection: PatchRejection } {
    const result = applyUiPatch(this.state, patch, this.limits);
    if (!result.ok) return result;
    const previous = this.state;
    this.state = result.state;
    this.notifyDiff(previous, this.state);
    return { ok: true };
  }

  /** 🧹️ Returns the store to the empty document at revision 0 — the receiver state a `patch-rejected` leaves
   * behind, which the producer's full resend (a fresh reconciler, base revision 0) assumes. Subscribers see the
   * removal like any other change. */
  reset(): void {
    const previous = this.state;
    this.state = emptyUiDocumentState(previous.surface);
    this.notifyDiff(previous, this.state);
  }

  private notifyDiff(previous: UiDocumentState, next: UiDocumentState): void {
    if (previous.revision !== next.revision) for (const listener of this.revisionListeners) listener();
    if (previous.root !== next.root) for (const listener of this.rootListeners) listener();
    const touched = new Set<UiNodeId>();
    for (const [id, record] of next.nodes) if (previous.nodes.get(id) !== record) touched.add(id);
    for (const id of previous.nodes.keys()) if (!next.nodes.has(id)) touched.add(id);
    for (const id of touched) {
      const listeners = this.nodeListeners.get(id);
      if (listeners) for (const listener of listeners) listener();
    }
  }

  subscribeNode(id: UiNodeId): (onStoreChange: Listener) => () => void {
    return (onStoreChange: Listener) => {
      let listeners = this.nodeListeners.get(id);
      if (!listeners) {
        listeners = new Set();
        this.nodeListeners.set(id, listeners);
      }
      listeners.add(onStoreChange);
      return () => {
        listeners!.delete(onStoreChange);
        if (listeners!.size === 0) this.nodeListeners.delete(id);
      };
    };
  }

  getNodeSnapshot = (id: UiNodeId): UiNodeRecord | undefined => this.state.nodes.get(id);
  findNode = (predicate: (record: UiNodeRecord) => boolean): UiNodeRecord | undefined => { for (const record of this.state.nodes.values()) if (predicate(record)) return record; return undefined; };

  subscribeRoot = (onStoreChange: Listener): (() => void) => {
    this.rootListeners.add(onStoreChange);
    return () => this.rootListeners.delete(onStoreChange);
  };

  getRootSnapshot = (): UiNodeId | null => this.state.root;

  subscribeRevision = (onStoreChange: Listener): (() => void) => {
    this.revisionListeners.add(onStoreChange);
    return () => this.revisionListeners.delete(onStoreChange);
  };

  getRevisionSnapshot = (): UiRevision => this.state.revision;

  /** 🎬️ Builds a `UiIntent` carrying this store's OWN current `revision` and a per-surface monotonic
   * `seq` — the two fields that let a host recognise and drop a stale interaction instead of
   * misapplying it against geometry the user never actually saw. Replaces the old per-control
   * `dispatch(controllerId, action, args)` plumbing: one helper, called once per user gesture. */
  buildIntent(record: UiNodeRecord, binding: ActionBinding, input?: UiValue): UiIntent {
    this.seq += 1n;
    return {
      surface: this.state.surface,
      revision: this.state.revision,
      node: record.id,
      nodeKey: record.key,
      trigger: binding.trigger,
      action: binding.action,
      args: binding.args,
      input: input ?? null,
      seq: this.seq,
    };
  }
}

/** 🎯️ The `activate` binding `verb` fires on a row's ONE target — its scope, version and argument map — the twin of the
 * contract's `RowTarget::binding`, so a tree row and a table row with the same target dispatch identically. */
export function rowTargetBinding(target: RowTarget, verb: string): ActionBinding {
  return { trigger: "activate", action: { scope: target.scope, name: verb, version: target.version }, args: target.args ?? null, capability: null };
}

/** 🚫️ Why a row action does not dispatch — the twin of the contract's `RowActionRefusal`. */
export type RowActionRefusal = "disabled";

/** 🎬️ The binding one of a row's actions fires on its target, refused typed when the action is disabled — the twin of the
 * contract's `RowTarget::action_binding`, so no host dispatches what the row paints disabled. */
export function rowActionBinding(target: RowTarget, action: RowAction): { readonly ok: true; readonly binding: ActionBinding } | { readonly ok: false; readonly refusal: RowActionRefusal } {
  return action.disabled ? { ok: false, refusal: "disabled" } : { ok: true, binding: rowTargetBinding(target, action.verb) };
}

/** ▶️ A tree or table row's activation — its target's activation verb — or `undefined`; a row never carries a record
 * `activate` binding. */
export function rowActivationBinding(record: UiNodeRecord): ActionBinding | undefined {
  const component = record.component;
  if (component.type !== "treeItem" && component.type !== "tableRow") return undefined;
  const target = component.target;
  return target?.activation ? rowTargetBinding(target, target.activation) : undefined;
}

/** 🎬️ The binding `record` fires for `trigger`: a row's activation is its target verb, every other moment its own record
 * binding. */
function bindingForTrigger(record: UiNodeRecord, trigger: UiTrigger): ActionBinding | undefined {
  return (trigger === "activate" ? rowActivationBinding(record) : undefined) ?? (record.bindings ?? []).find((candidate) => candidate.trigger === trigger);
}

/** 🎬️ Finds `record`'s binding for `trigger` and builds the `UiIntent`, or `undefined` when the node declares no binding for
 * that lifecycle moment — the one place a component decides "do I even have an action to fire here" before asking the
 * store to mint the intent. */
export function emitIntent(store: UiDocumentStore, record: UiNodeRecord, trigger: UiTrigger, input?: UiValue): UiIntent | undefined {
  const binding = bindingForTrigger(record, trigger);
  if (!binding) return undefined;
  return store.buildIntent(record, binding, input);
}

/** 🔎️ The `UiActionId` a node fires for `trigger`, or `undefined` — used by the conformance suite to
 * assert reachable action ids without duplicating {@link emitIntent}'s lookup. */
export function actionIdForTrigger(record: UiNodeRecord, trigger: UiTrigger): UiActionId | undefined {
  return bindingForTrigger(record, trigger)?.action;
}
//#endregion 🔖️Store

//#region 👥️GuestPresence
/** 👥️ One `(surface, node key)`'s own render-plane presence, as the guest published it. */
export type GuestPresenceMarkV1 = {
  readonly selected: boolean;
  readonly hovered: boolean;
  readonly previewed: boolean;
  readonly color: number | null;
};

/** 👥️ The guest's whole live presence table, keyed by node key — the shape
 * `UiPresenceOverlayContext` consumes. */
export type GuestPresenceTableV1 = { readonly byKey: ReadonlyMap<string, GuestPresenceMarkV1> };

const EMPTY_GUEST_PRESENCE: GuestPresenceTableV1 = { byKey: new Map() };
const guestPresenceBySurface = new Map<string, Map<string, GuestPresenceMarkV1>>();
const guestPresenceListeners = new Set<() => void>();
let guestPresenceTable: GuestPresenceTableV1 = EMPTY_GUEST_PRESENCE;

function rebuildGuestPresenceTable(): void {
  const byKey = new Map<string, GuestPresenceMarkV1>();
  for (const marks of guestPresenceBySurface.values()) for (const [key, mark] of marks) byKey.set(key, mark);
  guestPresenceTable = byKey.size === 0 ? EMPTY_GUEST_PRESENCE : { byKey };
}

function guestPresenceMarkEquals(left: GuestPresenceMarkV1 | undefined, right: GuestPresenceMarkV1): boolean {
  return left !== undefined && left.selected === right.selected && left.hovered === right.hovered && left.previewed === right.previewed && left.color === right.color;
}

/**
 * 👥️ Records what the guest's `turn-result.presence` said, and notifies every subscribed reader.
 *
 * The guest's `PresenceHub` reports only keys that moved, and `retire_dropped_presence`
 * (`🔌️plugin/🦀️.rs`) publishes an explicitly CLEARED mark for a key that lost its mark — so a
 * fully-idle mark is a deletion here, never a stored `selected: false`. Anything else would leave the
 * table growing one entry per row the user ever touched.
 *
 * Presence is deliberately NOT a document revision: it changes at input frequency, so it carries no
 * patch, no undo group and no store notification — only this table and its own listener set.
 */
export function publishGuestPresenceV1(updates: readonly { readonly surface: string; readonly nodeKey: string; readonly own: GuestPresenceMarkV1 }[]): void {
  let changed = false;
  for (const update of updates) {
    const idle = !update.own.selected && !update.own.hovered && !update.own.previewed;
    const marks = guestPresenceBySurface.get(update.surface);
    if (idle) {
      if (marks?.delete(update.nodeKey)) changed = true;
      if (marks && marks.size === 0) guestPresenceBySurface.delete(update.surface);
      continue;
    }
    const target = marks ?? new Map<string, GuestPresenceMarkV1>();
    if (guestPresenceMarkEquals(target.get(update.nodeKey), update.own)) continue;
    target.set(update.nodeKey, update.own);
    guestPresenceBySurface.set(update.surface, target);
    changed = true;
  }
  if (!changed) return;
  rebuildGuestPresenceTable();
  for (const listener of guestPresenceListeners) listener();
}

/** 👥️ The current table — a stable reference between publications, as `useSyncExternalStore` requires. */
export function guestPresenceTableV1(): GuestPresenceTableV1 {
  return guestPresenceTable;
}

export function subscribeGuestPresenceV1(listener: () => void): () => void {
  guestPresenceListeners.add(listener);
  return () => guestPresenceListeners.delete(listener);
}

/** 🧹️ Forgets one surface's marks — a surface whose instance went away must not keep painting rows. */
export function forgetGuestPresenceSurfaceV1(surface: string): void {
  if (!guestPresenceBySurface.delete(surface)) return;
  rebuildGuestPresenceTable();
  for (const listener of guestPresenceListeners) listener();
}
//#endregion 👥️GuestPresence

//#region 🔖️Hooks
/** 🪝️ Subscribes to exactly node `id` — re-renders only when THAT node's record reference changes. */
export function useUiNode(store: UiDocumentStore, id: UiNodeId): UiNodeRecord | undefined {
  const subscribe = useCallback((onStoreChange: () => void) => store.subscribeNode(id)(onStoreChange), [store, id]);
  return useSyncExternalStore(subscribe, () => store.getNodeSnapshot(id));
}

export function useUiDocumentRoot(store: UiDocumentStore): UiNodeId | null {
  return useSyncExternalStore(store.subscribeRoot, store.getRootSnapshot);
}

export function useUiDocumentRevision(store: UiDocumentStore): UiRevision {
  return useSyncExternalStore(store.subscribeRevision, store.getRevisionSnapshot);
}
//#endregion 🔖️Hooks
