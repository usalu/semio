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
  | { readonly SetSlotPins: { readonly slots: readonly string[]; readonly tiles: readonly string[]; readonly pins: string; readonly layout: string } }
  | { readonly ReplaceContent: { readonly content: Wfc2dContent } }
  | { readonly SetSlotRestrictions: { readonly slots: readonly string[]; readonly tiles: readonly string[]; readonly tileSets: string; readonly restrictions: string; readonly layout: string } };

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

/** 📍️ The word of a slot that loses its pin. */
const UNPIN = 0xffff;
/** 🤚️ In the form by position, the word of a slot whose pin or restriction stays. */
const KEEP_PIN = 0xfffe;
const KEEP_RESTRICTION = 0xffff;
/** 📏️ The most bytes the names of an operation by id may hold: each name's bytes plus 7. */
const ID_FORM_BYTES = 196_608;

/** 🏷️ Whether an operation still names its slots by id. */
function namedById(names: readonly string[]): boolean {
  return names.reduce((total, name) => total + Buffer.byteLength(name) + 7, 0) <= ID_FORM_BYTES;
}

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

/** 🧲️ One operation that gives every listed slot, given by its position, its listed pin; nothing for an empty list. */
function pinning(base: Wfc2dSnapshot, changes: readonly (readonly [number, string | undefined])[]): Wfc2dMutation[] {
  if (changes.length === 0) return [];
  const tiles: string[] = [];
  const words = changes.map(([, tile]) => {
    if (tile === undefined) return UNPIN;
    const known = tiles.indexOf(tile);
    return known === -1 ? tiles.push(tile) - 1 : known;
  });
  const slots = changes.map(([at]) => base.slots[at]!.id);
  if (namedById([...slots, ...tiles])) return [{ SetSlotPins: { slots, tiles, pins: packWords(words), layout: "" } }];
  const all = base.slots.map(() => KEEP_PIN);
  changes.forEach(([at], index) => (all[at] = words[index]!));
  return [{ SetSlotPins: { slots: [], tiles, pins: packWords(all), layout: slotLayoutDigest(base) } }];
}

/** 🧱️ One operation that gives every listed slot, given by its position, its listed tile list; nothing for an empty list. */
function restricting(base: Wfc2dSnapshot, changes: readonly (readonly [number, readonly string[]])[]): Wfc2dMutation[] {
  if (changes.length === 0) return [];
  const tiles: string[] = [];
  const palette: string[] = [];
  const sets: number[] = [];
  const words = changes.map(([, allowed]) => {
    const key = JSON.stringify(allowed);
    const known = palette.indexOf(key);
    if (known !== -1) return known;
    sets.push(allowed.length, ...allowed.map((tile) => (tiles.includes(tile) ? tiles.indexOf(tile) : tiles.push(tile) - 1)));
    return palette.push(key) - 1;
  });
  const slots = changes.map(([at]) => base.slots[at]!.id);
  if (namedById([...slots, ...tiles])) return [{ SetSlotRestrictions: { slots, tiles, tileSets: packWords(sets), restrictions: packWords(words), layout: "" } }];
  const all = base.slots.map(() => KEEP_RESTRICTION);
  changes.forEach(([at], index) => (all[at] = words[index]!));
  return [{ SetSlotRestrictions: { slots: [], tiles, tileSets: packWords(sets), restrictions: packWords(all), layout: slotLayoutDigest(base) } }];
}

/** 🪜️ The named slots and their words: by id, or by position against an unchanged layout, without the untouched ones. */
function named(base: Wfc2dSnapshot, slots: readonly string[], layout: string, packed: string, keep: number): (readonly [string, number])[] | "layout" | undefined {
  if (layout !== "") {
    if (slots.length > 0) return undefined;
    if (layout !== slotLayoutDigest(base)) return "layout";
  }
  const ids = layout === "" ? slots : base.slots.map((slot) => slot.id);
  const words = packedWords(packed);
  if (words.length !== ids.length) return undefined;
  const pairs = ids.map((id, index) => [id, words[index]!] as const).filter(([, word]) => layout === "" || word !== keep);
  return new Set(pairs.map(([id]) => id)).size === pairs.length ? pairs : undefined;
}

/** 🔓️ The pin of every slot the payload changes. */
function listedPins(base: Wfc2dSnapshot, { slots, tiles, pins, layout }: { readonly slots: readonly string[]; readonly tiles: readonly string[]; readonly pins: string; readonly layout: string }): Map<string, string | undefined> | "layout" | undefined {
  const pairs = named(base, slots, layout, pins, KEEP_PIN);
  if (pairs === "layout" || !pairs) return pairs;
  if (pairs.some(([, word]) => word !== UNPIN && word >= tiles.length)) return undefined;
  return new Map(pairs.map(([slot, word]) => [slot, word === UNPIN ? undefined : tiles[word]]));
}

/** 🔓️ The canonical tile list of every slot the payload changes. */
function listedRestrictions(base: Wfc2dSnapshot, { slots, tiles, tileSets, restrictions, layout }: { readonly slots: readonly string[]; readonly tiles: readonly string[]; readonly tileSets: string; readonly restrictions: string; readonly layout: string }): Map<string, readonly string[]> | "layout" | undefined {
  const pairs = named(base, slots, layout, restrictions, KEEP_RESTRICTION);
  if (pairs === "layout" || !pairs) return pairs;
  const flat = packedWords(tileSets);
  const sets: (readonly string[])[] = [];
  for (let at = 0; at < flat.length; at += 1 + flat[at]!) {
    const set = flat.slice(at + 1, at + 1 + flat[at]!);
    if (set.length !== flat[at] || set.some((word) => word >= tiles.length)) return undefined;
    sets.push(canonicalTileIds(set.map((word) => tiles[word]!)));
  }
  if (pairs.some(([, word]) => word >= sets.length)) return undefined;
  return new Map(pairs.map(([slot, word]) => [slot, sets[word]!]));
}

/** 🧮️ The canonical form of an allowed tile list: ascending and unique. */
export function canonicalTileIds(tileIds: readonly string[]): readonly string[] {
  return [...new Set(tileIds)].sort();
}

/** 📌️ One slot's absolute lower corner, in document units. */
export type Wfc2dSlotPosition = { readonly id: string; readonly x: Binary64; readonly y: Binary64 };

/** 🧾️ The payload record of one object row: refuses a non-object or any key outside `keys`. */
function payloadRecord(value: unknown, keys: readonly string[], what: string): Record<string, unknown> {
  if (!value || typeof value !== "object" || Array.isArray(value)) throw new TypeError(`Invalid ${what} / Ungültig: ${what}`);
  const row = value as Record<string, unknown>;
  if (Object.keys(row).some((key) => !keys.includes(key)) || keys.some((key) => !(key in row))) throw new TypeError(`Invalid ${what} / Ungültig: ${what}`);
  return row;
}

/** 🔢️ A finite number field, refused by name otherwise. */
function finiteNumber(raw: unknown, what: string): Binary64 {
  if (typeof raw !== "number" || !Number.isFinite(raw)) throw new TypeError(`${what} must be a finite number / ${what} muss eine endliche Zahl sein`);
  return binary64(raw);
}

/** ✋️ Decodes one `drag-slots` payload, refusing what its schema refuses: an unknown or missing key, no target or
 * one twice, an empty id, or a non-finite offset. */
export function parseDragSlots(value: unknown): { readonly targets: readonly string[]; readonly dx: Binary64; readonly dy: Binary64 } {
  const row = payloadRecord(value, ["targets", "dx", "dy"], "drag-slots payload");
  if (!Array.isArray(row.targets) || row.targets.length === 0 || row.targets.some((id) => typeof id !== "string" || id.length === 0)) throw new TypeError("A drag names at least one slot id / ein Ziehen nennt mindestens eine Slot-Id");
  const targets = row.targets as string[];
  if (new Set(targets).size !== targets.length) throw new TypeError("A drag names each slot once / ein Ziehen nennt jeden Slot einmal");
  return { targets, dx: finiteNumber(row.dx, "dx"), dy: finiteNumber(row.dy, "dy") };
}

/** 🎯️ Decodes one `set-slot-positions` payload, refusing what its schema refuses: an unknown or missing key, no
 * position or one slot twice, an empty id, or a non-finite coordinate. */
export function parseSetSlotPositions(value: unknown): { readonly positions: readonly Wfc2dSlotPosition[] } {
  const row = payloadRecord(value, ["positions"], "set-slot-positions payload");
  if (!Array.isArray(row.positions) || row.positions.length === 0) throw new TypeError("Positions name at least one slot / Positionen nennen mindestens einen Slot");
  const positions = row.positions.map((raw): Wfc2dSlotPosition => {
    const entry = payloadRecord(raw, ["id", "x", "y"], "slot position");
    if (typeof entry.id !== "string" || entry.id.length === 0) throw new TypeError("A slot position names its slot id / eine Slot-Position nennt ihre Slot-Id");
    return { id: entry.id, x: finiteNumber(entry.x, "x"), y: finiteNumber(entry.y, "y") };
  });
  if (new Set(positions.map((position) => position.id)).size !== positions.length) throw new TypeError("Positions name each slot once / Positionen nennen jeden Slot einmal");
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

/** 📌️ Whether a slot can take this pin: releasing always, a tile only when it exists and no restriction excludes it. */
function pinnable(base: Wfc2dSnapshot, slot: Wfc2dSlot, tileId: string | undefined): boolean {
  return tileId === undefined || (base.tiles.some((tile) => tile.id === tileId) && (!slot.allowedTileIds?.length || slot.allowedTileIds.includes(tileId)));
}

/** ✂️ Whether a new restriction releases the slot's pin. */
function releases(slot: Wfc2dSlot, allowed: readonly string[]): boolean {
  return allowed.length > 0 && slot.pinnedTileId !== undefined && !allowed.includes(slot.pinnedTileId);
}

/** ⏭️ The outcome of a slot edit: what it changes, a notice for a released pin and one for skipped targets. */
function listedOutcome(patch: Partial<Wfc2dDiff> | undefined, skipped: number, released = false): Wfc2dOutcome {
  const messages: readonly Wfc2dMessage[] = [...(released ? [{ level: "info", code: "mutation.cascade" } as const] : []), ...(skipped > 0 ? [{ level: "warning", code: "mutation.partial" } as const] : [])];
  return patch ? ok(patch, messages) : skipped > 0 ? { diff: emptyWfc2dDiff(), messages } : noop();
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
    if (index === -1) return listedOutcome(undefined, 1);
    if (!base.tiles.some((tile) => tile.id === tileId)) return listedOutcome(undefined, 1);
    const slot = base.slots[index]!;
    if (slot.pinnedTileId === tileId) return noop();
    if (!pinnable(base, slot, tileId)) return listedOutcome(undefined, 1);
    return ok({ slots: wfc2dRows(base.slots, { patched: [slotPatch(slot.id, { pinnedTileId: tileId })] }) });
  }
  if ("RestrictSlot" in mutation) {
    const { id, tileIds } = mutation.RestrictSlot;
    const slot = base.slots.find((row) => row.id === id);
    if (!slot) return listedOutcome(undefined, 1);
    const allowed = canonicalTileIds(tileIds);
    if (allowed.some((tileId) => !base.tiles.some((tile) => tile.id === tileId))) return listedOutcome(undefined, 1);
    const held = slot.allowedTileIds ?? [];
    if (held.length === allowed.length && held.every((tileId, index) => tileId === allowed[index])) return noop();
    const released = releases(slot, allowed);
    return listedOutcome({ slots: wfc2dRows(base.slots, { patched: [slotPatch(slot.id, released ? { allowedTileIds: allowed, pinnedTileId: null } : { allowedTileIds: allowed })] }) }, 0, released);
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
    const listed = listedRestrictions(base, mutation.SetSlotRestrictions);
    if (listed === "layout") return listedOutcome(undefined, 1);
    if (!listed) return refuse("fatal", "mutation.invariant");
    const present = base.slots.filter((slot) => listed.get(slot.id)?.every((id) => base.tiles.some((tile) => tile.id === id)));
    const moved = present.filter((slot) => !isDeepStrictEqual(slot.allowedTileIds ?? [], listed.get(slot.id)));
    const patched = moved.map((slot) => slotPatch(slot.id, releases(slot, listed.get(slot.id)!) ? { allowedTileIds: listed.get(slot.id)!, pinnedTileId: null } : { allowedTileIds: listed.get(slot.id)! }));
    return listedOutcome(patched.length === 0 ? undefined : { slots: wfc2dRows(base.slots, { patched }) }, listed.size - present.length, moved.some((slot) => releases(slot, listed.get(slot.id)!)));
  }
  if ("SetSlotPins" in mutation) {
    const listed = listedPins(base, mutation.SetSlotPins);
    if (listed === "layout") return listedOutcome(undefined, 1);
    if (!listed) return refuse("fatal", "mutation.invariant");
    const present = base.slots.filter((slot) => listed.has(slot.id) && pinnable(base, slot, listed.get(slot.id)));
    const patched = present.filter((slot) => slot.pinnedTileId !== listed.get(slot.id)).map((slot) => slotPatch(slot.id, { pinnedTileId: listed.get(slot.id) ?? null }));
    return listedOutcome(patched.length === 0 ? undefined : { slots: wfc2dRows(base.slots, { patched }) }, listed.size - present.length);
  }
  if ("UnpinSlot" in mutation) {
    const id = mutation.UnpinSlot.id;
    const index = base.slots.findIndex((row) => row.id === id);
    if (index === -1) return listedOutcome(undefined, 1);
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
    if (!slot || !pinnable(base, slot, mutation.PinSlot.tileId)) return [];
    return slot.pinnedTileId === undefined ? [{ UnpinSlot: { id: slot.id } }] : [{ PinSlot: { id: slot.id, tileId: slot.pinnedTileId } }];
  }
  if ("RestrictSlot" in mutation) {
    const slot = base.slots.find((row) => row.id === mutation.RestrictSlot.id);
    const allowed = canonicalTileIds(mutation.RestrictSlot.tileIds);
    if (!slot || !allowed.every((id) => base.tiles.some((tile) => tile.id === id))) return [];
    const released: Wfc2dMutation[] = releases(slot, allowed) ? [{ PinSlot: { id: slot.id, tileId: slot.pinnedTileId! } }] : [];
    return [...released, { RestrictSlot: { id: slot.id, tileIds: slot.allowedTileIds ?? [] } }];
  }
  if ("ReplaceContent" in mutation) {
    const held = wfc2dContent(base);
    return isDeepStrictEqual(held, mutation.ReplaceContent.content) ? [] : [{ ReplaceContent: { content: held } }];
  }
  if ("SetSlotRestrictions" in mutation) {
    const listed = listedRestrictions(base, mutation.SetSlotRestrictions);
    if (listed === "layout" || !listed) return [];
    const known = (ids: readonly string[]) => ids.every((id) => base.tiles.some((tile) => tile.id === id));
    const moves = base.slots.map((slot, at) => [slot, at] as const).filter(([slot]) => listed.has(slot.id) && known(listed.get(slot.id)!) && !isDeepStrictEqual(slot.allowedTileIds ?? [], listed.get(slot.id)));
    const released = moves.filter(([slot]) => releases(slot, listed.get(slot.id)!)).map(([slot, at]) => [at, slot.pinnedTileId] as const);
    return [...pinning(base, released), ...restricting(base, moves.map(([slot, at]) => [at, slot.allowedTileIds ?? []] as const))];
  }
  if ("SetSlotPins" in mutation) {
    const listed = listedPins(base, mutation.SetSlotPins);
    if (listed === "layout" || !listed) return [];
    const moves = base.slots.map((slot, at) => [slot, at] as const).filter(([slot]) => listed.has(slot.id) && pinnable(base, slot, listed.get(slot.id)) && slot.pinnedTileId !== listed.get(slot.id));
    return pinning(base, moves.map(([slot, at]) => [at, slot.pinnedTileId] as const));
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
      restore.push(...narrowed.map((slot) => ({ RestrictSlot: { id: slot.id, tileIds: slot.allowedTileIds! } })), ...pinned.map((slot) => ({ PinSlot: { id: slot.id, tileId: id } })));
    } else {
      restore.push(...restricting(base, narrowed.map((slot) => [base.slots.indexOf(slot), slot.allowedTileIds!] as const)), ...pinning(base, pinned.map((slot) => [base.slots.indexOf(slot), id] as const)));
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
