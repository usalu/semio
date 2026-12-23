import type {Binary64} from "@semio-tech/framework/value/ieee754";
/** 🧬 s.wfc.grid3d mutations — the TypeScript twin of the semantic vocabulary. The wire form is
 * internally tagged by the variant name, exactly as the committed fixture quintets carry it. */

import type { Grid3dSnapshot, Grid3dAxis, Grid3dCell, Grid3dDirection, Grid3dPinnedCell, Grid3dRestrictedCell, Grid3dRule, Grid3dSolver, Grid3dTile, Grid3dTileMedia } from "../📸️snapshot/🟦️.ts";

export type Grid3dContent = Omit<Grid3dSnapshot, "schema">;
export type Grid3dMutation =
  | { ChangeSeed: { seed: bigint } }
  | { ResizeGrid: { width: number; height: number; depth: number } }
  | { ChangeCellSizes: { axis: Grid3dAxis; sizes: Binary64[] } }
  | { ChangePeriodicity: { periodicX: boolean; periodicY: boolean; periodicZ: boolean } }
  | { CreateTile: { tile: Grid3dTile } }
  | { DeleteTile: { id: string } }
  | { ChangeTileWeight: { tileId: string; weight: Binary64 } }
  | { ChangeTileMedia: { tileId: string; media: Grid3dTileMedia } }
  | { CreateRule: { rule: Grid3dRule } }
  | { DeleteRule: { id: string } }
  | { PinCell: { pinned: Grid3dPinnedCell } }
  | { UnpinCell: { x: number; y: number; z: number } }
  | { MaskCell: { cell: Grid3dCell } }
  | { UnmaskCell: { x: number; y: number; z: number } }
  | { ChangeRule: { id: string; tileAId: string; tileBId: string; direction: Grid3dDirection; allowed: boolean } }
  | { ChangeTileLabel: { id: string; label?: string } }
  | { RenameTile: { id: string; newId: string } }
  | { ChangeSolver: Grid3dSolver }
  | { RestrictCell: { restricted: Grid3dRestrictedCell } }
  | { SetCellPins: { layout: string; first: number; pins: string } }
  | { ReplaceContent: { content: Grid3dContent } }
  | { UnrestrictCell: { x: number; y: number; z: number } };

/** 🏷️ The kebab-case spelling of every variant, in declaration order — the same roster the Rust
 * `KINDS` const and the oracle catalog declare. */
export const GRID3D_MUTATION_KINDS = [
  "change-seed",
  "resize-grid",
  "change-cell-sizes",
  "change-periodicity",
  "create-tile",
  "delete-tile",
  "change-tile-weight",
  "change-tile-media",
  "create-rule",
  "delete-rule",
  "pin-cell",
  "unpin-cell",
  "mask-cell",
  "unmask-cell",
  "change-rule",
  "change-tile-label",
  "rename-tile",
  "change-solver",
  "restrict-cell",
  "unrestrict-cell",
  "set-cell-pins",
  "replace-content",
] as const;

export type Grid3dMutationKind = (typeof GRID3D_MUTATION_KINDS)[number];

/** 🏷️ The semantic kind of one wire mutation. */
export function grid3dMutationKind(mutation: Grid3dMutation): Grid3dMutationKind {
  const variant = Object.keys(mutation)[0];
  const kebab = variant.replace(/([a-z0-9])([A-Z])/g, "$1-$2").toLowerCase();
  return kebab as Grid3dMutationKind;
}

/** 📐 Where a key belongs in an already-sorted collection — the twin of the Rust `ordered_index`. */
export function orderedIndex<T>(items: T[], key: string, itemKey: (item: T) => string): number {
  const at = items.findIndex((item) => itemKey(item) >= key);
  return at < 0 ? items.length : at;
}
