/** 🔺️ wfc3d field-sparse structural delta. Every list is a positional `protocol::list_delta`: removed ids at their base index, inserted rows at their after index, moved ids
 * and per-row field patches — never a whole row or list copy. */
import type { GraphRule, Slot3d, SlotEdge, Tile, Wfc3dSolver } from "../📸️snapshot/🟦️";

/** 🎚️ An optional field set to a value or cleared — the wire shape `{ "value": … }`. */
export interface Wfc3dOptional<T> {
  value: T | null;
}

/** 🩹 One patched row, addressed by its identity. */
export interface Wfc3dRowPatch<P> {
  id: string;
  patch: P;
}

/** 📂 Positional row delta: removed ids at their base index, inserted rows at their after index, moved ids, and id-keyed patches. */
export interface Wfc3dRows<T, P> {
  removed: { id: string; index: number }[];
  inserted: { index: number; row: T }[];
  moved: { id: string; from: number; to: number }[];
  modified: Wfc3dRowPatch<P>[];
}

/** 🩹 Field patch over a slot: `null` leaves a field alone. */
export interface Wfc3dSlotPatch {
  x: number | null;
  y: number | null;
  z: number | null;
  width: number | null;
  height: number | null;
  depth: number | null;
  restrictedTileIds: string[] | null;
  pinnedTileId: Wfc3dOptional<string> | null;
}

/** 🩹 Field patch over an adjacency edge. */
export interface Wfc3dEdgePatch {
  fromSlotId: string | null;
  toSlotId: string | null;
  relation: string | null;
}

/** 🩹 Field patch over a tile. */
export interface Wfc3dTilePatch {
  weight: number | null;
  media: Tile["media"] | null;
  label: Wfc3dOptional<string> | null;
}

/** 🩹 Field patch over an adjacency rule. */
export interface Wfc3dRulePatch {
  tileAId: string | null;
  tileBId: string | null;
  allowed: boolean | null;
  relation: Wfc3dOptional<string> | null;
}

export interface Wfc3dDiff {
  schema: string | null;
  seed: bigint | null;
  solver: Wfc3dSolver | null;
  slots: Wfc3dRows<Slot3d, Wfc3dSlotPatch>;
  edges: Wfc3dRows<SlotEdge, Wfc3dEdgePatch>;
  tiles: Wfc3dRows<Tile, Wfc3dTilePatch>;
  rules: Wfc3dRows<GraphRule, Wfc3dRulePatch>;
}
