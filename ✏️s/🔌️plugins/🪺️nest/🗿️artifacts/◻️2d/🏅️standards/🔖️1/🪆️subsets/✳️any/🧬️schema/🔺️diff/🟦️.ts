/** 🔺️ The sparse delta of the `s.nest.nest2d` mutations. */
import type { Nest2dContour, Nest2dInstanceKey, Nest2dLinearPlacement, Nest2dLinearSnapshot, Nest2dObjective, Nest2dCorner, Nest2dMargin, Nest2dOrientation, Nest2dPart, Nest2dPlacement, Nest2dPose, Nest2dRules, Nest2dStoredLinearResult, Nest2dLinearResultStage, Nest2dStock, Nest2dStockOutline, Nest2dZone } from "../📸️snapshot/🟦️.ts";

/** Independent rule field replacements. */
export interface Nest2dRulesPatch {
  spacing?: number | null;
  kerf?: number | null;
  objective?: Nest2dObjective | null;
  partInHole?: boolean | null;
  commonLine?: boolean | null;
  guillotine?: boolean | null;
  startCorner?: Nest2dCorner | null;
  workLimit?: { value?: number | null } | null;
  seed?: number | null;
  searchLanes?: { value?: number | null } | null;
  curveTolerance?: { value?: number | null } | null;
  linear?: { value?: Nest2dLinearSnapshot | null } | null;
}

/** The sparse delta of mutations. */
export interface Nest2dDiff {
  rules?: Nest2dRulesPatch | null;
  linearResult?: { value?: Nest2dStoredLinearResult | null } | null;
  linearStage?: { value?: Nest2dLinearResultStage | null } | null;
  linearStageEdits?: Nest2dLinearStageEdit[];
  parts: Nest2dPartsDelta;
  stock: Nest2dStockDelta;
  placements: Nest2dPlacementsDelta;
  waitingReservations: Nest2dReservationsDelta;
}

/** A checked splice at the end of each staged result collection. */
export interface Nest2dLinearStageEdit {
  runId: string;
  source: string;
  placementOffset: number;
  unplacedOffset: number;
  removePlacements: number;
  removeUnplaced: number;
  placements: Nest2dLinearPlacement[];
  unplaced: Nest2dInstanceKey[];
}

/** Row delta over the parts. */
export interface Nest2dPartsDelta {
  removed: Nest2dPartsRemoval[];
  inserted: Nest2dPartsInsertion[];
  moved: Nest2dPartsRelocation[];
  modified: Nest2dPartsModification[];
}

/** Removal of a part row. */
export interface Nest2dPartsRemoval {
  id: string;
  index: number;
}

/** Insertion of a part row. */
export interface Nest2dPartsInsertion {
  index: number;
  row: Nest2dPart;
}

/** Relocation of a part row. */
export interface Nest2dPartsRelocation {
  id: string;
  from: number;
  to: number;
}

/** Modification of a part row. */
export interface Nest2dPartsModification {
  id: string;
  patch: Nest2dPartPatch;
}

/** Field patch over one part. */
export interface Nest2dPartPatch {
  outline?: Nest2dContour | null;
  holes?: Nest2dContour[] | null;
  quantity?: number | null;
  priority?: number | null;
  value?: number | null;
  orientation?: Nest2dOrientation | null;
  mirrorable?: boolean | null;
  allowedStockIds?: string[] | null;
  label?: Nest2dOptionalText | null;
  grainDegrees?: Nest2dOptionalNumber | null;
  material?: Nest2dOptionalText | null;
  thickness?: Nest2dOptionalNumber | null;
  spacing?: Nest2dOptionalNumber | null;
  group?: Nest2dOptionalText | null;
  minimumGrade?: Nest2dOptionalGrade | null;
}

/** An optional value set or cleared. */
export interface Nest2dOptionalText {
  value?: string | null;
}

/** An optional value set or cleared. */
export interface Nest2dOptionalNumber {
  value?: number | null;
}

/** An optional value set or cleared. */
export interface Nest2dOptionalGrade {
  value?: number | null;
}

/** Row delta over the stock. */
export interface Nest2dStockDelta {
  removed: Nest2dStockRemoval[];
  inserted: Nest2dStockInsertion[];
  moved: Nest2dStockRelocation[];
  modified: Nest2dStockModification[];
}

/** Removal of a stock row. */
export interface Nest2dStockRemoval {
  id: string;
  index: number;
}

/** Insertion of a stock row. */
export interface Nest2dStockInsertion {
  index: number;
  row: Nest2dStock;
}

/** Relocation of a stock row. */
export interface Nest2dStockRelocation {
  id: string;
  from: number;
  to: number;
}

/** Modification of a stock row. */
export interface Nest2dStockModification {
  id: string;
  patch: Nest2dStockPatch;
}

/** Field patch over one stock. */
/** Exact observed and replacement point. */
export interface ContourPointChange { expected: [number, number]; replacement: [number, number] }
/** One anchor and optional adjacent cubic-control transitions. */
export interface ContourAnchorEdit { anchor: number; point: ContourPointChange; incoming?: ContourPointChange; outgoing?: ContourPointChange }

export type Nest2dMarginPatch = Partial<{ [Side in keyof Nest2dMargin]: number | null }>;

export interface Nest2dStockPatch {
  contourEdits?: ContourAnchorEdit[];
  outline?: Nest2dStockOutline | null;
  holes?: Nest2dContour[] | null;
  zones?: Nest2dZone[] | null;
  quantity?: number | null;
  cost?: number | null;
  remnant?: boolean | null;
  margin?: Nest2dMarginPatch | null;
  label?: Nest2dOptionalText | null;
  material?: Nest2dOptionalText | null;
  thickness?: Nest2dOptionalNumber | null;
  grainDegrees?: Nest2dOptionalNumber | null;
}

/** Row delta over the placements. */
export interface Nest2dPlacementsDelta {
  removed: Nest2dPlacementsRemoval[];
  inserted: Nest2dPlacementsInsertion[];
  moved: Nest2dPlacementsRelocation[];
  modified: Nest2dPlacementsModification[];
}

/** Removal of a placement row. */
export interface Nest2dPlacementsRemoval {
  id: string;
  index: number;
}

/** Insertion of a placement row. */
export interface Nest2dPlacementsInsertion {
  index: number;
  row: Nest2dPlacement;
}

/** Relocation of a placement row. */
export interface Nest2dPlacementsRelocation {
  id: string;
  from: number;
  to: number;
}

/** Modification of a placement row. */
export interface Nest2dPlacementsModification {
  id: string;
  patch: Nest2dPlacementPatch;
}

/** Field patch over one placement. */
export interface Nest2dPlacementPatch {
  stockId?: string | null;
  stockCopy?: number | null;
  pose?: Nest2dPose | null;
  pinned?: boolean | null;
}

export interface Nest2dReservationsDelta {
  removed: Nest2dReservationsRemoval[];
  inserted: Nest2dReservationsInsertion[];
  moved: Nest2dReservationsRelocation[];
  modified: Nest2dReservationsModification[];
}

export interface Nest2dReservationsRemoval {
  id: string;
  index: number;
}

export interface Nest2dReservationsInsertion {
  index: number;
  row: Nest2dInstanceKey;
}

export interface Nest2dReservationsRelocation {
  id: string;
  from: number;
  to: number;
}

export interface Nest2dReservationsModification {
  id: string;
  patch: Nest2dReservationPatch;
}

export interface Nest2dReservationPatch {
  partId?: string | null;
  copy?: number | null;
}
