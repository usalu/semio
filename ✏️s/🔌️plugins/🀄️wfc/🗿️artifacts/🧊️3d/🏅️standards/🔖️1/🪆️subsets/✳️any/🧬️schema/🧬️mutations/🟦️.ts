/** 🧬️ Wfc3dMutation — one discriminated-union member per `🧬️mutations/<slug>/` payload shape.
 * Mirrors the Rust `🦀️.rs` sibling's `Wfc3dMutation` enum, which carries only
 * `#[derive(dsl::Mutations)]` — no `#[value(tag = …)]` — so it serializes EXTERNALLY TAGGED:
 * `{ "<PascalCaseVariantName>": { ...leaf-struct-fields } }`. None of the 17 leaf structs carry a
 * `rename_all`, so every leaf's field names are its literal Rust snake_case names. */
import { binary64 } from "@semio-tech/framework/value/ieee754";
import type { GraphRule, Slot3d, SlotEdge, Tile, TileMedia3d, Wfc3dSolver } from "../📸️snapshot/🟦️";

export interface CreateSlot { index: number; slot: Slot3d; }
export interface DeleteSlot { id: string; }
export interface MoveSlot { id: string; x: number; y: number; z: number; }
export interface ResizeSlot { id: string; width: number; height: number; depth: number; }
export interface ConnectSlots { index: number; edge: SlotEdge; }
export interface DisconnectSlots { id: string; }
export interface PinSlot { id: string; tileId: string; }
export interface UnpinSlot { id: string; }
export interface CreateTile { index: number; tile: Tile; }
export interface DeleteTile { id: string; }
export interface ChangeTileWeight { id: string; weight: number; }
export interface ChangeTileMedia { id: string; media: TileMedia3d; }
export interface CreateRule { index: number; rule: GraphRule; }
export interface DeleteRule { id: string; }
export interface ChangeSeed { seed: bigint; }
export interface DragSlots { targets: string[]; dx: number; dy: number; dz: number; }
export interface Wfc3dSlotPosition { id: string; x: number; y: number; z: number; }
export interface SetSlotPositions { positions: Wfc3dSlotPosition[]; }
export interface ChangeTileLabel { id: string; label?: string; }
export interface ChangeRule { id: string; relation?: string; allowed: boolean; }
export interface ChangeEdge { id: string; fromSlotId: string; toSlotId: string; relation: string; }
export interface ChangeSolver { solver: Wfc3dSolver; }

export type Wfc3dMutation =
  | { CreateSlot: CreateSlot }
  | { DeleteSlot: DeleteSlot }
  | { MoveSlot: MoveSlot }
  | { ResizeSlot: ResizeSlot }
  | { ConnectSlots: ConnectSlots }
  | { DisconnectSlots: DisconnectSlots }
  | { PinSlot: PinSlot }
  | { UnpinSlot: UnpinSlot }
  | { CreateTile: CreateTile }
  | { DeleteTile: DeleteTile }
  | { ChangeTileWeight: ChangeTileWeight }
  | { ChangeTileMedia: ChangeTileMedia }
  | { CreateRule: CreateRule }
  | { DeleteRule: DeleteRule }
  | { ChangeSeed: ChangeSeed }
  | { DragSlots: DragSlots }
  | { SetSlotPositions: SetSlotPositions }
  | { ChangeTileLabel: ChangeTileLabel }
  | { ChangeRule: ChangeRule }
  | { ChangeEdge: ChangeEdge }
  | { ChangeSolver: ChangeSolver };

/** 🏷️ The kebab-case spelling of every variant, in the Rust enum's declaration order. */
export const WFC3D_MUTATION_KINDS = [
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
  "change-seed",
  "drag-slots",
  "set-slot-positions",
  "change-tile-label",
  "change-rule",
  "change-edge",
  "change-solver",
] as const;

/** 🧾️ The payload record of one object row: refuses a non-object, a missing key or any key outside `keys`. */
function payloadRecord(value: unknown, keys: readonly string[], what: string): Record<string, unknown> {
  if (!value || typeof value !== "object" || Array.isArray(value)) throw new TypeError(`Invalid ${what}`);
  const row = value as Record<string, unknown>;
  if (Object.keys(row).some((key) => !keys.includes(key)) || keys.some((key) => !(key in row))) throw new TypeError(`Invalid ${what}`);
  return row;
}

/** 🔢️ A finite number field, refused by name otherwise. */
function finiteNumber(raw: unknown, what: string): number {
  if (typeof raw !== "number" || !Number.isFinite(raw)) throw new TypeError(`${what} must be a finite number`);
  return raw;
}

/** ✋️ Decodes one `drag-slots` payload, refusing what its schema refuses: an unknown or missing key, no target or
 * one twice, an empty id, or a non-finite offset. */
export function parseDragSlots(value: unknown): DragSlots {
  const row = payloadRecord(value, ["targets", "dx", "dy", "dz"], "drag-slots payload");
  if (!Array.isArray(row.targets) || row.targets.length === 0 || row.targets.some((id) => typeof id !== "string" || id.length === 0)) throw new TypeError("A drag names at least one slot id");
  const targets = row.targets as string[];
  if (new Set(targets).size !== targets.length) throw new TypeError("A drag names each slot once");
  return { targets, dx: finiteNumber(row.dx, "dx"), dy: finiteNumber(row.dy, "dy"), dz: finiteNumber(row.dz, "dz") };
}

/** 🎯️ Decodes one `set-slot-positions` payload, refusing what its schema refuses: an unknown or missing key, no
 * position or one slot twice, an empty id, or a non-finite coordinate. */
export function parseSetSlotPositions(value: unknown): SetSlotPositions {
  const row = payloadRecord(value, ["positions"], "set-slot-positions payload");
  if (!Array.isArray(row.positions) || row.positions.length === 0) throw new TypeError("Positions name at least one slot");
  const positions = row.positions.map((raw): Wfc3dSlotPosition => {
    const entry = payloadRecord(raw, ["id", "x", "y", "z"], "slot position");
    if (typeof entry.id !== "string" || entry.id.length === 0) throw new TypeError("A slot position names its slot id");
    return { id: entry.id, x: finiteNumber(entry.x, "x"), y: finiteNumber(entry.y, "y"), z: finiteNumber(entry.z, "z") };
  });
  if (new Set(positions.map((position) => position.id)).size !== positions.length) throw new TypeError("Positions name each slot once");
  return { positions };
}

/** 🔢️ A non-negative integer field below `limit`, decoded to the `bigint` the snapshot mirror declares. */
function wholeNumber(raw: unknown, what: string, minimum: bigint, limit: bigint): bigint {
  if (typeof raw !== "bigint" && !(typeof raw === "number" && Number.isSafeInteger(raw))) throw new TypeError(`${what} must be a whole number`);
  const value = BigInt(raw);
  if (value < minimum || value > limit) throw new TypeError(`${what} must be between ${minimum} and ${limit}`);
  return value;
}

/** ⚙️ Decodes one `change-solver` payload, refusing what its schema refuses: an unknown or missing key, an unknown heuristic or restart kind,
 * `maxAttempts` below 1, a `never` restart carrying a base or factor, a `fixed`/`luby` restart without a base of at least 1 or with a factor,
 * or a `geometric` restart without a base of at least 1 and a finite factor above 1. */
export function parseChangeSolver(value: unknown): ChangeSolver {
  const row = payloadRecord(value, ["solver"], "change-solver payload");
  const solver = row.solver;
  if (!solver || typeof solver !== "object" || Array.isArray(solver)) throw new TypeError("Invalid solver");
  const fields = solver as Record<string, unknown>;
  const allowed = ["heuristic", "maxBacktracks", "restart", "maxAttempts"];
  if (Object.keys(fields).some((key) => !allowed.includes(key)) || !("heuristic" in fields) || !("restart" in fields) || !("maxAttempts" in fields)) throw new TypeError("Invalid solver");
  if (fields.heuristic !== "weighted-entropy" && fields.heuristic !== "mrv" && fields.heuristic !== "scanline") throw new TypeError("Unknown solver heuristic");
  const restartRow = fields.restart;
  if (!restartRow || typeof restartRow !== "object" || Array.isArray(restartRow)) throw new TypeError("Invalid restart");
  const restart = restartRow as Record<string, unknown>;
  if (Object.keys(restart).some((key) => !["kind", "base", "factor"].includes(key))) throw new TypeError("Invalid restart");
  const kind = restart.kind;
  if (kind !== "never" && kind !== "fixed" && kind !== "geometric" && kind !== "luby") throw new TypeError("Unknown restart kind");
  const hasBase = "base" in restart;
  const hasFactor = "factor" in restart;
  if (kind === "never" && (hasBase || hasFactor)) throw new TypeError("A never restart carries no base or factor");
  if ((kind === "fixed" || kind === "luby") && (!hasBase || hasFactor)) throw new TypeError("A fixed or luby restart carries a base and no factor");
  if (kind === "geometric" && (!hasBase || !hasFactor)) throw new TypeError("A geometric restart carries a base and a factor");
  const parsed: Wfc3dSolver["restart"] = { kind };
  if (hasBase) parsed.base = wholeNumber(restart.base, "restart base", 1n, 18446744073709551615n);
  if (hasFactor) {
    if (typeof restart.factor !== "number" || !Number.isFinite(restart.factor) || restart.factor <= 1) throw new TypeError("restart factor must be a finite number above 1");
    parsed.factor = binary64(restart.factor);
  }
  const result: Wfc3dSolver = { heuristic: fields.heuristic, restart: parsed, maxAttempts: Number(wholeNumber(fields.maxAttempts, "maxAttempts", 1n, 4294967295n)) };
  if ("maxBacktracks" in fields) result.maxBacktracks = wholeNumber(fields.maxBacktracks, "maxBacktracks", 0n, 18446744073709551615n);
  return { solver: result };
}
