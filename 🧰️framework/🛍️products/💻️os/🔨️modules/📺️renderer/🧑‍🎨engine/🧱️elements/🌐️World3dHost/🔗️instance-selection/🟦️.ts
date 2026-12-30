import { pointerPressButtonV1 } from "@semio-tech/ui/modules/keybinding-text-interpretation";
import type { InteractionTarget } from "@semio-tech/framework";
/** 🔗️ Instance, selection and leftover-overlay parsing and residency, interaction and LOD parsing, context-menu targets, raycast helpers and the world interaction domain.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | World3dHost}, which re-exports every public name below so import specifiers stay unchanged.
 */

import { leftoverWorldGumballPoseV1 } from "../../🛠️ShellHelpers/🔩️plumbing/🎮️leftover-views/🟦️.ts";
import { parseJsonArray } from "../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import {
  type World3dMarkerInteractionFields,
  type WorldEngagementPreviewItem,
  type WorldInstanceRecord,
  type WorldInteractionRecord,
  type WorldLodRecord,
  type WorldMeshRecord,
  type WorldSelectionRecord
} from "../🔭️scene-schema/🟦️.ts";


//#region 🔖️World3dHost
//#region WorldSceneParsing
function parseInstances(instancesJson: string): WorldInstanceRecord[] {
  try {
    const parsed = JSON.parse(instancesJson);
    return Array.isArray(parsed) ? (parsed as WorldInstanceRecord[]) : [];
  } catch {
    return [];
  }
}

const WORLD_INSTANCE_RECORD_TEXT = new WeakMap<WorldInstanceRecord, string>();

/** 🧾️ A record's serialized JSON, memoized per record object so a retained record is serialized once. */
function worldInstanceRecordText(record: WorldInstanceRecord): string {
  let text = WORLD_INSTANCE_RECORD_TEXT.get(record);
  if (text === undefined) {
    text = JSON.stringify(record);
    WORLD_INSTANCE_RECORD_TEXT.set(record, text);
  }
  return text;
}

/** 🪪️ `parsed`, with every record whose retained twin (same id) serializes identically replaced by that twin. */
function internWorldInstanceRecords(retained: readonly WorldInstanceRecord[] | null, parsed: WorldInstanceRecord[]): WorldInstanceRecord[] {
  if (!retained || retained.length === 0) return parsed;
  const byId = new Map(retained.map((record) => [record.id, record]));
  return parsed.map((record) => {
    const twin = byId.get(record.id);
    return twin !== undefined && worldInstanceRecordText(twin) === worldInstanceRecordText(record) ? twin : record;
  });
}

/** 🚚️ The `instancesDeltaJson` lane's declared shape — see the Rust `World3dScene::instances_delta_json`. */
export type WorldInstanceDeltaV1 = {
  readonly base: number;
  readonly revision: number;
  readonly count: number;
  readonly changed: readonly WorldInstanceRecord[];
  readonly removed: readonly string[];
};

/** 🧾️ One consumer's retained instance set and the delta revision it stands at. */
export type WorldInstanceResidencyV1 = {
  readonly revision: number;
  readonly records: readonly WorldInstanceRecord[];
};

export function parseWorldInstanceDelta(deltaJson: string | null | undefined): WorldInstanceDeltaV1 | null {
  if (!deltaJson) return null;
  try {
    const parsed = JSON.parse(deltaJson) as Partial<WorldInstanceDeltaV1>;
    if (typeof parsed?.revision !== "number" || typeof parsed?.base !== "number" || !Array.isArray(parsed.changed)) return null;
    return { base: parsed.base, revision: parsed.revision, count: typeof parsed.count === "number" ? parsed.count : parsed.changed.length, changed: parsed.changed, removed: Array.isArray(parsed.removed) ? parsed.removed : [] };
  } catch {
    return null;
  }
}

/**
 * 🚚️ Advances one consumer's retained instance set by the publication it just received.
 *
 * ⏱️ Ticket 26/09/02/PUZZLE-3D-END-TO-END wave B44. A pose edit on a large document republishes the
 * whole `instancesJson` lane — 55 KiB / 180 records on Nakagin — and every consumer used to re-parse
 * all of it to learn that ONE instance moved. When the producer also publishes
 * `instancesDeltaJson` and this consumer's retained set is exactly at that delta's `base`, the
 * changed records are substituted BY ID and every untouched record keeps its object identity, so the
 * downstream instanced-mesh memos see only the instances that actually moved.
 *
 * 🧯️ In-place application is deliberately restricted to pure UPDATES of ids already retained.
 * `instancesJson` is index-addressed (`worldPick` resolves a hit by array position, which is why a
 * hidden instance stays in the array at zero scale), so an addition or a removal — anything that can
 * reorder — falls back to the authoritative full parse. Same for a delta whose `base` does not match,
 * a `count` that disagrees with the result, or a producer that publishes no delta at all: the full
 * lane is always correct, so ignoring the delta can only cost time, never correctness.
 *
 * 🪪️ A fallback still keeps the object identity of every retained record whose re-parsed record is
 * value-equal (same serialized JSON). A running fill APPENDS placements, so every one of its refreshes
 * falls back; re-issuing all records re-rendered every instance of the document per refresh, where only
 * the appended ones changed.
 */
export function advanceWorldInstanceResidency(previous: WorldInstanceResidencyV1 | null, instancesJson: string, deltaJson: string | null | undefined): WorldInstanceResidencyV1 {
  const delta = parseWorldInstanceDelta(deltaJson);
  const retained = previous?.records ?? null;
  const retainedIds = delta !== null && retained !== null && delta.changed.length > 0 ? new Set(retained.map((record) => record.id)) : null;
  const applicable =
    delta !== null &&
    retained !== null &&
    previous?.revision === delta.base &&
    delta.removed.length === 0 &&
    delta.count === retained.length &&
    delta.changed.every((record) => retainedIds!.has(record.id));
  if (!applicable) return { revision: delta?.revision ?? -1, records: internWorldInstanceRecords(retained, parseInstances(instancesJson)) };
  if (delta.changed.length === 0) return { revision: delta.revision, records: retained };
  const replacements = new Map(delta.changed.map((record) => [record.id, record]));
  return { revision: delta.revision, records: retained.map((existing) => replacements.get(existing.id) ?? existing) };
}

export function parseSelection(selectionJson: string): WorldSelectionRecord {
  try {
    return JSON.parse(selectionJson) as WorldSelectionRecord;
  } catch {
    return { method: "rectangle", ids: [] };
  }
}

export type LeftoverWorldSelectionOverlayV1 = {
  readonly ids: readonly string[];
  readonly hoveredId: string | null;
  readonly hoveredDomain?: string | null;
  readonly gumballActive: boolean;
  readonly gumballAnchorId: string | null;
  readonly activeUtility?: string | null;
  readonly activeToolId?: string | null;
  /** 🧹️ Guest published an explicit emptying pick — the host must not resurrect prior overlay ids. */
  readonly selectionCleared?: boolean;
};

/** 🪟️ The overlay fields ONE pane owns. Everything else in the overlay is the document's, shared by
 * every pane of it: `ids`/`gumball*` are a document selection (B20) and `activeToolId` is a
 * mode-level tool. Hover and the armed window utility belong to the window
 * INSTANCE that resolved them (wave B9), so one pane arming Brush must never read back in another. */
const LEFTOVER_WORLD_WINDOW_FIELDS = ["hoveredId", "hoveredDomain", "activeUtility"] as const;

/** 🪟️ An overlay publication can address one window, shared app fields, or every window in a full replacement. */
export type LeftoverWorldOverlayScopeV1 = { readonly kind: "window"; readonly windowId: string } | { readonly kind: "document" | "allWindows"; readonly program?: string | null };

type OverlayStore = {
  readonly windows: Map<string, LeftoverWorldSelectionOverlayV1>;
  readonly listeners: Set<() => void>;
  document: LeftoverWorldSelectionOverlayV1 | null;
};

const standaloneRoot = {};
const overlays = new WeakMap<object, Map<string | null, OverlayStore>>();

const overlayOwners = new WeakMap<object, (windowId: string) => string | null>();

/** 🪪️ Resolve window ownership against the live roster, including names with separators. */
export function bindWorldOverlayProgramsV1(root: object, resolve: (windowId: string) => string | null): void {
  overlayOwners.set(root, resolve);
}

export function worldOverlayProgramV1(windowId?: string | null, root?: object): string | null {
  return root && windowId ? overlayOwners.get(root)?.(windowId) ?? null : null;
}

function overlayStore(root: object = standaloneRoot, program: string | null = null): OverlayStore {
  let programs = overlays.get(root);
  if (!programs) overlays.set(root, programs = new Map());
  let store = programs.get(program);
  if (!store) programs.set(program, store = { windows: new Map(), listeners: new Set(), document: null });
  return store;
}

/** 🧹️ Clear retired state while keeping mounted subscriptions valid until React detaches them. */
export function retireWorldOverlaysV1(root: object, program?: string | null): void {
  const programs = overlays.get(root);
  if (!programs) return;
  for (const [id, store] of programs) {
    if (program !== undefined && id !== program) continue;
    const changed = store.document !== null || store.windows.size > 0;
    store.windows.clear();
    store.document = null;
    if (changed) for (const listener of store.listeners) listener();
    if (!store.listeners.size) programs.delete(id);
  }
}

/** 🈳️ The window fields of a document slot that no document-wide publication has spoken for: no hover, no armed utility. */
const LEFTOVER_WORLD_NO_WINDOW_FIELDS: LeftoverWorldSelectionOverlayV1 = { ids: [], hoveredId: null, hoveredDomain: null, gumballActive: false, gumballAnchorId: null, activeUtility: null };
const leftoverWorldWindowOverlayMemo = new WeakMap<LeftoverWorldSelectionOverlayV1, { readonly document: LeftoverWorldSelectionOverlayV1 | null; readonly merged: LeftoverWorldSelectionOverlayV1 }>();

/** 🪪️ `document`'s own shared fields with `window`'s per-pane fields laid over them. */
function leftoverWorldOverlayForWindowFieldsV1(document: LeftoverWorldSelectionOverlayV1, window: LeftoverWorldSelectionOverlayV1): LeftoverWorldSelectionOverlayV1 {
  const merged: Record<string, unknown> = { ...document };
  for (const field of LEFTOVER_WORLD_WINDOW_FIELDS) merged[field] = window[field];
  return merged as unknown as LeftoverWorldSelectionOverlayV1;
}

/** 🟰️ Two overlays carry the same fields with the same values (`ids` element-wise): a republished equal overlay is the SAME
 * overlay, so the slot keeps its object and no reader re-renders for it (ticket 26/09/23 F3: every hover republished a fresh
 * `ids` array and re-rendered every pane of the document twice per hover transition). */
function leftoverWorldOverlaySameV1(left: LeftoverWorldSelectionOverlayV1 | null | undefined, right: LeftoverWorldSelectionOverlayV1 | null | undefined): boolean {
  if (left === right) return true;
  if (!left || !right) return false;
  const keys = Object.keys(left) as (keyof LeftoverWorldSelectionOverlayV1)[];
  return (
    keys.length === Object.keys(right).length &&
    keys.every((key) => {
      const [a, b] = [left[key], right[key]];
      return key in right && (a === b || (Array.isArray(a) && Array.isArray(b) && a.length === b.length && a.every((id, index) => id === b[index])));
    })
  );
}

/** 🕹️ Host leftover InteractionView overlay — vite-live until guest scene.selectionJson republishes.
 *
 * A `window` publication owns only that pane's window fields; the document slot takes the
 * publication's shared fields and KEEPS its own window fields, so arming Brush in one pane leaves
 * every other pane exactly as it was (ticket 26/09/02/PUZZLE-3D-END-TO-END wave B39) — also when it is the
 * first publication of all: a pane's hover never seeds the document slot, where every sibling pane without
 * an overlay of its own would paint it and keep it (ticket 26/09/23 F3, puzzle3d MainTop). A slot whose
 * value does not change keeps its object, and a publication that changes no slot notifies nobody. */
export function publishLeftoverWorldSelectionV1(overlay: LeftoverWorldSelectionOverlayV1 | null, scope: LeftoverWorldOverlayScopeV1, root?: object): void {
  const store = overlayStore(root, scope.kind === "window" ? worldOverlayProgramV1(scope.windowId, root) : scope.program);
  let changed = false;
  if (scope.kind === "allWindows") {
    changed = store.windows.size > 0;
    store.windows.clear();
  }
  if (scope.kind === "window") {
    if (!overlay) changed = store.windows.delete(scope.windowId);
    else if (!leftoverWorldOverlaySameV1(store.windows.get(scope.windowId), overlay)) {
      store.windows.set(scope.windowId, overlay);
      changed = true;
    }
  }
  const next = !overlay
    ? scope.kind === "window" ? store.document : null
    : scope.kind === "allWindows" ? overlay : leftoverWorldOverlayForWindowFieldsV1(overlay, store.document ?? LEFTOVER_WORLD_NO_WINDOW_FIELDS);
  if (!leftoverWorldOverlaySameV1(store.document, next)) {
    store.document = next;
    changed = true;
  }
  if (changed) for (const listener of store.listeners) listener();
}

/** 🗂️ The document-scoped overlay: the shared selection plus the window fields of the last
 * document-wide publication. Readers that are about the DOCUMENT (the Outliner/Inspection tree, the
 * armed mode-level tool) read this; a pane reads {@link leftoverWorldWindowOverlayV1}. */
export function leftoverWorldSelectionOverlayV1(root?: object, program?: string | null): LeftoverWorldSelectionOverlayV1 | null {
  return overlayStore(root, program).document;
}

/** 🪟️ What ONE pane's record must be overlaid with: the document's shared fields under this pane's
 * own window fields, falling back to the document-wide ones for a pane that has published none. The
 * answer keeps its object while its value holds, so a pane can subscribe to exactly its own overlay. */
export function leftoverWorldWindowOverlayV1(windowId: string | null | undefined, root?: object): LeftoverWorldSelectionOverlayV1 | null {
  const { windows, document: leftoverWorldDocumentOverlay } = overlayStore(root, worldOverlayProgramV1(windowId, root));
  const own = windowId ? windows.get(windowId) : undefined;
  if (!own) return leftoverWorldDocumentOverlay;
  const memo = leftoverWorldWindowOverlayMemo.get(own);
  if (memo?.document === leftoverWorldDocumentOverlay) return memo.merged;
  const next = leftoverWorldOverlayForWindowFieldsV1(leftoverWorldDocumentOverlay ?? own, own);
  const merged = memo && leftoverWorldOverlaySameV1(memo.merged, next) ? memo.merged : next;
  leftoverWorldWindowOverlayMemo.set(own, { document: leftoverWorldDocumentOverlay, merged });
  return merged;
}

/** 🖌️ The pane whose own overlay is armed with a brush, for the host's brush-preview refresh lane —
 * an arm lives in exactly one pane now, so "is anything armed" is a search, not a global read. */
export function leftoverWorldArmedWindowOverlayV1(root?: object, program?: string | null): LeftoverWorldSelectionOverlayV1 | null {
  const id = leftoverWorldArmedWindowIdV1(root, program);
  return id === undefined ? leftoverWorldSelectionOverlayV1(root, program) : leftoverWorldWindowOverlayV1(id, root);
}

/** 🖌️ The first pane with a brush in this program. */
export function leftoverWorldArmedWindowIdV1(root?: object, program?: string | null): string | undefined {
  for (const [windowId, overlay] of overlayStore(root, program).windows) {
    if (leftoverOverlayArmedBrushUtilityV1(overlay.activeUtility)) return windowId;
  }
  return undefined;
}

/**
 * 🧰️ The armed window utility is host session state owned by `SET_ACTIVE_UTILITY_ACTION_ID`, NOT part of
 * the guest's `InteractionView` leftover — so an `interactionSelect`/`interactionHover`/`setCamera`
 * leftover republish, which carries no `activeUtility` at all, must CARRY the armed one forward instead of
 * replacing the overlay with an utility-less one (that dropped the lane back to the guest's `select` and
 * disarmed Brush on the first pointer move after arming it).
 */
export function leftoverOverlayArmedBrushUtilityV1(utility: string | null | undefined): utility is "brush" | "volumeBrush" {
  return utility === "brush" || utility === "volumeBrush";
}

export function leftoverOverlayCarryingUtilityV1(next: LeftoverWorldSelectionOverlayV1, prior: LeftoverWorldSelectionOverlayV1 | null): LeftoverWorldSelectionOverlayV1 {
  const nextUtility = next.activeUtility === undefined ? prior?.activeUtility ?? null : next.activeUtility;
  const activeUtility = nextUtility === "select" && leftoverOverlayArmedBrushUtilityV1(prior?.activeUtility) ? prior?.activeUtility : nextUtility;
  const carried = nextUtility === next.activeUtility && activeUtility === next.activeUtility ? next : { ...next, activeUtility };
  return carried.activeToolId === undefined ? { ...carried, activeToolId: prior?.activeToolId ?? null } : carried;
}

/** 🕹️ Hover leftover may publish empty `ids` while selection stays live — unless the guest marked an explicit clear. */
export function leftoverOverlayCarryingSelectionV1(next: LeftoverWorldSelectionOverlayV1, prior: LeftoverWorldSelectionOverlayV1 | null, selectionCleared = false): LeftoverWorldSelectionOverlayV1 {
  const carried = leftoverOverlayCarryingUtilityV1(next, prior);
  const utility = leftoverOverlayArmedBrushUtilityV1(prior?.activeUtility) && carried.hoveredId && carried.activeUtility === "select"
    ? { ...carried, activeUtility: prior?.activeUtility }
    : carried;
  const cleared = selectionCleared || utility.selectionCleared === true;
  if (cleared) return { ...utility, ids: [], gumballActive: false, gumballAnchorId: null, selectionCleared: true };
  if (utility.ids.length > 0 || !prior?.ids.length) return utility;
  return {
    ...utility,
    ids: prior.ids,
    gumballActive: utility.gumballActive || prior.gumballActive,
    gumballAnchorId: utility.gumballAnchorId ?? prior.gumballAnchorId ?? prior.ids[0] ?? null,
  };
}

/** 📄️ Outliner/Inspection tree keys are the entity id; leftover.ids never use hoveredId. */
export function leftoverTreeItemSelectedV1(itemId: string, leftoverIds: readonly string[] | undefined): boolean {
  if (!leftoverIds?.length) return false;
  return leftoverIds.some((id) => id === itemId || itemId.endsWith(`/${id}`) || itemId.endsWith(`.${id}`));
}

/** 🕹️ True when a leftover wrongly treats hover as selection (empty background pick must not do this). */
export function leftoverSelectIdsMustNameHoverPickV1(selectedIds: readonly string[] | undefined, hoverId: string | null | undefined): boolean {
  return hoverId !== null && hoverId !== undefined && (selectedIds ?? []).includes(hoverId);
}

export function subscribeLeftoverWorldSelectionV1(listener: () => void, root?: object, program?: string | null): () => void {
  const { listeners } = overlayStore(root, program);
  listeners.add(listener);
  return () => listeners.delete(listener);
}

/** 🗺️ Hover-only leftover still overlays — selectedIds empty is the interactionHover leftover shape.
 *
 * 🧹️ `selectionCleared` is the one overlay whose whole content is an ABSENCE: the guest's own
 * retirement of a selection, published either by an emptying pick or by a document change
 * (`interaction_after_document_change_v1`, `🔌️plugin/🦀️.rs`). Without it in this guard a retirement
 * carrying no ids, no hover and no utility answered "nothing to overlay" and
 * {@link mergeWorldSelectionWithLeftoverV1} returned the pane's base record untouched — so the one
 * publication that exists to REMOVE a selection was the one the host could not act on. */
export function leftoverWorldOverlayAppliesV1(leftover: LeftoverWorldSelectionOverlayV1 | null | undefined): boolean {
  return Boolean(leftover && (leftover.ids.length > 0 || leftover.hoveredId || leftover.activeUtility || leftover.activeToolId || leftover.selectionCleared));
}

/** 👆️ Vortex-domain leftover hover id (`objectId:vortexId`) for hoveredVortexFullId. */
export function leftoverHoveredVortexFullIdV1(leftover: Pick<LeftoverWorldSelectionOverlayV1, "hoveredId" | "hoveredDomain"> | null | undefined): string | undefined {
  const id = leftover?.hoveredId;
  if (!id) return undefined;
  if (leftover.hoveredDomain && leftover.hoveredDomain !== "vortex") return undefined;
  return id.includes(":") ? id : undefined;
}

/** 🖌️ Armed leftover brush must not publish an empty interactionHover — that clears the guest hover
 * map and the next SurfaceVisible / refreshUi re-projects preview=0 over the 252–313 byte lane. */
export function leftoverBrushRetainGuestHoverV1(activeUtility: string | null | undefined, leftover: LeftoverWorldSelectionOverlayV1 | null | undefined): string | undefined {
  return leftoverOverlayArmedBrushUtilityV1(activeUtility === undefined ? leftover?.activeUtility : activeUtility) ? leftoverHoveredVortexFullIdV1(leftover) : undefined;
}

/** 🧹️ The overlay ids this pane's CURRENT document can still be covering.
 *
 * The leftover overlay exists to carry a pick for the one window between the dispatch and the
 * guest's own lane answering — so it is a cover over the document the pick was made in, and nothing
 * beyond it. Nothing retires it: it is written only by the pick route and by a utility arm
 * (`publishLeftoverWorldSelectionV1` callers in `🏛️ShellHost/🟦️.tsx`), and an app command that
 * REPLACES the whole document cannot publish one either — a job-routed command answers through
 * `TypedOperationCompletion`, which carries revision, ui scope and history patch and has no leftover
 * `output` field at all. Measured on the generation3d React playground 2026-09-14: after picking
 * `shell@solid` in `Box Shell Preview`, `data-guest-selection-json` was `[]` for every later example
 * — the guest had pruned — while `data-selection-json` still painted `["shell@solid"]`, and the next
 * plain REPLACE click read back `["fuse@solid","shell@solid"]`.
 *
 * The pane owns the answer without asking anyone: it knows which objects it is drawing. An id no
 * instance of this pane offers — neither as its own `id` nor as the coarser `interactionId` the
 * topology declares nor as the mesh it draws — is covering nothing. A pane with NO instances yet has
 * no membership information and keeps every id, the same rule the guest's own topology pruning uses
 * for a domain it has no entry for. A just-picked id is always among them, because the pick landed
 * on that instance's geometry — so the cover the overlay exists for is never the one dropped. */
export function leftoverWorldOverlayIdsInDocumentV1(ids: readonly string[], instances: readonly WorldInstanceRecord[], meshes: readonly WorldMeshRecord[] = []): readonly string[] {
  if (!instances.length || !ids.length) return ids;
  const offered = new Set<string>();
  for (const instance of instances) {
    if (instance.id) offered.add(instance.id);
    if (instance.interactionId) offered.add(instance.interactionId);
    if (instance.meshId) offered.add(instance.meshId);
    for (const granularity of ["vertex", "edge", "face"]) for (const target of world3dAuthoredReferences(instance, meshes, granularity) ?? []) offered.add(target);
  }
  return ids.filter((id) => offered.has(id) || [...offered].some((prefix) => id.startsWith(`${prefix}.`)));
}

/** 🪪️ The rendered instance id an id names — itself, or the instance whose `interactionId` it is. */
export function worldActiveInstanceIdV1(instances: readonly WorldInstanceRecord[], id: string | null | undefined): string | undefined {
  if (!id) return undefined;
  return instances.find((instance) => instance.id === id)?.id ?? instances.find((instance) => instance.interactionId === id)?.id ?? id;
}

function worldIdsCoverInstanceV1(instances: readonly WorldInstanceRecord[], ids: readonly string[], instanceId: string): boolean {
  const interactionId = instances.find((instance) => instance.id === instanceId)?.interactionId;
  return ids.includes(instanceId) || (interactionId != null && ids.includes(interactionId));
}

/** 🧹️ The overlay a pane may still lay over its guest selection lane. The overlay's selection half (`ids`, `selectionCleared`, gumball) is a cover for ONE gap: the dispatch is made and the guest's lane has not answered yet. The moment the lane answers with another id set than it held when the overlay was published, the guest is authoritative again and the cover is retired. Without that a `selectionCleared` overlay (Escape) hid every later selection written by another surface (a Pool row pick) from this pane while the document-level interaction state, and with it every other surface, already had it. Hover and the armed utility stay: they are window state, not selection.
 * @see ../../🏛️ShellHost/🧩️shell-core-state/🟦️.ts */
export function leftoverWorldOverlayCoveringSelectionV1(overlay: LeftoverWorldSelectionOverlayV1 | null, coveredGuestIds: readonly string[], guestIds: readonly string[]): LeftoverWorldSelectionOverlayV1 | null {
  return worldSameIdsV1(coveredGuestIds, guestIds) ? overlay : leftoverWorldOverlayWithoutSelectionV1(overlay);
}

function leftoverWorldOverlayWithoutSelectionV1(overlay: LeftoverWorldSelectionOverlayV1 | null): LeftoverWorldSelectionOverlayV1 | null {
  if (!overlay || (overlay.ids.length === 0 && !overlay.selectionCleared)) return overlay;
  return { ...overlay, ids: [], selectionCleared: false, gumballActive: false, gumballAnchorId: null };
}

/** 🎯️ Where the transform handles sit: the document's own point as soon as it answers for the picked ids, until then the local pose. */
export function worldGumballTargetV1(base: Pick<WorldSelectionRecord, "ids" | "gumballTarget">, picked: readonly string[], local: readonly [number, number, number] | undefined): readonly [number, number, number] | undefined {
  const ids = base.ids ?? [];
  const answered = base.gumballTarget != null && ids.length === picked.length && picked.every((id) => ids.includes(id));
  return answered ? base.gumballTarget : local ?? base.gumballTarget;
}

/** ⏳️ How long a pick may cover a guest lane that does not answer it: a refused pick or a stopped guest. */
export const WORLD_OVERLAY_COVER_TIMEOUT_MS = 5000;

/** 🧷️ One pane's cover bookkeeping: the overlay it covers for, the guest ids it was published over, and whether its
 * selection half has been answered. */
export type WorldOverlayCoverV1 = { readonly overlay: LeftoverWorldSelectionOverlayV1 | null; readonly guestIds: readonly string[]; readonly guestComponentIds: readonly string[] | undefined; readonly retired: boolean };

/** 🔁️ The cover after a render. A new overlay starts a new cover over the guest ids of this moment. Once the lane has held
 * another id set, or the cover `expired`, its selection half stays retired, also when the lane returns to the old ids. */
export function advanceWorldOverlayCoverV1(cover: WorldOverlayCoverV1 | null, overlay: LeftoverWorldSelectionOverlayV1 | null, guestIds: readonly string[], expired = false, guestComponentIds?: readonly string[]): { readonly cover: WorldOverlayCoverV1; readonly covering: LeftoverWorldSelectionOverlayV1 | null } {
  const held = cover && cover.overlay === overlay ? cover : { overlay, guestIds, guestComponentIds, retired: false };
  const retired = held.retired || expired || !worldSameIdsV1(held.guestIds, guestIds) || (held.guestComponentIds !== guestComponentIds && (held.guestComponentIds === undefined || guestComponentIds === undefined || !worldSameIdsV1(held.guestComponentIds, guestComponentIds)));
  const next = retired === held.retired ? held : { ...held, retired };
  return { cover: next, covering: retired ? leftoverWorldOverlayWithoutSelectionV1(overlay) : overlay };
}

/** 🎯️ Keeps guest-confirmed transform targets when the pane is still covering its object selection. */
export function worldCommandSelectionV1<T extends WorldSelectionRecord>(shown: T, guestIds: readonly string[]): T {
  if (worldSameIdsV1(shown.ids ?? [], guestIds)) return shown;
  const componentTargets = shown.gumballActive && (shown.componentTransform?.vertexIds.length || shown.componentTransforms?.some(entry => entry.vertexIds.length)) ? shown.gumballSelectionIds : undefined;
  return { ...shown, ids: [], gumballSelectionIds: componentTargets };
}

function worldSameIdsV1(left: readonly string[], right: readonly string[]): boolean {
  return left.length === right.length && left.every((id, index) => id === right[index]);
}

/** 🗑️ Once the guest has held a picked object and dropped its selection, the stored pick forgets the ids, or the next
 * hover publication would carry them back over the emptied lane. */
export function forgetDroppedWorldPickV1(windowId: string, previousGuestIds: readonly string[], guestIds: readonly string[], root?: object): void {
  const overlay = leftoverWorldWindowOverlayV1(windowId, root);
  if (!overlay || guestIds.length > 0 || !previousGuestIds.some((id) => overlay.ids.includes(id))) return;
  publishLeftoverWorldSelectionV1({ ...overlay, ids: [], gumballActive: false, gumballAnchorId: null }, { kind: "window", windowId }, root);
}

export function mergeWorldSelectionWithLeftoverV1(base: WorldSelectionRecord, leftover: LeftoverWorldSelectionOverlayV1 | null, instances: readonly WorldInstanceRecord[] = [], meshes: readonly WorldMeshRecord[] = []): WorldSelectionRecord {
  if (!leftoverWorldOverlayAppliesV1(leftover) || !leftover) return base;
  const covered = leftoverWorldOverlayIdsInDocumentV1(leftover.ids, instances, meshes);
  if (covered.length !== leftover.ids.length) leftover = { ...leftover, ids: covered, gumballAnchorId: leftover.gumballAnchorId && covered.includes(leftover.gumballAnchorId) ? leftover.gumballAnchorId : covered[0] ?? null };
  if (!leftoverWorldOverlayAppliesV1(leftover)) return base;
  const pose = leftoverWorldGumballPoseV1(leftover, instances);
  if (leftover.selectionCleared) {
    return {
      ...base,
      ids: [],
      componentSelectionIds: [],
      activeObjectId: null,
      componentTransform: undefined,
      componentTransforms: undefined,
      gumballSelectionIds: undefined,
      hoveredId: leftover.hoveredId ?? base.hoveredId,
      gumballActive: false,
      gumballTarget: undefined,
      transformMode: base.transformMode ?? pose.transformMode,
    };
  }
  return {
    ...base,
    ...(leftover.ids.length > 0 ? { ids: leftover.ids, componentSelectionIds: leftover.ids, activeObjectId: worldActiveInstanceIdV1(instances, base.activeObjectId && worldIdsCoverInstanceV1(instances, leftover.ids, base.activeObjectId) ? base.activeObjectId : leftover.ids[0]) } : {}),
    hoveredId: leftover.hoveredId ?? base.hoveredId,
    gumballActive: leftover.gumballActive || Boolean(base.gumballActive),
    gumballTarget: worldGumballTargetV1(base, leftover.ids, pose.gumballTarget),
    transformMode: base.transformMode ?? pose.transformMode,
  };
}

export function mergeWorldInteractionWithLeftoverV1(base: WorldInteractionRecord, leftover: LeftoverWorldSelectionOverlayV1 | null): WorldInteractionRecord {
  const hoveredVortexFullId = leftoverHoveredVortexFullIdV1(leftover);
  const activeUtility = leftover?.activeUtility;
  if (!hoveredVortexFullId && !activeUtility) return base;
  return {
    ...base,
    ...(hoveredVortexFullId ? { hoveredVortexFullId } : {}),
    ...(activeUtility ? { activeUtility } : {}),
  };
}

/** 🔦️ What ONE pane publishes as `data-selection-json` — the state the pane actually PAINTS, after
 * `mergeWorldSelectionWithLeftoverV1` has laid the host's leftover overlay over the guest's own
 * `selectionJson` lane. Until this attribute existed the pane published its geometry, its camera and
 * its interaction record but never its selection: `WorldInteractionRecord` carries neither
 * `selectedIds` nor a hover target (it is the utility/brush record), `data-instances-json` is the
 * guest's geometry cache which deliberately never bakes selection into an instance
 * (`world_instances_geometry_json`), and `data-status-json` is the off-thread COMPUTE status
 * (`{computing,label}`) — so every outside reader of "what is selected in this pane" was reading
 * fields that never held it (ticket 26/09/02/PUZZLE-3D-END-TO-END wave B20 defect 1).
 *
 * 🪟️ Selection is per DOCUMENT and hover is per WINDOW, so `selectedIds` is the same list in every
 * pane of one document while `hoverTarget` is whatever THIS pane resolved; `activeUtility` rides along
 * because it is per window instance too (wave B9). */
export function worldSurfaceSelectionDomV1(selection: WorldSelectionRecord, interaction: WorldInteractionRecord): Record<string, unknown> {
  const hoveredId = selection.hoveredId ?? null;
  return {
    selectedIds: selection.ids ?? [],
    activeObjectId: selection.activeObjectId ?? null,
    targetVolumeIds: selection.targetVolumeIds ?? [],
    referenceSelectedId: selection.referenceSelectedId ?? null,
    hoverTarget: hoveredId ? { domain: hoveredId.includes(":") ? "vortex" : "object", id: hoveredId } : null,
    hoveredVortexFullId: interaction.hoveredVortexFullId ?? null,
    hoveredKindId: selection.hoveredKindId ?? null,
    ...(selection.hoveredIds && { hoveredIds: selection.hoveredIds }),
    ...(selection.hoverSourceWindowId !== undefined && { hoverSourceWindowId: selection.hoverSourceWindowId }),
    gumballActive: Boolean(selection.gumballActive),
    gumballTarget: selection.gumballTarget ?? null,
    transformMode: selection.transformMode ?? null,
    activeUtility: interaction.activeUtility ?? "select",
    showEdges: selection.showEdges ?? null,
    shading: selection.shading ?? null,
    selectionMode: selection.selectionMode ?? selection.granularity ?? null,
    componentIds: selection.componentIds ?? [],
    componentSelectionIds: selection.componentSelectionIds ?? [],
    targets: selection.targets ?? null,
    hoveredComponent: selection.hoveredComponent ?? null,
    gumballConfig: selection.gumballConfig ?? null,
  };
}

/** 🛰️ What the GUEST itself sent on this pane's own selection lane, BEFORE
 * {@link mergeWorldSelectionWithLeftoverV1} lays the host's leftover overlay over it.
 *
 * `data-selection-json` publishes the merged result — the state the pane PAINTS — so a guest that
 * renders from an empty interaction and a guest that renders from the picked one are byte-identical
 * from outside as soon as the host's own leftover overlay carries the ids. That is precisely the
 * divergence the selection-scoped defect family lives in (ticket 26/09/02/PUZZLE-3D-END-TO-END wave
 * B23): on wasm #48 the panes painted `selectedIds:["seed-left-001"]` while the guest's Inspection
 * body rendered the empty-document summary in the same window of time, and no attribute anywhere
 * separated "the guest has the pick" from "the host is painting it for the guest".
 *
 * Kept deliberately minimal — ids, hover, gumball — because its ONE job is to be comparable against
 * `data-selection-json`'s same three fields. */
export function worldSurfaceGuestSelectionDomV1(selectionJson: string | undefined): Record<string, unknown> {
  const guest = parseSelection(selectionJson ?? "{}");
  return {
    selectedIds: guest.ids ?? [],
    activeObjectId: guest.activeObjectId ?? null,
    hoveredId: guest.hoveredId ?? null,
    ...(guest.hoveredIds && { hoveredIds: guest.hoveredIds }),
    ...(guest.hoverSourceWindowId !== undefined && { hoverSourceWindowId: guest.hoverSourceWindowId }),
    gumballActive: Boolean(guest.gumballActive),
  };
}

export function parseInteraction(interactionJson: string | undefined): WorldInteractionRecord {
  if (!interactionJson) return {};
  try {
    return JSON.parse(interactionJson) as WorldInteractionRecord;
  } catch {
    return {};
  }
}

export function parseLod(lodJson: string | undefined): WorldLodRecord {
  if (!lodJson) return {};
  try {
    return JSON.parse(lodJson) as WorldLodRecord;
  } catch {
    return {};
  }
}

type WorldContextMenuTarget = { readonly kind: "vortex" | "object" | "reference"; readonly id: string };

/** 🖱️ Resolves which entity a plain right-click should select-then-open a menu for, by priority: hovered vortex, object component, reference, then object. */
export function resolveWorldContextMenuTarget(interaction: WorldInteractionRecord, selection: WorldSelectionRecord): WorldContextMenuTarget | null {
  if (interaction.hoveredVortexFullId) return { kind: "vortex", id: interaction.hoveredVortexFullId };
  if (selection.hoveredComponent?.objectId) return { kind: "object", id: selection.hoveredComponent.objectId };
  const hoveredId = selection.hoveredId;
  if (hoveredId?.startsWith("reference:")) return { kind: "reference", id: hoveredId.slice("reference:".length) };
  if (hoveredId) return { kind: "object", id: hoveredId };
  return null;
}

/** 🪧️ The `surface` half of one world right-click's {@link PluginContextMenuRequest}: the entity under
 * the pointer as the single `hits` row, and the painted selection as per-domain `selection` groups. The hit
 * target rides THIS request — an editor reads it straight off `ContextMenuSurfaceTarget.hits` — so no
 * separate target-recording dispatch precedes the menu. `contextMenuAt`, the action that used to carry it,
 * no longer exists in any world-3d app (ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM moved the
 * target onto the request); dispatching it anyway only produced an `undeclaredActionDiagnostic` drop on
 * every right-click. */
export function world3dContextMenuSurfaceV1(
  target: WorldContextMenuTarget | null,
  selection: Pick<WorldSelectionRecord, "ids" | "componentIds">,
): { readonly hits: readonly { readonly domain: string; readonly id: string }[]; readonly selection: readonly { readonly domain: string; readonly ids: readonly string[] }[] } {
  const groups: { readonly domain: string; readonly ids: readonly string[] }[] = [];
  if ((selection.ids?.length ?? 0) > 0) groups.push({ domain: "object", ids: [...(selection.ids ?? [])] });
  if ((selection.componentIds?.length ?? 0) > 0) groups.push({ domain: "feature", ids: (selection.componentIds ?? []).map(String) });
  return { hits: target ? [{ domain: target.kind, id: target.id }] : [], selection: groups };
}

/** 🚫️ Instance-mesh picking must be disabled for brush engagements — otherwise a click meant for a vortex marker or a voxel gesture falls through and selects/gumballs the underlying object instead. */
export function worldInstancePickBlocked(activeUtility: string | undefined): boolean {
  return activeUtility === "brush" || activeUtility === "volumeBrush" || activeUtility === "surfaceBrush";
}

/** 🖱️ Whether a plain left press on empty space orbits the camera; `activeUtility` is the window's EXPLICITLY armed utility (`undefined` when none is armed, which is not the `select` fallback other consumers read). A primary capture, a held Shift/Ctrl/Meta merge modifier, an armed utility that owns the left button (`select` marquee, brushes, fill, relocate), a paint-mode press on the model (`paintOnModel`, so one on empty space still orbits) or a live engagement session claim it for a marquee or tool gesture instead (Alt hands an engaged press back to orbit); `transform` leaves it to orbit because its gumball handles take their own presses first. A finger has no second button, so it orbits under `select` too and selects with a tap; `selectMarquee` and `selectLasso` still draw. */
export function world3dLeftPressOrbits(press: { readonly pointerType?: string; readonly shiftKey: boolean; readonly ctrlKey: boolean; readonly metaKey: boolean; readonly altKey?: boolean }, state: { readonly primaryCaptured?: boolean; readonly activeUtility?: string | null; readonly paintMode?: boolean; readonly paintOnModel?: boolean; readonly engagementSessionActive?: boolean }): boolean {
  if (state.primaryCaptured) return false;
  if (press.shiftKey || press.ctrlKey || press.metaKey) return false;
  if (state.paintMode) return state.paintOnModel === false;
  if (state.engagementSessionActive) return press.altKey === true;
  if (press.pointerType === "touch" && state.activeUtility === "select") return true;
  return !(world3dSelectionUtility(state.activeUtility) || state.activeUtility === "fill" || state.activeUtility === "worldRelocate" || worldInstancePickBlocked(state.activeUtility ?? undefined));
}

/** 🌪️ The markers a marquee takes: those that declare themselves a target of the interaction domain (`interactionId`) and whose point `covers`, once each. */
export function world3dMarqueeMarkerTargetsV1(markers: readonly { readonly fullId: string; readonly interactionId?: string; readonly interactionGranularityId?: string; readonly position: readonly [number, number, number] }[], covers: (point: readonly [number, number, number]) => boolean): readonly { readonly granularity: string; readonly id: string }[] {
  const taken = new Map<string, { readonly granularity: string; readonly id: string }>();
  for (const marker of markers) if (marker.interactionId !== undefined && !taken.has(marker.interactionId) && covers(marker.position)) taken.set(marker.interactionId, world3dMarkerInteractionTarget("vortex", marker.fullId, marker));
  return [...taken.values()];
}

/** 👻️ The markers a running marquee would take, painted as selected. */
export function worldMarkersWithMarqueeV1<Marker extends { readonly interactionId?: string; readonly selected?: boolean }>(markers: readonly Marker[], targets: readonly { readonly id: string }[]): readonly Marker[] {
  if (!targets.length) return markers;
  const taken = new Set(targets.map((target) => target.id));
  return markers.map((marker) => (marker.interactionId !== undefined && taken.has(marker.interactionId) ? { ...marker, selected: true } : marker));
}

/** 🔲️ The utility ids that own the left button as a selection drag: `select` and `selectMarquee` draw a rectangle, `selectLasso` a free polygon.
 * @see ../../🛠️ShellHelpers/🪟️window-panes/🪛️utility-bar-options/🟦️.tsx */
export const WORLD3D_SELECTION_UTILITY_METHODS = { select: "rectangle", selectMarquee: "rectangle", selectLasso: "lasso" } as const;

/** 🔲️ Whether `activeUtility` is one of the selection drag utilities. */
export function world3dSelectionUtility(activeUtility: string | null | undefined): activeUtility is keyof typeof WORLD3D_SELECTION_UTILITY_METHODS {
  return activeUtility != null && Object.hasOwn(WORLD3D_SELECTION_UTILITY_METHODS, activeUtility);
}

/** 🪢️ The marquee method a drag uses: the armed selection utility decides, otherwise the method the guest last recorded, otherwise a rectangle. */
export function world3dMarqueeMethod(activeUtility: string | null | undefined, recorded: "rectangle" | "lasso" | undefined): "rectangle" | "lasso" {
  return world3dSelectionUtility(activeUtility) ? WORLD3D_SELECTION_UTILITY_METHODS[activeUtility] : recorded ?? "rectangle";
}

/** 🔲️ Whether a finished marquee owes a selection commit: its merged set differs from the current selection, so a subtractive or invertive marquee that empties the selection commits too, while a marquee that changes nothing stays silent. */
export function world3dMarqueeCommitsMerge(merged: readonly (string | number)[] | null | undefined, current: readonly (string | number)[] | undefined): boolean {
  if (!merged) return false;
  const held = new Set(current ?? []);
  return merged.length !== held.size || merged.some((id) => !held.has(id));
}

/** 🖱️ Whether a left press-and-release moved far enough to be an orbit drag rather than a pick. */
export function world3dLeftReleaseIsDrag(startX: number, startY: number, endX: number, endY: number): boolean {
  return Math.hypot(endX - startX, endY - startY) > 4;
}

/** 🎯️ The instance lane's resolved hover target, retained verbatim for a missed canvas pick.
 * Marker lanes never publish to this lane; target ids remain opaque across every domain. */
export function hoveredInteractionTargetV1(target: InteractionTarget | null | undefined): InteractionTarget | null {
  return target?.id ? target : null;
}

const skipWorldInstanceRaycast = () => null;

/** 🚫️ Restores the native raycast explicitly because R3F ignores undefined props. */
export function worldInstanceMeshRaycast<T>(pickEnabled: boolean, nativeRaycast: T): T | typeof skipWorldInstanceRaycast {
  return pickEnabled ? nativeRaycast : skipWorldInstanceRaycast;
}

/** 🖌️ Whether the surface of an instance answers the pointer: to be picked, or, while no pick is on, to be painted. */
export function worldInstanceSurfaceAnswers(instance: { readonly picked: boolean; readonly painted: boolean; readonly disabled: boolean; readonly provisional: boolean }): boolean {
  return !instance.disabled && !instance.provisional && (instance.picked || instance.painted);
}

/** 🚫️ Walks a GLB/instance root and disables mesh raycasts when pick is blocked. */
export function applyWorldInstanceMeshRaycast(
  root: { readonly traverse: (fn: (object: { readonly isMesh?: boolean; raycast: unknown }) => void) => void },
  pickEnabled: boolean,
  meshRaycast: unknown,
): void {
  const raycast = worldInstanceMeshRaycast(pickEnabled, meshRaycast);
  root.traverse((object) => {
    if (!object.isMesh) return;
    object.raycast = raycast;
  });
}

const WORLD_VORTEX_DEFAULT_RADIUS = 0.36;

/** 🎯 Hit-proxy sphere stays `visible` so Three's raycaster does not skip it; radius is at least the published marker radius. */
export function worldVortexHitProxy(radius?: number): { readonly visible: true; readonly radius: number } {
  const published = radius ?? WORLD_VORTEX_DEFAULT_RADIUS;
  return { visible: true, radius: Math.max(published, WORLD_VORTEX_DEFAULT_RADIUS) };
}

/** 🎯️ Whether a press or click the drawn part received is the part's: not one of a secondary button, and no marker's press target lies on the same ray. A part that takes neither leaves the event to travel on to that marker. */
export function world3dPressIsForPartV1(event: { readonly button?: number; readonly ctrlKey?: boolean; readonly nativeEvent?: object; readonly intersections?: readonly { readonly object?: { readonly userData?: Record<string, unknown> } }[] }): boolean {
  return pointerPressButtonV1({ button: event.button ?? (event.nativeEvent as { readonly button?: number } | undefined)?.button, ctrlKey: event.ctrlKey }) <= 0 && !event.intersections?.some((hit) => hit.object?.userData?.world3dMarkerPress === true);
}

/** 🌪️ Pointer releases a connection-point marker answered: the host's padded instance pick must not replace that selection. */
export const world3dMarkerReleases = new WeakSet<Event>();

/** 🖱️ In brush mode or vertex selection mode, pointer-down on a vortex selects immediately; otherwise a click selects and a drag starts connect. */
export function resolveVortexPointerDownIntent(brushMode: boolean, selectionMode?: string): "select" | "click-or-drag" {
  return brushMode || selectionMode === "vertex" ? "select" : "click-or-drag";
}

export function parseEngagementPreview(engagementPreviewJson: string | undefined): readonly WorldEngagementPreviewItem[] {
  return parseJsonArray<WorldEngagementPreviewItem>(engagementPreviewJson);
}
//#endregion WorldSceneParsing

//#region CatalogueDrop
export function clientPointOverHost(clientX: number, clientY: number, hostRect: DOMRect): boolean {
  return clientX >= hostRect.left && clientX <= hostRect.right && clientY >= hostRect.top && clientY <= hostRect.bottom;
}
//#endregion CatalogueDrop

//#region 🎯️WorldInteractionDomain
/** 🎯️ Granularity a plain world instance hit reports when the scene declares no
 * `domainGranularityId` — matches the node graph's own port granularity, which is what an
 * instance standing for one output channel resolves to. */
export const WORLD3D_DEFAULT_INTERACTION_GRANULARITY = "handle";

/** ✨ Alt+right-click opens suggestions only when a vortex marker is already hovered. */
export function world3dSuggestionsGestureArmed(altKey: boolean, hoveredVortexFullId: string | null | undefined): boolean {
  return Boolean(altKey && hoveredVortexFullId);
}

/** ✨ Playwright/macOS often omit `event.altKey` on reconstructed pointer events — track the key. */
export function world3dSuggestionsAltHeld(eventAltKey: boolean, altHeld: boolean): boolean {
  return Boolean(eventAltKey || altHeld);
}

/** ✨ Guest `interactionHover` may stay null after a spawn-admit miss — keep the local marker hover for Alt+right-click. */
export function world3dRetainLocalVortexHover(local: string | null | undefined, guest: string | null | undefined): string | null {
  return guest || local || null;
}

/** ✨ Alt+right-click is the suggestions gesture — consume contextmenu so workspace chrome cannot steal it. */
export function world3dSuggestionsGestureConsumesContextMenu(altKey: boolean): boolean {
  return altKey;
}

/** ✨ Chrome overlays steal bubbling button=2 before orbit's canvas listener — window capture over the host is the route. */
export function world3dSuggestionsRightDownRoutesOnWindowCapture(button: number, overHost: boolean): boolean {
  return button === 2 && overHost;
}

export type World3dSuggestionsRightDownRoute = {
  readonly host: () => HTMLElement | null;
  readonly handle: (event: PointerEvent) => boolean;
};
const world3dSuggestionsRightDownRoutes = new Set<World3dSuggestionsRightDownRoute>();

function world3dSuggestionsEventOverHost(node: HTMLElement | null, clientX: number, clientY: number): boolean {
  if (!node) return false;
  const rects = [node.getBoundingClientRect(), ...Array.from(node.querySelectorAll("canvas")).map((canvas) => canvas.getBoundingClientRect())];
  return rects.some((rect) => rect.width > 1 && rect.height > 1 && clientPointOverHost(clientX, clientY, rect));
}

function world3dSuggestionsDispatchWindowRightDown(event: PointerEvent): void {
  if (event.button !== 2) return;
  for (const route of world3dSuggestionsRightDownRoutes) {
    const overHost = world3dSuggestionsEventOverHost(route.host(), event.clientX, event.clientY);
    if (!world3dSuggestionsRightDownRoutesOnWindowCapture(event.button, overHost)) continue;
    if (route.handle(event) !== false) continue;
    event.preventDefault();
    event.stopPropagation();
    return;
  }
}

// 🧭️ `globalThis.` because this file imports React's synthetic `MouseEvent`/`DragEvent` for JSX props,
// which shadow the globals — and a real `window.addEventListener` listener is handed the DOM event.
function world3dSuggestionsDispatchWindowContextMenu(event: globalThis.MouseEvent): void {
  for (const route of world3dSuggestionsRightDownRoutes) {
    if (!world3dSuggestionsEventOverHost(route.host(), event.clientX, event.clientY)) continue;
    const asPointer = event as unknown as PointerEvent;
    if (route.handle(asPointer) !== false) continue;
    event.preventDefault();
    event.stopPropagation();
    return;
  }
}

/** 🧭️ Routes the window's right press and context menu to `route` until the returned release is called; the window listeners exist only while a route does. */
export function registerWorld3dSuggestionsRoute(route: World3dSuggestionsRightDownRoute): () => void {
  if (world3dSuggestionsRightDownRoutes.size === 0 && typeof window !== "undefined") {
    window.addEventListener("pointerdown", world3dSuggestionsDispatchWindowRightDown, true);
    window.addEventListener("contextmenu", world3dSuggestionsDispatchWindowContextMenu, true);
  }
  world3dSuggestionsRightDownRoutes.add(route);
  return () => {
    world3dSuggestionsRightDownRoutes.delete(route);
    if (world3dSuggestionsRightDownRoutes.size > 0 || typeof window === "undefined") return;
    window.removeEventListener("pointerdown", world3dSuggestionsDispatchWindowRightDown, true);
    window.removeEventListener("contextmenu", world3dSuggestionsDispatchWindowContextMenu, true);
  };
}

/** 🖱️ Mirrors `nodeGraphSelectionActionArgs` for a world window bound to a framework interaction
 * domain — `merge` is passed through as already resolved at the call site (marquee/click modifier
 * state), not recomputed here. */

/** 🖱️ Instance picks join a scene interaction domain only when the instance names a topology id. */
export function world3dInstancePickUsesInteractionDomain(record: { readonly interactionId?: string } | undefined): boolean {
  return typeof record?.interactionId === "string" && record.interactionId.length > 0;
}

/** 🎯️ Resolves rendered instance ids onto the interaction targets they stand for, deduplicated and
 * order-preserving — several instances can share one target (procedural3d renders one instance per
 * geometry item of a channel, all of which resolve to that channel's port). */
export function interactionTargetsForInstances(instances: readonly WorldInstanceRecord[], ids: readonly string[]): readonly string[] {
  const seen = new Set<string>();
  const targets: string[] = [];
  for (const id of ids) {
    const target = instances.find((entry) => entry.id === id)?.interactionId ?? id;
    if (seen.has(target)) continue;
    seen.add(target);
    targets.push(target);
  }
  return targets;
}

/** 🎯️ The `{ granularity, id }` interaction target one rendered instance stands for — the record's own
 * `interactionGranularityId`/`interactionId` win, else the scene's default granularity and the id itself. */
export function world3dInstanceInteractionTarget(instances: readonly WorldInstanceRecord[], id: string, defaultGranularity: string): InteractionTarget {
  const record = instances.find((entry) => entry.id === id);
  return { granularity: record?.interactionGranularityId ?? defaultGranularity, id: record?.interactionId ?? id };
}

const WORLD_HOVER_TARGET_BYTE_LIMIT = 256;
const WORLD_HOVER_PAYLOAD_BYTE_LIMIT = 4096;
const WORLD_HOVER_TARGET_LIST_LIMIT = 1024;
const WORLD_HOVER_ENCODER = new TextEncoder();
const WORLD_HOVER_TARGETS_JSON = new WeakMap<WorldInstanceRecord, string | undefined>();

function worldHoverTargetsJson(targets: WorldInstanceRecord["hoverTargets"]): string | undefined {
  if (!Array.isArray(targets) || targets.length === 0 || targets.length > WORLD_HOVER_TARGET_LIST_LIMIT) return undefined;
  const encoded = new Set<string>();
  let bytes = 2;
  for (const target of targets) {
    const granularity = target?.granularity;
    const id = target?.id;
    if (!validWorldHoverIdentifier(granularity) || !validWorldHoverIdentifier(id)) return undefined;
    const entry = JSON.stringify({ granularity, id });
    if (encoded.has(entry)) continue;
    bytes += WORLD_HOVER_ENCODER.encode(entry).length + Number(encoded.size > 0);
    if (bytes > WORLD_HOVER_PAYLOAD_BYTE_LIMIT) return undefined;
    encoded.add(entry);
  }
  return `[${[...encoded].join(",")}]`;
}

function validWorldHoverIdentifier(value: unknown): value is string {
  return typeof value === "string" && value.length > 0 && value.length <= WORLD_HOVER_TARGET_BYTE_LIMIT
    && WORLD_HOVER_ENCODER.encode(value).length <= WORLD_HOVER_TARGET_BYTE_LIMIT;
}

/** 🎯️ Encodes a retained instance's authored hover aliases within the interaction wire limits. */
export function world3dInstanceHoverTargetsJson(instance: WorldInstanceRecord | undefined): string | undefined {
  if (!instance?.hoverTargets) return undefined;
  if (!WORLD_HOVER_TARGETS_JSON.has(instance)) {
    WORLD_HOVER_TARGETS_JSON.set(instance, worldHoverTargetsJson(instance.hoverTargets));
  }
  return WORLD_HOVER_TARGETS_JSON.get(instance);
}

/** 🖌️ Indexes instances sharing one authored pointer publication. */
export function world3dInstanceHoverGroups(instances: readonly WorldInstanceRecord[]): ReadonlyMap<string, ReadonlySet<string>> {
  const byTargets = new Map<string, Set<string>>();
  const byInstance = new Map<string, ReadonlySet<string>>();
  for (const instance of instances) {
    const targets = world3dInstanceHoverTargetsJson(instance);
    if (targets === undefined) continue;
    let group = byTargets.get(targets);
    if (!group) byTargets.set(targets, group = new Set());
    group.add(instance.id);
    byInstance.set(instance.id, group);
  }
  return byInstance;
}

/** 🎯️ Every rendered instance id resolved onto its interaction target, deduplicated and order-preserving,
 * each under its OWN granularity — the marquee's shape of {@link interactionTargetsForInstances}. */
export function world3dInstanceInteractionTargets(instances: readonly WorldInstanceRecord[], ids: readonly string[], defaultGranularity: string): readonly { readonly granularity: string; readonly id: string }[] {
  const seen = new Set<string>();
  const targets: { readonly granularity: string; readonly id: string }[] = [];
  for (const id of ids) {
    const target = world3dInstanceInteractionTarget(instances, id, defaultGranularity);
    const key = `${target.granularity}\u0000${target.id}`;
    if (seen.has(key)) continue;
    seen.add(key);
    targets.push(target);
  }
  return targets;
}

/** 🫥️ Depth, as a share of the hit distance, a surface may lie in front of a vertex or edge it still touches. */
export const WORLD3D_COMPONENT_OCCLUSION_SLACK = 0.02;

/** 🧱️ Whether a solid surface under the pointer hides the vertex or edge hit at `distance`, so a click never takes what the eye does not see. */
export function world3dComponentOccluded(intersections: readonly { readonly distance: number; readonly object: { readonly userData?: Record<string, unknown> } }[], distance: number): boolean {
  return intersections.some((hit) => hit.object.userData?.world3dSolid === true && hit.distance < distance * (1 - WORLD3D_COMPONENT_OCCLUSION_SLACK));
}

/** 📏️ The world length `pixels` screen pixels cover at `distance` from the camera, for a canvas `height` pixels tall: the raycast
 * thresholds of points and lines, so a vertex or edge is picked from the same screen distance at every zoom.
 * @see ../🎯️tool-pick/🟦️.ts */
export function world3dPickThresholdWorld(pixels: number, camera: { readonly isOrthographicCamera?: boolean; readonly fov?: number; readonly top?: number; readonly bottom?: number; readonly zoom?: number }, distance: number, height: number): number {
  const visible = camera.isOrthographicCamera ? (camera.top ?? 0) - (camera.bottom ?? 0) : 2 * distance * Math.tan(((camera.fov ?? 45) * Math.PI) / 360);
  return (pixels * visible) / (camera.zoom || 1) / Math.max(height, 1);
}

/** 🎯️ Resolves a line-segment raycast through the displayed mesh's edge identifiers. */
export function world3dLinePick(
  edgeIds: ArrayLike<number> | undefined,
  vertexIndex: number | undefined,
  edges: boolean,
  whole: boolean,
): { readonly mode: "edge"; readonly id: number } | { readonly mode: "object" } | undefined {
  if (edges && vertexIndex !== undefined && Number.isInteger(vertexIndex) && vertexIndex >= 0) {
    const id = edgeIds?.[Math.floor(vertexIndex / 2)];
    if (id !== undefined && Number.isInteger(id) && id >= 0) return { mode: "edge", id };
  }
  return whole ? { mode: "object" } : undefined;
}

/** 🎯️ The interaction target of one mesh COMPONENT (face/edge/vertex) of a rendered instance under a
 * domain: `<objectInteractionId>.<granularity>.<componentId>`, the object's own target id extended by the
 * component address (the lowpoly "mesh" domain's `lowpoly-document.<objectId>.<granularity>.<id>` rows). */
export function world3dComponentInteractionTarget(instances: readonly WorldInstanceRecord[], meshes: readonly WorldMeshRecord[], objectId: string, granularity: string, componentId: number): { readonly granularity: string; readonly id: string } | undefined {
  const record = instances.find((entry) => entry.id === objectId) ?? instances.find((entry) => entry.interactionId === objectId);
  if (record?.componentPickable === false) return undefined;
  const id = `${record?.interactionId ?? objectId}.${granularity}.${componentId}`;
  const source = record?.componentSource;
  if (!source) {
    const authored = world3dAuthoredReferences(record, meshes, granularity);
    if (!authored) return { granularity, id };
    const target = authored[componentId];
    return target && authored.indexOf(target) === authored.lastIndexOf(target) ? { granularity, id: target } : undefined;
  }
  if (!Number.isInteger(componentId) || componentId < 0 || !["vertex", "edge", "face"].includes(granularity) || !/^[0-9a-f]{64}$/.test(source.handle) || !/^[0-9a-f]{64}$/.test(source.revision)) return undefined;
  const references = meshes.find(mesh => mesh.id === record?.meshId)?.data?.componentReferences?.[granularity];
  const label = references?.[componentId];
  if (!label || !/^[1-9][0-9]{0,19}$/.test(label) || BigInt(label) > 18446744073709551615n || references!.filter(value => value === label).length !== 1) return undefined;
  return { granularity, id: `${id}~${source.handle}~${label}~${source.revision}` };
}

/** 🎨️ Resolves selected component targets against their own instance and authored identity. */
export function world3dSelectedComponentIdsByInstanceV1(instances: readonly WorldInstanceRecord[], meshes: readonly WorldMeshRecord[], mode: string, selection: Pick<WorldSelectionRecord, "ids" | "gumballSelectionIds" | "componentSelectionIds">): Map<string, Set<number>> {
  const byInstance = new Map<string, Set<number>>();
  const byTarget = new Map(instances.map(instance => [instance.interactionId ?? instance.id, instance]));
  const meshById = new Map(meshes.map(mesh => [mesh.id, mesh]));
  for (const target of new Set(selection.componentSelectionIds ?? [...(selection.ids ?? []), ...(selection.gumballSelectionIds ?? [])])) {
    const address = /^(.+)\.(vertex|edge|face)\.(0|[1-9][0-9]*)(?=~|$)/.exec(target);
    if (!address || address[2] !== mode) continue;
    const instance = byTarget.get(address[1]!);
    const group = Number(address[3]);
    if (!instance || !Number.isSafeInteger(group)) continue;
    const mesh = meshById.get(instance.meshId ?? instance.id);
    if (!mesh || world3dComponentInteractionTarget([instance], [mesh], instance.id, address[2]!, group)?.id !== target) continue;
    let groups = byInstance.get(instance.id);
    if (!groups) byInstance.set(instance.id, groups = new Set());
    groups.add(group);
  }
  return byInstance;
}

/** 🏷️ The component labels an instance's mesh authors at one granularity; they are the targets themselves. Absent for positional and analytic components. */
export function world3dAuthoredReferences(instance: WorldInstanceRecord | undefined, meshes: readonly WorldMeshRecord[], granularity: string): readonly string[] | undefined {
  if (!instance || instance.componentSource || !["vertex", "edge", "face"].includes(granularity)) return undefined;
  return meshes.find(mesh => mesh.id === (instance.meshId ?? instance.id))?.data?.componentReferences?.[granularity];
}

/** 🧩️ One component of one instance, named by its authored target. */
export type World3dAuthoredComponent = { readonly objectId: string; readonly id: number; readonly target: string };

/** 🗺️ Every authored target that names exactly one pickable component of the scene. */
export function world3dAuthoredComponents(instances: readonly WorldInstanceRecord[], meshes: readonly WorldMeshRecord[], granularity: string): ReadonlyMap<string, World3dAuthoredComponent> {
  const components = new Map<string, World3dAuthoredComponent>();
  const ambiguous = new Set<string>();
  for (const instance of instances) {
    if (instance.componentPickable === false) continue;
    world3dAuthoredReferences(instance, meshes, granularity)?.forEach((target, id) => {
      if (components.has(target)) ambiguous.add(target);
      else components.set(target, { objectId: instance.id, id, target });
    });
  }
  for (const target of ambiguous) components.delete(target);
  return components;
}

/** 🧩️ Projects selected interaction targets into the component indices used for drawing and dragging. */
export function world3dSelectionForDeclaredGranularity(
  selection: WorldSelectionRecord,
  granularity: string,
  instances: readonly WorldInstanceRecord[],
  meshes: readonly WorldMeshRecord[],
): WorldSelectionRecord {
  if (granularity !== "face" && granularity !== "edge" && granularity !== "vertex") return selection;
  const authored = world3dAuthoredComponents(instances, meshes, granularity);
  const component = (id: string) => {
    const named = authored.get(id);
    if (named) return { objectId: named.objectId, mode: granularity, id: named.id };
    const plain = id.split("~", 1)[0] ?? id;
    const end = plain.lastIndexOf(".");
    const stem = plain.slice(0, end);
    const suffix = `.${granularity}`;
    const rawIndex = plain.slice(end + 1);
    if (end < 0 || !stem.endsWith(suffix) || !/^(?:0|[1-9][0-9]*)$/u.test(rawIndex)) return;
    const key = stem.slice(0, -suffix.length), index = Number(rawIndex);
    if (!Number.isSafeInteger(index)) return;
    const instance = instances.find(row => (row.interactionId ?? row.id) === key);
    if (instance && world3dComponentInteractionTarget(instances, meshes, instance.id, granularity, index)?.id === id) {
      return { objectId: instance.id, mode: granularity, id: index };
    }
  };
  const authoredSelected = (selection.ids ?? []).some(id => authored.has(id));
  const hovered = selection.hoveredId ? component(selection.hoveredId) : undefined;
  if (selection.targets && !authoredSelected) return hovered && authored.has(selection.hoveredId ?? "") ? { ...selection, hoveredComponent: hovered } : selection;
  const selected = (selection.ids ?? []).flatMap(id => component(id) ?? []);
  const objectId = selected[0]?.objectId;
  return {
    ...selection,
    selectionMode: granularity,
    targets: selection.targets ?? { [granularity]: true, exclusive: true },
    activeObjectId: objectId ?? null,
    componentIds: selected.filter(item => item.objectId === objectId).map(item => item.id),
    hoveredComponent: hovered ?? (selection.hoveredIds ?? []).map(component).find(value => value !== undefined),
  };
}

/** 🧿️ The pickable non-instance layers of a `World3dScene`, each named after the scene field it is
 * parsed from (`vorticesJson`, `attractionsJson`, `targetVolumesJson`, `referencesJson`). */
export type World3dMarkerLayer = "vortex" | "attraction" | "targetVolume" | "reference";

/** 🧿️ Granularity a marker hit reports when its scene record declares no `interactionGranularityId`
 * — the layer's own name, the same way {@link WORLD3D_DEFAULT_INTERACTION_GRANULARITY} names the
 * instance layer's default. Keeps the host free of any per-app granularity vocabulary: an app that
 * calls its marker rows something else overrides it per record from the scene JSON. */
export const WORLD3D_DEFAULT_MARKER_GRANULARITY: Readonly<Record<World3dMarkerLayer, string>> = {
  vortex: "vortex",
  attraction: "attraction",
  targetVolume: "targetVolume",
  reference: "reference",
};

/** 🧿️ Resolves the `{ granularity, id }` interaction target one marker hit stands for — the record's
 * own scene-JSON fields win, else the record's own id at its layer's default granularity. */
export function world3dMarkerInteractionTarget(layer: World3dMarkerLayer, id: string, record?: World3dMarkerInteractionFields): { readonly granularity: string; readonly id: string } {
  return { granularity: record?.interactionGranularityId ?? WORLD3D_DEFAULT_MARKER_GRANULARITY[layer], id: record?.interactionId ?? id };
}
//#endregion 🎯️WorldInteractionDomain
//#endregion 🔖️World3dHost

/** ⌨️ Whether a key chord is the keyboard route to the suggestions menu: the context-menu key or Shift+F10. */
export { editorMenuKey as world3dSuggestionsKeyChord } from "../../⌨️editor-input/menu.ts";

/** 👆️ The hold that asks a marker for suggestions; one value with the Rust `WORLD3D_SUGGESTIONS_HOLD_MS`, both checked against `🌪️vortex-suggestions.json`. */
export const WORLD3D_SUGGESTIONS_LONG_PRESS_V1 = { holdMs: 500, slopPx: 10 } as const;

/** 🗣️ Labels of the touch and keyboard routes to suggestions, authored in both languages. */
export const WORLD3D_SUGGESTIONS_LABELS_V1 = {
  hint: { en: "Suggestions for a marker: long-press it, or focus it and press the context menu key or Shift+F10.", de: "Vorschläge zu einer Markierung: lange drücken, oder fokussieren und die Kontextmenü-Taste oder Umschalt+F10 drücken." },
  noTarget: { en: "No marker is focused, so there are no suggestions.", de: "Keine Markierung ist fokussiert, daher gibt es keine Vorschläge." },
} as const;

/** 🎯️ The vortex a touch or keyboard suggestions gesture applies to: the hovered or locally retained marker, or `null` when none is under focus. */
export function world3dSuggestionsGestureTarget(hoveredVortexFullId: string | null | undefined): string | null {
  return hoveredVortexFullId || null;
}

/** ⏱️ Longest gap between a pointer-up and the click the browser derives from it. */
export const WORLD3D_CLICK_AFTER_RELEASE_MS = 50;

/** 🪞️ Whether a mesh click is the second selection of the very instance the padded pick on the preceding pointer-up already selected; a different instance or a later click is a genuine, separate selection. */
export function world3dClickRepeatsPaddedPick(pick: { readonly id: string; readonly timeStamp: number } | null, id: string, clickTimeStamp: number): boolean {
  return pick !== null && pick.id === id && world3dMissedClickBelongsToPickRelease(pick.timeStamp, clickTimeStamp);
}

/** 🎯️ Whether an `onPointerMissed` click is the one that follows the very pointer-up whose padded pick already selected; any later click is a genuine, separate click. */
export function world3dMissedClickBelongsToPickRelease(pickReleaseTimeStamp: number | null, clickTimeStamp: number): boolean {
  return pickReleaseTimeStamp !== null && clickTimeStamp >= pickReleaseTimeStamp && clickTimeStamp - pickReleaseTimeStamp <= WORLD3D_CLICK_AFTER_RELEASE_MS;
}
