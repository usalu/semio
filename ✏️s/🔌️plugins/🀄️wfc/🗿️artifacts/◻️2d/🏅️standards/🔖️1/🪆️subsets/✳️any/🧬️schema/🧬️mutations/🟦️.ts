import {binary64,binary64Value,type Binary64} from "@semio-tech/framework/value/ieee754";
import {createHash} from "node:crypto";
import {isDeepStrictEqual} from "node:util";
import {wfc2dMediaEqual,wfc2dSolverRefusal} from "../📸️snapshot/🟦️.ts";
// 🧬️ WFC 2D mutations — the TypeScript twin of `🦀️.rs` and its seventeen triad leaves, ported branch
// by branch from the Rust diff builders (never generated). This is the SECOND implementation the
// cross-language fixture oracle replays every committed quintet through: it must produce the same
// sparse delta, the same diagnostics and the same inverse as Rust, from the same JSON.

import { applyWfc2dDiff, edgePatch, emptyWfc2dDiff, rulePatch, slotPatch, tilePatch, wfc2dRows, type Wfc2dDiff } from "../🔺️diff/🟦️.ts";
import { type Wfc2dRule, type Wfc2dSlot, type Wfc2dSlotEdge, type Wfc2dSnapshot, type Wfc2dSolver, type Wfc2dTile, type Wfc2dTileMedia } from "../📸️snapshot/🟦️.ts";

/** 🏷️ Every kind, in the Rust enum's declaration order — the binary tag order too. */
export const WFC_2D_MUTATION_KINDS = [
  "change-seed",
  "create-slot",
  "delete-slot",
  "move-slot",
  "resize-slot",
  "connect-slots",
  "disconnect-slots",
  "pin-slot",
  "unpin-slot",
  "create-tile",
  "delete-tile",
  "change-tile-weight",
  "change-tile-media",
  "create-rule",
  "delete-rule",
  "drag-slots",
  "set-slot-positions",
  "change-tile-label",
  "change-rule",
  "change-edge-relation",
  "change-solver",
  "restrict-slot",
  "set-slot-pins",
  "replace-content",
  "set-slot-restrictions",
] as const;

/** 🧬️ Externally tagged, exactly as the Rust enum encodes: one variant key per object. */
export type Wfc2dMutation =
  | { readonly ChangeSolver: { readonly solver: Wfc2dSolver } }
  | { readonly ChangeSeed: { readonly seed: bigint } }
  | { readonly CreateSlot: { readonly slot: Wfc2dSlot } }
  | { readonly DeleteSlot: { readonly id: string } }
  | { readonly MoveSlot: { readonly id: string; readonly x: Binary64; readonly y: Binary64 } }
  | { readonly ResizeSlot: { readonly id: string; readonly width: Binary64; readonly height: Binary64 } }
  | { readonly ConnectSlots: { readonly edge: Wfc2dSlotEdge } }
  | { readonly DisconnectSlots: { readonly id: string } }
  | { readonly PinSlot: { readonly id: string; readonly tileId: string } }
  | { readonly UnpinSlot: { readonly id: string } }
  | { readonly CreateTile: { readonly tile: Wfc2dTile } }
  | { readonly DeleteTile: { readonly id: string } }
  | { readonly ChangeTileWeight: { readonly tileId: string; readonly weight: Binary64 } }
  | { readonly ChangeTileMedia: { readonly tileId: string; readonly media: Wfc2dTileMedia } }
  | { readonly CreateRule: { readonly rule: Wfc2dRule } }
  | { readonly DeleteRule: { readonly id: string } }
  | { readonly DragSlots: { readonly targets: readonly string[]; readonly dx: Binary64; readonly dy: Binary64 } }
  | { readonly SetSlotPositions: { readonly positions: readonly Wfc2dSlotPosition[] } }
  | { readonly ChangeTileLabel: { readonly tileId: string; readonly label?: string } }
  | { readonly ChangeRule: { readonly id: string; readonly tileAId: string; readonly tileBId: string; readonly relation?: string; readonly allowed: boolean } }
  | { readonly ChangeEdgeRelation: { readonly id: string; readonly relation: string } }
  | { readonly RestrictSlot: { readonly id: string; readonly tileIds: readonly string[] } }
  | { readonly SetSlotPins: { readonly layout: string; readonly pins: string } }
  | { readonly ReplaceContent: { readonly content: Wfc2dContent } }
  | { readonly SetSlotRestrictions: { readonly layout: string; readonly tileSets: string; readonly slots: string } };

/** 📦️ Everything a document holds besides its schema, every list in ascending id order. */
export type Wfc2dContent = Pick<Wfc2dSnapshot, "seed" | "solver" | "slots" | "edges" | "tiles" | "rules">;

/** 📸️ The content `base` holds. */
export function wfc2dContent(base: Wfc2dSnapshot): Wfc2dContent {
  return { seed: base.seed, solver: base.solver, slots: base.slots, edges: base.edges, tiles: base.tiles, rules: base.rules };
}

/** 🚧️ Whether replacement content breaks an invariant of the document. */
function contentBroken(content: Wfc2dContent): boolean {
  const ascending = (rows: readonly { readonly id: string }[]) => rows.every((row, index) => index === 0 || rows[index - 1]!.id < row.id);
  if (wfc2dSolverRefusal(content.solver) !== null || ![content.slots, content.edges, content.tiles, content.rules].every(ascending)) return true;
  const tiles = new Set(content.tiles.map((tile) => tile.id));
  const slots = new Set(content.slots.map((slot) => slot.id));
  const slotBroken = (slot: Wfc2dSlot) => {
    const allowed = slot.allowedTileIds ?? [];
    const named = slot.pinnedTileId === undefined ? allowed : [...allowed, slot.pinnedTileId];
    return !(binary64Value(slot.width) > 0 && binary64Value(slot.height) > 0) || !named.every((id) => tiles.has(id)) || !allowed.every((id, index) => index === 0 || allowed[index - 1]! < id);
  };
  return (
    content.tiles.length > UNPIN ||
    content.tiles.some((tile) => !(binary64Value(tile.weight) >= 0)) ||
    content.slots.some(slotBroken) ||
    content.edges.some((edge) => edge.relation.length === 0 || !slots.has(edge.fromSlotId) || !slots.has(edge.toSlotId)) ||
    content.rules.some((rule) => !tiles.has(rule.tileAId) || !tiles.has(rule.tileBId))
  );
}

/** 🤚️ The word of a slot whose pin stays. */
const KEEP_PIN = 0xffff;
/** 📍️ The word of a slot that loses its pin. */
const UNPIN = 0xfffe;

/** 🪪️ SHA-256 over the length-prefixed slot ids, four 0xFF bytes and the length-prefixed tile ids. */
export function slotLayoutDigest(base: Wfc2dSnapshot): string {
  const hash = createHash("sha256");
  const list = (rows: readonly { readonly id: string }[]) =>
    rows.forEach(({ id }) => {
      const length = Buffer.alloc(4);
      length.writeUInt32LE(Buffer.byteLength(id));
      hash.update(length).update(id);
    });
  list(base.slots);
  hash.update(Buffer.alloc(4, 0xff));
  list(base.tiles);
  return hash.digest("hex");
}

/** 🗜️ One little-endian 16-bit word per slot, or nothing when the length is wrong. */
function slotWords(base: Wfc2dSnapshot, pins: string): number[] | undefined {
  const bytes = Buffer.from(pins, "base64");
  return bytes.length === base.slots.length * 2 ? base.slots.map((_, index) => bytes.readUInt16LE(index * 2)) : undefined;
}

/** 🤚️ The word of a slot whose restriction stays. */
const KEEP_RESTRICTION = 0xffff;
/** 🍃️ The most slot changes a multi-slot edit writes as single-slot operations. */
const SLOT_EDIT_LEAVES = 16;

/** 🔢️ The little-endian 16-bit words of a packed string. */
function packedWords(packed: string): number[] {
  const bytes = Buffer.from(packed, "base64");
  return Array.from({ length: bytes.length >> 1 }, (_, index) => bytes.readUInt16LE(index * 2));
}

/** 🗜️ The packed form of 16-bit words. */
function packWords(words: readonly number[]): string {
  const bytes = Buffer.alloc(words.length * 2);
  words.forEach((word, index) => bytes.writeUInt16LE(word, index * 2));
  return bytes.toString("base64");
}

/** 🔓️ The canonical tile id sets of their packed form, or nothing when a set is cut short or names an unknown tile. */
function tileSetsOf(base: Wfc2dSnapshot, packed: string): (readonly string[])[] | undefined {
  const words = packedWords(packed);
  const sets: (readonly string[])[] = [];
  for (let at = 0; at < words.length; at += 1 + words[at]!) {
    const set = words.slice(at + 1, at + 1 + words[at]!);
    if (set.length !== words[at] || set.some((word) => word >= base.tiles.length)) return undefined;
    sets.push(canonicalTileIds(set.map((word) => base.tiles[word]!.id)));
  }
  return sets;
}

/** 🧾️ The prior restrictions of the slots `held` accepts, as one operation. */
function restoringRestrictions(base: Wfc2dSnapshot, held: (slot: Wfc2dSlot, index: number) => boolean): Wfc2dMutation[] {
  const palette: string[] = [];
  const words = base.slots.map((slot, index) => {
    if (!held(slot, index)) return KEEP_RESTRICTION;
    const key = JSON.stringify(slot.allowedTileIds ?? []);
    const known = palette.indexOf(key);
    return known === -1 ? palette.push(key) - 1 : known;
  });
  const sets = palette.flatMap((key) => {
    const ids = JSON.parse(key) as string[];
    return [ids.length, ...ids.map((id) => base.tiles.findIndex((tile) => tile.id === id))];
  });
  return palette.length === 0 ? [] : [{ SetSlotRestrictions: { layout: slotLayoutDigest(base), tileSets: packWords(sets), slots: packWords(words) } }];
}

/** 🧮️ The canonical form of an allowed tile list: ascending and unique. */
export function canonicalTileIds(tileIds: readonly string[]): readonly string[] {
  return [...new Set(tileIds)].sort();
}

/** 📌️ One slot's absolute lower corner, in document units. */
export type Wfc2dSlotPosition = { readonly id: string; readonly x: Binary64; readonly y: Binary64 };

/** 🧾️ The payload record of one object row: refuses a non-object or any key outside `keys`. */
function payloadRecord(value: unknown, keys: readonly string[], what: string): Record<string, unknown> {
  if (!value || typeof value !== "object" || Array.isArray(value)) throw new TypeError(`Invalid ${what}`);
  const row = value as Record<string, unknown>;
  if (Object.keys(row).some((key) => !keys.includes(key)) || keys.some((key) => !(key in row))) throw new TypeError(`Invalid ${what}`);
  return row;
}

/** 🔢️ A finite number field, refused by name otherwise. */
function finiteNumber(raw: unknown, what: string): Binary64 {
  if (typeof raw !== "number" || !Number.isFinite(raw)) throw new TypeError(`${what} must be a finite number`);
  return binary64(raw);
}

/** ✋️ Decodes one `drag-slots` payload, refusing what its schema refuses: an unknown or missing key, no target or
 * one twice, an empty id, or a non-finite offset. */
export function parseDragSlots(value: unknown): { readonly targets: readonly string[]; readonly dx: Binary64; readonly dy: Binary64 } {
  const row = payloadRecord(value, ["targets", "dx", "dy"], "drag-slots payload");
  if (!Array.isArray(row.targets) || row.targets.length === 0 || row.targets.some((id) => typeof id !== "string" || id.length === 0)) throw new TypeError("A drag names at least one slot id");
  const targets = row.targets as string[];
  if (new Set(targets).size !== targets.length) throw new TypeError("A drag names each slot once");
  return { targets, dx: finiteNumber(row.dx, "dx"), dy: finiteNumber(row.dy, "dy") };
}

/** 🎯️ Decodes one `set-slot-positions` payload, refusing what its schema refuses: an unknown or missing key, no
 * position or one slot twice, an empty id, or a non-finite coordinate. */
export function parseSetSlotPositions(value: unknown): { readonly positions: readonly Wfc2dSlotPosition[] } {
  const row = payloadRecord(value, ["positions"], "set-slot-positions payload");
  if (!Array.isArray(row.positions) || row.positions.length === 0) throw new TypeError("Positions name at least one slot");
  const positions = row.positions.map((raw): Wfc2dSlotPosition => {
    const entry = payloadRecord(raw, ["id", "x", "y"], "slot position");
    if (typeof entry.id !== "string" || entry.id.length === 0) throw new TypeError("A slot position names its slot id");
    return { id: entry.id, x: finiteNumber(entry.x, "x"), y: finiteNumber(entry.y, "y") };
  });
  if (new Set(positions.map((position) => position.id)).size !== positions.length) throw new TypeError("Positions name each slot once");
  return { positions };
}

/** 🎯️ One diagnostic a diff builder raised, in the committed `🎯️outcome` shape. */
export type Wfc2dMessage = { readonly level: "info" | "warning" | "error" | "fatal"; readonly code: string };

/** 🎯️ What a diff builder answers: the sparse delta plus every message it raised. */
export type Wfc2dOutcome = { readonly diff: Wfc2dDiff; readonly messages: readonly Wfc2dMessage[] };

function ok(patch: Partial<Wfc2dDiff>, messages: readonly Wfc2dMessage[] = []): Wfc2dOutcome {
  return { diff: { ...emptyWfc2dDiff(), ...patch }, messages };
}

function refuse(level: "error" | "fatal", code: string): Wfc2dOutcome {
  return { diff: emptyWfc2dDiff(), messages: [{ level, code }] };
}

function noop(): Wfc2dOutcome {
  return { diff: emptyWfc2dDiff(), messages: [{ level: "warning", code: "mutation.no-op" }] };
}

/** ⚠️ The `mutation.partial` warning a multi-slot leaf raises when some of its slots are not in the document. */
function partial(missing: readonly string[]): readonly Wfc2dMessage[] {
  return missing.length === 0 ? [] : [{ level: "warning", code: "mutation.partial" }];
}

/** 🛂️ Whether a slot id list names at least one slot and none twice. */
function distinctIds(ids: readonly string[]): boolean {
  return ids.length > 0 && new Set(ids).size === ids.length;
}

/** 🔺️ The whole dispatch: one branch per kind, mirroring each `🔺️diff/🦀️.rs` leaf exactly. */
export function wfc2dDiff(mutation: Wfc2dMutation, base: Wfc2dSnapshot): Wfc2dOutcome {
  if ("ChangeSolver" in mutation) {
    const solver = mutation.ChangeSolver.solver, previous = base.solver;
    if (wfc2dSolverRefusal(solver) !== null) return refuse("fatal", "mutation.invariant");
    if (solver.heuristic === previous.heuristic && solver.maxBacktracks === previous.maxBacktracks && solver.maxAttempts === previous.maxAttempts && solver.restart.kind === previous.restart.kind && solver.restart.base === previous.restart.base && solver.restart.factor === previous.restart.factor) return noop();
    return ok({ solver });
  }
  if ("DragSlots" in mutation) {
    const { targets, dx, dy } = mutation.DragSlots;
    if (!distinctIds(targets) || !Number.isFinite(binary64Value(dx)) || !Number.isFinite(binary64Value(dy))) return refuse("fatal", "mutation.invariant");
    const missing = targets.filter((id) => !base.slots.some((slot) => slot.id === id));
    if (missing.length === targets.length) return refuse("error", "mutation.target-missing");
    if (binary64Value(dx) === 0 && binary64Value(dy) === 0) return ok({}, [...partial(missing), { level: "warning", code: "mutation.no-op" }]);
    const moved = base.slots.filter((slot) => targets.includes(slot.id)).map((slot) => slotPatch(slot.id, { x: binary64(binary64Value(slot.x) + binary64Value(dx)), y: binary64(binary64Value(slot.y) + binary64Value(dy)) }));
    return ok({ slots: wfc2dRows(base.slots, { patched: moved }) }, partial(missing));
  }
  if ("SetSlotPositions" in mutation) {
    const { positions } = mutation.SetSlotPositions;
    const ids = positions.map((position) => position.id);
    if (!distinctIds(ids) || positions.some((position) => !Number.isFinite(binary64Value(position.x)) || !Number.isFinite(binary64Value(position.y)))) return refuse("fatal", "mutation.invariant");
    const missing = ids.filter((id) => !base.slots.some((slot) => slot.id === id));
    if (missing.length === ids.length) return refuse("error", "mutation.target-missing");
    const moved = base.slots.flatMap((slot) => {
      const position = positions.find((row) => row.id === slot.id);
      return position && (binary64Value(position.x) !== binary64Value(slot.x) || binary64Value(position.y) !== binary64Value(slot.y)) ? [slotPatch(slot.id, { x: position.x, y: position.y })] : [];
    });
    if (moved.length === 0) return ok({}, [...partial(missing), { level: "warning", code: "mutation.no-op" }]);
    return ok({ slots: wfc2dRows(base.slots, { patched: moved }) }, partial(missing));
  }
  if ("ChangeTileLabel" in mutation) {
    const { tileId, label } = mutation.ChangeTileLabel;
    const tile = base.tiles.find((row) => row.id === tileId);
    if (!tile) return refuse("error", "mutation.target-missing");
    if (label !== undefined && label.trim().length === 0) return refuse("fatal", "mutation.invariant");
    if (tile.label === label) return noop();
    return ok({ tiles: wfc2dRows(base.tiles, { patched: [tilePatch(tile.id, { label: label ?? null })] }) });
  }
  if ("ChangeRule" in mutation) {
    const { id, tileAId, tileBId, relation, allowed } = mutation.ChangeRule;
    const rule = base.rules.find((row) => row.id === id);
    if (!rule) return refuse("error", "mutation.target-missing");
    for (const tileId of [tileAId, tileBId]) {
      if (!base.tiles.some((tile) => tile.id === tileId)) return refuse("fatal", "mutation.invariant");
    }
    if (relation !== undefined && relation.trim().length === 0) return refuse("fatal", "mutation.invariant");
    if (rule.tileAId === tileAId && rule.tileBId === tileBId && rule.relation === relation && rule.allowed === allowed) return noop();
    const fields = {
      ...(rule.tileAId !== tileAId ? { tileAId } : {}),
      ...(rule.tileBId !== tileBId ? { tileBId } : {}),
      ...(rule.allowed !== allowed ? { allowed } : {}),
      ...(rule.relation !== relation ? { relation: relation ?? null } : {}),
    };
    return ok({ rules: wfc2dRows(base.rules, { patched: [rulePatch(rule.id, fields)] }) });
  }
  if ("ChangeEdgeRelation" in mutation) {
    const { id, relation } = mutation.ChangeEdgeRelation;
    const edge = base.edges.find((row) => row.id === id);
    if (!edge) return refuse("error", "mutation.target-missing");
    if (relation.trim().length === 0) return refuse("fatal", "mutation.invariant");
    if (edge.relation === relation) return noop();
    return ok({ edges: wfc2dRows(base.edges, { patched: [edgePatch(edge.id, { relation })] }) });
  }
  if ("ChangeSeed" in mutation) {
    return base.seed === mutation.ChangeSeed.seed ? noop() : ok({ seed: mutation.ChangeSeed.seed });
  }
  if ("CreateSlot" in mutation) {
    const slot = mutation.CreateSlot.slot;
    if (base.slots.some((row) => row.id === slot.id)) return refuse("fatal", "mutation.duplicate-id");
    if (binary64Value(slot.width) <= 0 || binary64Value(slot.height) <= 0) return refuse("fatal", "mutation.invariant");
    if (slot.pinnedTileId !== undefined && !base.tiles.some((tile) => tile.id === slot.pinnedTileId)) return refuse("fatal", "mutation.invariant");
    const allowed = canonicalTileIds(slot.allowedTileIds ?? []);
    if (allowed.some((id) => !base.tiles.some((tile) => tile.id === id))) return refuse("fatal", "mutation.invariant");
    const { allowedTileIds: _authored, ...rest } = slot;
    return ok({ slots: wfc2dRows(base.slots, { added: [allowed.length === 0 ? rest : { ...rest, allowedTileIds: allowed }] }) });
  }
  if ("DeleteSlot" in mutation) {
    const id = mutation.DeleteSlot.id;
    if (!base.slots.some((row) => row.id === id)) return refuse("error", "mutation.target-missing");
    const incident = base.edges.filter((edge) => edge.fromSlotId === id || edge.toSlotId === id).map((edge) => edge.id);
    return ok({ slots: wfc2dRows(base.slots, { removed: [id] }), edges: wfc2dRows(base.edges, { removed: incident }) }, incident.length === 0 ? [] : [{ level: "info", code: "mutation.cascade" }]);
  }
  if ("MoveSlot" in mutation) {
    const { id, x, y } = mutation.MoveSlot;
    const index = base.slots.findIndex((row) => row.id === id);
    if (index === -1) return refuse("error", "mutation.target-missing");
    const slot = base.slots[index]!;
    if (binary64Value(slot.x) === binary64Value(x) && binary64Value(slot.y) === binary64Value(y)) return noop();
    return ok({ slots: wfc2dRows(base.slots, { patched: [slotPatch(slot.id, { x, y })] }) });
  }
  if ("ResizeSlot" in mutation) {
    const { id, width, height } = mutation.ResizeSlot;
    const index = base.slots.findIndex((row) => row.id === id);
    if (index === -1) return refuse("error", "mutation.target-missing");
    if (binary64Value(width) <= 0 || binary64Value(height) <= 0) return refuse("fatal", "mutation.invariant");
    const slot = base.slots[index]!;
    if (binary64Value(slot.width) === binary64Value(width) && binary64Value(slot.height) === binary64Value(height)) return noop();
    return ok({ slots: wfc2dRows(base.slots, { patched: [slotPatch(slot.id, { width, height })] }) });
  }
  if ("ConnectSlots" in mutation) {
    const edge = mutation.ConnectSlots.edge;
    if (base.edges.some((row) => row.id === edge.id)) return refuse("fatal", "mutation.duplicate-id");
    for (const endpoint of [edge.fromSlotId, edge.toSlotId]) {
      if (!base.slots.some((slot) => slot.id === endpoint)) return refuse("fatal", "mutation.invariant");
    }
    if (edge.relation.length === 0) return refuse("fatal", "mutation.invariant");
    return ok({ edges: wfc2dRows(base.edges, { added: [edge] }) });
  }
  if ("DisconnectSlots" in mutation) {
    const id = mutation.DisconnectSlots.id;
    if (!base.edges.some((row) => row.id === id)) return refuse("error", "mutation.target-missing");
    return ok({ edges: wfc2dRows(base.edges, { removed: [id] }) });
  }
  if ("PinSlot" in mutation) {
    const { id, tileId } = mutation.PinSlot;
    const index = base.slots.findIndex((row) => row.id === id);
    if (index === -1) return refuse("error", "mutation.target-missing");
    if (!base.tiles.some((tile) => tile.id === tileId)) return refuse("fatal", "mutation.invariant");
    const slot = base.slots[index]!;
    if (slot.pinnedTileId === tileId) return noop();
    return ok({ slots: wfc2dRows(base.slots, { patched: [slotPatch(slot.id, { pinnedTileId: tileId })] }) });
  }
  if ("RestrictSlot" in mutation) {
    const { id, tileIds } = mutation.RestrictSlot;
    const slot = base.slots.find((row) => row.id === id);
    if (!slot) return refuse("error", "mutation.target-missing");
    const allowed = canonicalTileIds(tileIds);
    if (allowed.some((tileId) => !base.tiles.some((tile) => tile.id === tileId))) return refuse("fatal", "mutation.invariant");
    const held = slot.allowedTileIds ?? [];
    if (held.length === allowed.length && held.every((tileId, index) => tileId === allowed[index])) return noop();
    return ok({ slots: wfc2dRows(base.slots, { patched: [slotPatch(slot.id, { allowedTileIds: allowed })] }) });
  }
  if ("ReplaceContent" in mutation) {
    const { content } = mutation.ReplaceContent;
    if (contentBroken(content)) return refuse("error", "mutation.invariant");
    const held = wfc2dContent(base);
    if (isDeepStrictEqual(held, content)) return noop();
    const all = <T extends { readonly id: string }, P>(rows: readonly T[], next: readonly T[]) => wfc2dRows<T, P>(rows, { removed: rows.map((row) => row.id), added: next });
    return ok({
      ...(isDeepStrictEqual(held.seed, content.seed) ? {} : { seed: content.seed }),
      ...(isDeepStrictEqual(held.solver, content.solver) ? {} : { solver: content.solver }),
      slots: all(base.slots, content.slots),
      edges: all(base.edges, content.edges),
      tiles: all(base.tiles, content.tiles),
      rules: all(base.rules, content.rules),
    });
  }
  if ("SetSlotRestrictions" in mutation) {
    const { layout, tileSets, slots } = mutation.SetSlotRestrictions;
    if (layout !== slotLayoutDigest(base)) return refuse("error", "mutation.target-missing");
    const words = slotWords(base, slots);
    const sets = tileSetsOf(base, tileSets);
    if (!words || !sets || words.some((word) => word !== KEEP_RESTRICTION && word >= sets.length)) return refuse("error", "mutation.invariant");
    const patched = base.slots.flatMap((slot, index) => {
      const ids = words[index] === KEEP_RESTRICTION ? undefined : sets[words[index]!]!;
      return ids === undefined || isDeepStrictEqual(slot.allowedTileIds ?? [], ids) ? [] : [slotPatch(slot.id, { allowedTileIds: ids })];
    });
    return patched.length === 0 ? noop() : ok({ slots: wfc2dRows(base.slots, { patched }) });
  }
  if ("SetSlotPins" in mutation) {
    const { layout, pins } = mutation.SetSlotPins;
    if (layout !== slotLayoutDigest(base)) return refuse("error", "mutation.target-missing");
    const words = slotWords(base, pins);
    if (!words || words.some((word) => word < UNPIN && word >= base.tiles.length)) return refuse("error", "mutation.invariant");
    const patched = base.slots.flatMap((slot, index) => {
      const word = words[index]!;
      const tileId = word === UNPIN ? undefined : base.tiles[word]?.id;
      return word === KEEP_PIN || slot.pinnedTileId === tileId ? [] : [slotPatch(slot.id, { pinnedTileId: tileId ?? null })];
    });
    return patched.length === 0 ? noop() : ok({ slots: wfc2dRows(base.slots, { patched }) });
  }
  if ("UnpinSlot" in mutation) {
    const id = mutation.UnpinSlot.id;
    const index = base.slots.findIndex((row) => row.id === id);
    if (index === -1) return refuse("error", "mutation.target-missing");
    const slot = base.slots[index]!;
    if (slot.pinnedTileId === undefined) return noop();
    return ok({ slots: wfc2dRows(base.slots, { patched: [slotPatch(slot.id, { pinnedTileId: null })] }) });
  }
  if ("CreateTile" in mutation) {
    const tile = mutation.CreateTile.tile;
    if (base.tiles.some((row) => row.id === tile.id)) return refuse("fatal", "mutation.duplicate-id");
    if (!Number.isFinite(binary64Value(tile.weight)) || binary64Value(tile.weight) < 0) return refuse("fatal", "mutation.invariant");
    return ok({ tiles: wfc2dRows(base.tiles, { added: [tile] }) });
  }
  if ("DeleteTile" in mutation) {
    const id = mutation.DeleteTile.id;
    if (!base.tiles.some((row) => row.id === id)) return refuse("error", "mutation.target-missing");
    const orphaned = base.rules.filter((rule) => rule.tileAId === id || rule.tileBId === id).map((rule) => rule.id);
    const released = base.slots.flatMap((slot) => {
      const pinned = slot.pinnedTileId === id, allowed = slot.allowedTileIds?.includes(id) === true;
      return pinned || allowed ? [slotPatch(slot.id, { ...(pinned ? { pinnedTileId: null } : {}), ...(allowed ? { allowedTileIds: slot.allowedTileIds!.filter((tileId) => tileId !== id) } : {}) })] : [];
    });
    const cascaded = orphaned.length + released.length;
    return ok({ tiles: wfc2dRows(base.tiles, { removed: [id] }), rules: wfc2dRows(base.rules, { removed: orphaned }), slots: wfc2dRows(base.slots, { patched: released }) }, cascaded === 0 ? [] : [{ level: "info", code: "mutation.cascade" }]);
  }
  if ("ChangeTileWeight" in mutation) {
    const { tileId, weight } = mutation.ChangeTileWeight;
    const index = base.tiles.findIndex((row) => row.id === tileId);
    if (index === -1) return refuse("error", "mutation.target-missing");
    if (!Number.isFinite(binary64Value(weight)) || binary64Value(weight) < 0) return refuse("fatal", "mutation.invariant");
    const tile = base.tiles[index]!;
    if (binary64Value(tile.weight) === binary64Value(weight)) return noop();
    return ok({ tiles: wfc2dRows(base.tiles, { patched: [tilePatch(tile.id, { weight })] }) });
  }
  if ("ChangeTileMedia" in mutation) {
    const { tileId, media } = mutation.ChangeTileMedia;
    const index = base.tiles.findIndex((row) => row.id === tileId);
    if (index === -1) return refuse("error", "mutation.target-missing");
    const tile = base.tiles[index]!;
    if (wfc2dMediaEqual(tile.media, media)) return noop();
    return ok({ tiles: wfc2dRows(base.tiles, { patched: [tilePatch(tile.id, { media })] }) });
  }
  if ("CreateRule" in mutation) {
    const rule = mutation.CreateRule.rule;
    if (base.rules.some((row) => row.id === rule.id)) return refuse("fatal", "mutation.duplicate-id");
    for (const tileId of [rule.tileAId, rule.tileBId]) {
      if (!base.tiles.some((tile) => tile.id === tileId)) return refuse("fatal", "mutation.invariant");
    }
    return ok({ rules: wfc2dRows(base.rules, { added: [rule] }) });
  }
  const id = mutation.DeleteRule.id;
  if (!base.rules.some((row) => row.id === id)) return refuse("error", "mutation.target-missing");
  return ok({ rules: wfc2dRows(base.rules, { removed: [id] }) });
}

/** ▶️ Applies a mutation by way of its own diff — the Rust `apply_wfc2d_mutation` twin. */
export function applyWfc2dMutation(mutation: Wfc2dMutation, base: Wfc2dSnapshot): Wfc2dSnapshot {
  return applyWfc2dDiff(wfc2dDiff(mutation, base).diff, base);
}

/** ↩️ The inverse steps, mirroring each `↩️inverse/🦀️.rs` leaf exactly. */
export function wfc2dInverse(mutation: Wfc2dMutation, base: Wfc2dSnapshot): readonly Wfc2dMutation[] {
  if ("ChangeSolver" in mutation) return [{ ChangeSolver: { solver: base.solver } }];
  if ("DragSlots" in mutation) {
    const { targets, dx, dy } = mutation.DragSlots;
    if (!distinctIds(targets) || !Number.isFinite(binary64Value(dx)) || !Number.isFinite(binary64Value(dy)) || (binary64Value(dx) === 0 && binary64Value(dy) === 0)) return [];
    const positions = base.slots.filter((slot) => targets.includes(slot.id)).map((slot) => ({ id: slot.id, x: slot.x, y: slot.y }));
    return positions.length === 0 ? [] : [{ SetSlotPositions: { positions } }];
  }
  if ("SetSlotPositions" in mutation) {
    const requested = mutation.SetSlotPositions.positions;
    if (!distinctIds(requested.map((position) => position.id)) || requested.some((position) => !Number.isFinite(binary64Value(position.x)) || !Number.isFinite(binary64Value(position.y)))) return [];
    const positions = base.slots.filter((slot) => requested.some((position) => position.id === slot.id && (binary64Value(position.x) !== binary64Value(slot.x) || binary64Value(position.y) !== binary64Value(slot.y)))).map((slot) => ({ id: slot.id, x: slot.x, y: slot.y }));
    return positions.length === 0 ? [] : [{ SetSlotPositions: { positions } }];
  }
  if ("ChangeTileLabel" in mutation) {
    const tile = base.tiles.find((row) => row.id === mutation.ChangeTileLabel.tileId);
    return tile ? [{ ChangeTileLabel: tile.label === undefined ? { tileId: tile.id } : { tileId: tile.id, label: tile.label } }] : [];
  }
  if ("ChangeRule" in mutation) {
    const rule = base.rules.find((row) => row.id === mutation.ChangeRule.id);
    if (!rule) return [];
    const restored = { id: rule.id, tileAId: rule.tileAId, tileBId: rule.tileBId, allowed: rule.allowed };
    return [{ ChangeRule: rule.relation === undefined ? restored : { ...restored, relation: rule.relation } }];
  }
  if ("ChangeEdgeRelation" in mutation) {
    const edge = base.edges.find((row) => row.id === mutation.ChangeEdgeRelation.id);
    return edge ? [{ ChangeEdgeRelation: { id: edge.id, relation: edge.relation } }] : [];
  }
  if ("ChangeSeed" in mutation) return [{ ChangeSeed: { seed: base.seed } }];
  if ("CreateSlot" in mutation) return [{ DeleteSlot: { id: mutation.CreateSlot.slot.id } }];
  if ("DeleteSlot" in mutation) {
    const id = mutation.DeleteSlot.id;
    const slot = base.slots.find((row) => row.id === id);
    if (!slot) return [];
    const restore: Wfc2dMutation[] = [{ CreateSlot: { slot } }];
    for (const edge of base.edges) {
      if (edge.fromSlotId === id || edge.toSlotId === id) restore.push({ ConnectSlots: { edge } });
    }
    return restore;
  }
  if ("MoveSlot" in mutation) {
    const slot = base.slots.find((row) => row.id === mutation.MoveSlot.id);
    return slot ? [{ MoveSlot: { id: slot.id, x: slot.x, y: slot.y } }] : [];
  }
  if ("ResizeSlot" in mutation) {
    const slot = base.slots.find((row) => row.id === mutation.ResizeSlot.id);
    return slot ? [{ ResizeSlot: { id: slot.id, width: slot.width, height: slot.height } }] : [];
  }
  if ("ConnectSlots" in mutation) return [{ DisconnectSlots: { id: mutation.ConnectSlots.edge.id } }];
  if ("DisconnectSlots" in mutation) {
    const edge = base.edges.find((row) => row.id === mutation.DisconnectSlots.id);
    return edge ? [{ ConnectSlots: { edge } }] : [];
  }
  if ("PinSlot" in mutation) {
    const slot = base.slots.find((row) => row.id === mutation.PinSlot.id);
    if (!slot) return [];
    return slot.pinnedTileId === undefined ? [{ UnpinSlot: { id: slot.id } }] : [{ PinSlot: { id: slot.id, tileId: slot.pinnedTileId } }];
  }
  if ("RestrictSlot" in mutation) {
    const slot = base.slots.find((row) => row.id === mutation.RestrictSlot.id);
    return slot ? [{ RestrictSlot: { id: slot.id, tileIds: slot.allowedTileIds ?? [] } }] : [];
  }
  if ("ReplaceContent" in mutation) {
    const held = wfc2dContent(base);
    return isDeepStrictEqual(held, mutation.ReplaceContent.content) ? [] : [{ ReplaceContent: { content: held } }];
  }
  if ("SetSlotRestrictions" in mutation) {
    const { layout, tileSets, slots } = mutation.SetSlotRestrictions;
    const words = slotWords(base, slots);
    const sets = tileSetsOf(base, tileSets);
    if (layout !== slotLayoutDigest(base) || !words || !sets) return [];
    return restoringRestrictions(base, (slot, index) => words[index]! < sets.length && !isDeepStrictEqual(slot.allowedTileIds ?? [], sets[words[index]!]));
  }
  if ("SetSlotPins" in mutation) {
    const { layout, pins } = mutation.SetSlotPins;
    const words = slotWords(base, pins);
    if (layout !== slotLayoutDigest(base) || !words) return [];
    const prior = Buffer.alloc(words.length * 2, 0xff);
    let moves = false;
    for (const [index, slot] of base.slots.entries()) {
      const word = words[index]!;
      if (word === KEEP_PIN || (word < UNPIN && word >= base.tiles.length)) continue;
      const tileId = word === UNPIN ? undefined : base.tiles[word]!.id;
      if (slot.pinnedTileId === tileId) continue;
      prior.writeUInt16LE(slot.pinnedTileId === undefined ? UNPIN : base.tiles.findIndex((tile) => tile.id === slot.pinnedTileId), index * 2);
      moves = true;
    }
    return moves ? [{ SetSlotPins: { layout, pins: prior.toString("base64") } }] : [];
  }
  if ("UnpinSlot" in mutation) {
    const slot = base.slots.find((row) => row.id === mutation.UnpinSlot.id);
    return slot?.pinnedTileId === undefined ? [] : [{ PinSlot: { id: slot!.id, tileId: slot!.pinnedTileId! } }];
  }
  if ("CreateTile" in mutation) return [{ DeleteTile: { id: mutation.CreateTile.tile.id } }];
  if ("DeleteTile" in mutation) {
    const id = mutation.DeleteTile.id;
    const tile = base.tiles.find((row) => row.id === id);
    if (!tile) return [];
    const restore: Wfc2dMutation[] = [{ CreateTile: { tile } }];
    for (const rule of base.rules) {
      if (rule.tileAId === id || rule.tileBId === id) restore.push({ CreateRule: { rule } });
    }
    const pinned = base.slots.filter((slot) => slot.pinnedTileId === id);
    const narrowed = base.slots.filter((slot) => slot.allowedTileIds?.includes(id));
    if (pinned.length + narrowed.length <= SLOT_EDIT_LEAVES) {
      restore.push(...pinned.map((slot) => ({ PinSlot: { id: slot.id, tileId: id } })), ...narrowed.map((slot) => ({ RestrictSlot: { id: slot.id, tileIds: slot.allowedTileIds! } })));
    } else {
      const word = base.tiles.indexOf(tile);
      if (pinned.length > 0) restore.push({ SetSlotPins: { layout: slotLayoutDigest(base), pins: packWords(base.slots.map((slot) => (slot.pinnedTileId === id ? word : KEEP_PIN))) } });
      restore.push(...restoringRestrictions(base, (slot) => slot.allowedTileIds?.includes(id) === true));
    }
    return restore;
  }
  if ("ChangeTileWeight" in mutation) {
    const tile = base.tiles.find((row) => row.id === mutation.ChangeTileWeight.tileId);
    return tile ? [{ ChangeTileWeight: { tileId: tile.id, weight: tile.weight } }] : [];
  }
  if ("ChangeTileMedia" in mutation) {
    const tile = base.tiles.find((row) => row.id === mutation.ChangeTileMedia.tileId);
    return tile ? [{ ChangeTileMedia: { tileId: tile.id, media: tile.media } }] : [];
  }
  if ("CreateRule" in mutation) return [{ DeleteRule: { id: mutation.CreateRule.rule.id } }];
  const rule = base.rules.find((row) => row.id === mutation.DeleteRule.id);
  return rule ? [{ CreateRule: { rule } }] : [];
}
