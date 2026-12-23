import type {Binary64} from "@semio-tech/framework/value/ieee754";
/** 🧬️ Grid2dMutation — one discriminated-union member per `🧬️mutations/<slug>/` triad's payload.
 * Mirrors the Rust `🦀️.rs` sibling's `Grid2dMutation` enum, which carries `#[derive(dsl::Mutations)]`
 * with no enum-level tag attribute, so it serializes EXTERNALLY TAGGED:
 * `{ "<PascalCaseVariantName>": { ...payload fields } }`. Every leaf struct declares
 * `#[value(rename_all = "camelCase")]`, so payload keys are camelCase. */
import type { WfcAdjacencyRule2d, WfcDirection2d, WfcTile2d, WfcTileMedia2d, WfcTileSymmetry2d, WfcSolver2d, WfcPinnedCell2d, WfcCell2d, WfcRestrictedCell2d } from "../📸️snapshot/🟦️.ts";

export interface ChangeSolver extends WfcSolver2d {}

export interface ChangeTileSymmetry {
  id: string;
  symmetry: WfcTileSymmetry2d;
}

export interface ChangeSeed {
  seed: bigint;
}

export interface ResizeGrid {
  width: number;
  height: number;
}

export interface ChangeCellSize {
  cellWidth: Binary64;
  cellHeight: Binary64;
}

export interface ChangePeriodicity {
  periodicX: boolean;
  periodicY: boolean;
}

export interface CreateTile {
  tile: WfcTile2d;
}

export interface DeleteTile {
  id: string;
}

export interface ChangeTileWeight {
  id: string;
  weight: Binary64;
}

export interface ChangeTileMedia {
  id: string;
  media: WfcTileMedia2d;
}

export interface CreateRule {
  rule: WfcAdjacencyRule2d;
}

export interface DeleteRule {
  id: string;
}

export interface PinCell {
  x: number;
  y: number;
  tileId: string;
}

export interface WfcCellAssignment2d {
  x: number;
  y: number;
  pinned?: string;
  allowed?: string[];
  masked?: boolean;
}

export interface Grid2dContent { seed: bigint; solver: WfcSolver2d; width: number; height: number; cellWidth: Binary64; cellHeight: Binary64; periodicX: boolean; periodicY: boolean; tiles: WfcTile2d[]; rules: WfcAdjacencyRule2d[]; pinned: WfcPinnedCell2d[]; masked: WfcCell2d[]; restricted: WfcRestrictedCell2d[]; }
export interface ReplaceContent { content: Grid2dContent; }
export interface AssignCells {
  cells: WfcCellAssignment2d[];
}

export interface UnpinCell {
  x: number;
  y: number;
}

export interface MaskCell {
  x: number;
  y: number;
}

export interface UnmaskCell {
  x: number;
  y: number;
}

export interface ChangeTileLabel {
  id: string;
  label?: string;
}

export interface ChangeRule {
  id: string;
  direction: WfcDirection2d;
  allowed: boolean;
}

export type Grid2dMutation =
  | { ChangeSolver: ChangeSolver }
  | { ChangeTileSymmetry: ChangeTileSymmetry }
  | { ChangeSeed: ChangeSeed }
  | { ResizeGrid: ResizeGrid }
  | { ChangeCellSize: ChangeCellSize }
  | { ChangePeriodicity: ChangePeriodicity }
  | { CreateTile: CreateTile }
  | { DeleteTile: DeleteTile }
  | { ChangeTileWeight: ChangeTileWeight }
  | { ChangeTileMedia: ChangeTileMedia }
  | { CreateRule: CreateRule }
  | { DeleteRule: DeleteRule }
  | { PinCell: PinCell }
  | { UnpinCell: UnpinCell }
  | { MaskCell: MaskCell }
  | { UnmaskCell: UnmaskCell }
  | { ChangeTileLabel: ChangeTileLabel }
  | { ChangeRule: ChangeRule }
  | { AssignCells: AssignCells }
  | { ReplaceContent: ReplaceContent };

/** 🏷️ The kebab-case spelling of every variant, in declaration order. */
export const GRID2D_MUTATION_KINDS = [
  "change-solver",
  "change-tile-symmetry",
  "change-seed",
  "resize-grid",
  "change-cell-size",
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
  "change-tile-label",
  "change-rule",
  "assign-cells",
  "replace-content",
] as const;
