/** 💡️ The result of the `s.nest.nest2d.solve` inference. */
import type { Nest2dInstanceKey, Nest2dPlacement } from "../📸️snapshot/🟦️.ts";

/** What a layout violates. */
export type Nest2dViolationKind = "Overlap" | "Spacing" | "OutsideStock" | "Defect" | "QualityZone" | "Rotation" | "Mirroring" | "Grain" | "Material" | "StockNotAllowed" | "Group" | "Guillotine" | "Duplicate" | "UnknownInstance" | "UnknownStock";

/** One violation. */
export interface Nest2dViolation {
  kind: Nest2dViolationKind;
  instances: Nest2dInstanceKey[];
}

/** The figures of one layout. */
export interface Nest2dMetrics {
  utilisation: number;
  usedStockCount: number;
  usedLength: number;
  placedCount: number;
  unplacedCount: number;
  cutLength: number;
  pierceCount: number;
}

/** The result of one solve. */
export interface Nest2dSolveResult {
  placements: Nest2dPlacement[];
  unplaced: Nest2dInstanceKey[];
  metrics: Nest2dMetrics;
  violations: Nest2dViolation[];
}

/** The inference id of the solve. */
export const NEST_2D_SOLVE_INFERENCE = "s.nest.nest2d.solve";
