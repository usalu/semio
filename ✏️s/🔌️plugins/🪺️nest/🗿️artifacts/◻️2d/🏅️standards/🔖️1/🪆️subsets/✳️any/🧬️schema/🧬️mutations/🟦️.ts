/** 🧬️ The mutations of `s.nest.nest2d`. */
import type { Nest2dArcSegment, Nest2dContour, Nest2dCorner, Nest2dCubicSegment, Nest2dInstanceKey, Nest2dLineSegment, Nest2dLinearSnapshot, Nest2dLinearElement, Nest2dLinearPlacement, Nest2dStoredLinearResult, Nest2dListOrientation, Nest2dMargin, Nest2dObjective, Nest2dOrientation, Nest2dPart, Nest2dPlacement, Nest2dPose, Nest2dQualityZone, Nest2dRectangle, Nest2dRules, Nest2dSegment, Nest2dSnapshot, Nest2dStepOrientation, Nest2dStock, Nest2dStockOutline, Nest2dZone, Nest2dZoneKind } from "../📸️snapshot/🟦️.ts";
import type { ContourAnchorEdit } from "../🔺️diff/🟦️.ts";

/** Adds one part at its canonical position. */
export interface Nest2dCreatePart {
  part: Nest2dPart;
  placements: Nest2dPlacement[];
  reservations: Nest2dInstanceKey[];
  counterpartSources: string[];
}

/** Deletes one part together with its placements. */
export interface Nest2dDeletePart {
  id: string;
  expected?: Nest2dPart;
  expectedPlacements?: Nest2dPlacement[];
  expectedReservations?: Nest2dInstanceKey[];
}

/** One guarded part field transition. */
export type Nest2dPartFieldEdit =
  | { kind: "label"; expected: string | null; replacement: string | null }
  | { kind: "outline"; expected: Nest2dContour; replacement: Nest2dContour }
  | { kind: "holes"; expected: Nest2dContour[]; replacement: Nest2dContour[] }
  | { kind: "priority"; expected: number; replacement: number }
  | { kind: "value"; expected: number; replacement: number }
  | { kind: "orientation"; expected: Nest2dOrientation; replacement: Nest2dOrientation }
  | { kind: "mirrorable"; expected: boolean; replacement: boolean }
  | { kind: "grainDegrees"; expected: number | null; replacement: number | null }
  | { kind: "material"; expected: string | null; replacement: string | null }
  | { kind: "thickness"; expected: number | null; replacement: number | null }
  | { kind: "spacing"; expected: number | null; replacement: number | null }
  | { kind: "allowedStockIds"; expected: string[]; replacement: string[] }
  | { kind: "group"; expected: string | null; replacement: string | null }
  | { kind: "minimumGrade"; expected: number | null; replacement: number | null };

export interface Nest2dChangePart { id: string; edit: Nest2dPartFieldEdit; }

/** 🔢️ Guarded part quantity and atomic placement restoration. */
export interface Nest2dSetPartQuantity { id: string; expected: number; quantity: number; restore: Nest2dPlacement[]; restoreReservations: Nest2dInstanceKey[]; expectedPruned?: Nest2dPlacement[]; expectedPrunedReservations?: Nest2dInstanceKey[]; }

/** Adds one stock piece at its canonical position. */
export interface Nest2dCreateStock {
  stock: Nest2dStock;
  placements: Nest2dPlacement[];
  counterpartSources: string[];
}

/** Deletes one stock piece together with the placements on it. */
export interface Nest2dDeleteStock {
  id: string;
  expected?: Nest2dStock;
  expectedPlacements?: Nest2dPlacement[];
}

/** One guarded stock field transition. */
export type Nest2dStockFieldEdit =
  | { kind: "label"; expected: string | null; replacement: string | null }
  | { kind: "outline"; expected: Nest2dStockOutline; replacement: Nest2dStockOutline }
  | { kind: "holes"; expected: Nest2dContour[]; replacement: Nest2dContour[] }
  | { kind: "zones"; expected: Nest2dZone[]; replacement: Nest2dZone[] }
  | { kind: "cost"; expected: number; replacement: number }
  | { kind: "material"; expected: string | null; replacement: string | null }
  | { kind: "thickness"; expected: number | null; replacement: number | null }
  | { kind: "grainDegrees"; expected: number | null; replacement: number | null }
  | { kind: "remnant"; expected: boolean; replacement: boolean }
  | { kind: "marginLeft"; expected: number; replacement: number }
  | { kind: "marginRight"; expected: number; replacement: number }
  | { kind: "marginTop"; expected: number; replacement: number }
  | { kind: "marginBottom"; expected: number; replacement: number };

export interface Nest2dChangeStock { id: string; edit: Nest2dStockFieldEdit; }

/** 🔢️ Guarded stock quantity and atomic placement restoration. */
export interface Nest2dSetStockQuantity { id: string; expected: number; quantity: number; restore: Nest2dPlacement[]; restoreReservations: Nest2dInstanceKey[]; expectedPruned?: Nest2dPlacement[]; expectedPrunedReservations?: Nest2dInstanceKey[]; }

/** One guarded rule field. */
export type Nest2dRuleFieldEdit =
  | { kind: "spacing"; expected: number; replacement: number }
  | { kind: "kerf"; expected: number; replacement: number }
  | { kind: "objective"; expected: Nest2dObjective; replacement: Nest2dObjective }
  | { kind: "partInHole"; expected: boolean; replacement: boolean }
  | { kind: "commonLine"; expected: boolean; replacement: boolean }
  | { kind: "guillotine"; expected: boolean; replacement: boolean }
  | { kind: "startCorner"; expected: Nest2dCorner; replacement: Nest2dCorner }
  | { kind: "workLimit"; expected: number | null; replacement: number | null }
  | { kind: "seed"; expected: number; replacement: number }
  | { kind: "searchLanes"; expected: number | null; replacement: number | null }
  | { kind: "curveTolerance"; expected: number | null; replacement: number | null }
  | { kind: "linear"; expected: Nest2dLinearSnapshot | null; replacement: Nest2dLinearSnapshot | null };

export interface Nest2dChangeRules { edit: Nest2dRuleFieldEdit; }

/** Atomically replaces a matching linear plan. */
/** Guarded compact stock contour anchor transition. */
export interface Nest2dMoveStockAnchor { id: string; source: string; edit: ContourAnchorEdit }

export interface Nest2dResizeStock {
  id: string;
  expected: Nest2dRectangle;
  rectangle: Nest2dRectangle;
}

/** 🔢️ Consecutive authored Curve rows at their positions in the larger plan. */
export interface Nest2dLinearQuantityRun { index: number; firstCopy: number; count: number; start: [number, number]; end: [number, number] }
/** 🔢️ A guarded, reversible Curve group quantity transition. */
export interface Nest2dSetLinearGroupQuantity { id: string; expected: number; quantity: number; expectedTotal: number; template: Nest2dLinearElement; runs: Nest2dLinearQuantityRun[] }

export interface Nest2dChangeLinear {
  expected: Nest2dLinearSnapshot;
  replacement: Nest2dLinearSnapshot;
}

/** 🧷️ Atomically replaces a matching placement; an absent side means the copy is unplaced. */
export type Nest2dChangePlacement = { expected: Nest2dPlacement; replacement?: Nest2dPlacement } | { expected?: never; replacement: Nest2dPlacement };

/** 🧷️ Atomically changes guarded placements. */
export interface Nest2dChangePlacements { changes: Nest2dChangePlacement[]; }
export type Nest2dCopyState = { kind: "waiting" } | { kind: "reserved" } | { kind: "placed"; placement: Nest2dPlacement };
export interface Nest2dCopyStateChange { key: Nest2dInstanceKey; expected: Nest2dCopyState; replacement: Nest2dCopyState; }
export interface Nest2dChangeCopyStates { changes: Nest2dCopyStateChange[]; partSources?: string[] | null; stockSources?: string[] | null; }

/** Places or moves the listed copies, each upserted by `(partId, copy)`. */
export interface Nest2dMovePlacements {
  placements: Nest2dPlacement[];
}

/** Replaces the whole placement list; accepting a solver run emits one of these. */
export interface Nest2dSetPlacements {
  placements: Nest2dPlacement[];
}

/** Pins placed copies so no solver moves them. */
export interface Nest2dPinPlacements {
  keys: Nest2dInstanceKey[];
}

/** Releases pinned copies. */
export interface Nest2dUnpinPlacements {
  keys: Nest2dInstanceKey[];
}

/** Takes copies off the sheets. */
export interface Nest2dUnplacePlacements {
  keys: Nest2dInstanceKey[];
}

/** Replaces the whole document; used by imports. */
export interface Nest2dReplaceContent {
  snapshot: Nest2dSnapshot;
}

export interface Nest2dBeginLinearResult { runId: string; source: string; placements: number; unplaced: number; }
export interface Nest2dAppendLinearResult { runId: string; source: string; placementOffset: number; unplacedOffset: number; placements: Nest2dLinearPlacement[]; unplaced: Nest2dInstanceKey[]; }
export interface Nest2dSealLinearResult { runId: string; source: string; }

export interface Nest2dClearLinearStage { runId: string; source: string; }
export interface Nest2dTruncateLinearStage { runId: string; source: string; placementOffset: number; unplacedOffset: number; expectedPlacements: number; expectedUnplaced: number; expectedTail: string; }
export interface Nest2dUnsealLinearResult { runId: string; source: string; previous: Nest2dStoredLinearResult | null; expectedResult: string; }

/** Every durable change, externally tagged. */
export type Nest2dMutation = { CreatePart: Nest2dCreatePart } | { DeletePart: Nest2dDeletePart } | { ChangePart: Nest2dChangePart } | { SetPartQuantity: Nest2dSetPartQuantity } | { CreateStock: Nest2dCreateStock } | { DeleteStock: Nest2dDeleteStock } | { ChangeStock: Nest2dChangeStock } | { SetStockQuantity: Nest2dSetStockQuantity } | { ChangeRules: Nest2dChangeRules } | { ChangeLinear: Nest2dChangeLinear } | { SetLinearGroupQuantity: Nest2dSetLinearGroupQuantity } | { BeginLinearResult: Nest2dBeginLinearResult } | { AppendLinearResult: Nest2dAppendLinearResult } | { SealLinearResult: Nest2dSealLinearResult } | { ClearLinearStage: Nest2dClearLinearStage } | { TruncateLinearStage: Nest2dTruncateLinearStage } | { UnsealLinearResult: Nest2dUnsealLinearResult } | { ResizeStock: Nest2dResizeStock } | { MoveStockAnchor: Nest2dMoveStockAnchor } | { ChangePlacement: Nest2dChangePlacement } | { ChangePlacements: Nest2dChangePlacements } | { ChangeCopyStates: Nest2dChangeCopyStates } | { MovePlacements: Nest2dMovePlacements } | { SetPlacements: Nest2dSetPlacements } | { PinPlacements: Nest2dPinPlacements } | { UnpinPlacements: Nest2dUnpinPlacements } | { UnplacePlacements: Nest2dUnplacePlacements } | { ReplaceContent: Nest2dReplaceContent };

/** The kebab-case kinds in declaration order. */
export const NEST_2D_MUTATION_KINDS = ["create-part", "delete-part", "change-part", "set-part-quantity", "create-stock", "delete-stock", "change-stock", "set-stock-quantity", "change-rules", "change-linear", "begin-linear-result", "append-linear-result", "seal-linear-result", "clear-linear-stage", "truncate-linear-stage", "unseal-linear-result", "resize-stock", "change-placement", "change-placements", "move-placements", "set-placements", "pin-placements", "unpin-placements", "unplace-placements", "replace-content"] as const;
