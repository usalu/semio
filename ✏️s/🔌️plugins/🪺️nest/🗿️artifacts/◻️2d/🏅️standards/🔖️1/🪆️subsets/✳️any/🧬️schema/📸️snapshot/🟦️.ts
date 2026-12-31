/** 🪺️ The persisted `s.nest.nest2d` document. */

/** A point in millimetres. */
export type Nest2dPoint = [number, number];

/** The persisted 2D nesting document. */
export interface Nest2dSnapshot {
  parts: Nest2dPart[];
  stock: Nest2dStock[];
  rules: Nest2dRules;
  placements: Nest2dPlacement[];
  waitingReservations: Nest2dInstanceKey[];
  linearResult?: Nest2dStoredLinearResult;
  linearStage?: Nest2dLinearResultStage;
}

/** One part to nest. */
export interface Nest2dPart {
  id: string;
  label?: string;
  outline: Nest2dContour;
  holes: Nest2dContour[];
  quantity: number;
  priority: number;
  value: number;
  orientation: Nest2dOrientation;
  mirrorable: boolean;
  grainDegrees?: number;
  material?: string;
  thickness?: number;
  spacing?: number;
  allowedStockIds: string[];
  group?: string;
  minimumGrade?: number;
}

/** A closed outline. */
export interface Nest2dContour {
  start: Nest2dPoint;
  segments: Nest2dSegment[];
}

/** One contour edge. */
export type Nest2dSegment = { Line: Nest2dLineSegment } | { Arc: Nest2dArcSegment } | { Cubic: Nest2dCubicSegment };

/** A straight edge to `to`. */
export interface Nest2dLineSegment {
  to: Nest2dPoint;
}

/** A circular arc to `to` with the DXF bulge. */
export interface Nest2dArcSegment {
  to: Nest2dPoint;
  bulge: number;
}

/** A cubic Bezier edge to `to`. */
export interface Nest2dCubicSegment {
  control1: Nest2dPoint;
  control2: Nest2dPoint;
  to: Nest2dPoint;
}

/** The rotations a part may take. */
export type Nest2dOrientation = "Fixed" | { Step: Nest2dStepOrientation } | { List: Nest2dListOrientation } | "Free";

/** Rotations in multiples of `degrees`. */
export interface Nest2dStepOrientation {
  degrees: number;
}

/** An explicit list of rotations. */
export interface Nest2dListOrientation {
  degrees: number[];
}

/** One kind of stock sheet. */
export interface Nest2dStock {
  id: string;
  label?: string;
  outline: Nest2dStockOutline;
  holes: Nest2dContour[];
  zones: Nest2dZone[];
  quantity: number;
  cost: number;
  material?: string;
  thickness?: number;
  grainDegrees?: number;
  remnant: boolean;
  margin: Nest2dMargin;
}

/** The outline of a stock piece. */
export type Nest2dStockOutline = { Rectangle: Nest2dRectangle } | { Contour: Nest2dContour };

/** A rectangular sheet. */
export interface Nest2dRectangle {
  width: number;
  height: number;
}

/** One marked area of a stock piece. */
export interface Nest2dZone {
  id: string;
  kind: Nest2dZoneKind;
  outline: Nest2dContour;
}

/** A defect or a quality area. */
export type Nest2dZoneKind = "Defect" | { Quality: Nest2dQualityZone };

/** A quality area; higher grades are better. */
export interface Nest2dQualityZone {
  grade: number;
}

/** The unusable border per side. */
export interface Nest2dMargin {
  left: number;
  right: number;
  top: number;
  bottom: number;
}

/** The nesting rules. */
export interface Nest2dLinearElement {
  partId: string;
  copy: number;
  start: Nest2dPoint;
  end: Nest2dPoint;
  pinnedDistance?: number;
}

export interface Nest2dLinearSnapshot {
  curve: Nest2dPoint[];
  elements: Nest2dLinearElement[];
  gap: number;
}

export interface Nest2dRules {
  spacing: number;
  kerf: number;
  objective: Nest2dObjective;
  partInHole: boolean;
  commonLine: boolean;
  guillotine: boolean;
  startCorner: Nest2dCorner;
  workLimit?: number;
  searchLanes?: number;
  curveTolerance?: number;
  linear?: Nest2dLinearSnapshot;
  seed: number;
}

/** What a solve optimises. */
export type Nest2dObjective = "MinimiseExtent" | "MinimiseCount" | "MinimiseCost" | "MaximiseValue";

/** The corner a layout grows from. */
export type Nest2dCorner = "BottomLeft" | "BottomRight" | "TopLeft" | "TopRight";

/** One placed copy. */
export interface Nest2dPlacement {
  partId: string;
  copy: number;
  stockId: string;
  stockCopy: number;
  pose: Nest2dPose;
  pinned: boolean;
}

/** Where a copy lies. */
export interface Nest2dPose {
  x: number;
  y: number;
  angle: number;
  mirrored: boolean;
}

/** One copy of one part. */
export interface Nest2dInstanceKey {
  partId: string;
  copy: number;
}

/** A rigid placement along the linear target. */
export interface Nest2dLinearPlacement {
  instance: Nest2dInstanceKey;
  distance: number;
  translation: Nest2dPoint;
  angle: number;
}

export interface Nest2dLinearResult {
  placements: Nest2dLinearPlacement[];
  unplaced: Nest2dInstanceKey[];
}

/** An accepted linear layout bound to its authored plan. */
export interface Nest2dStoredLinearResult {
  runId: string;
  source: string;
  result: Nest2dLinearResult;
}

/** A linear layout assembled before acceptance. */
export interface Nest2dLinearResultStage {
  runId: string;
  source: string;
  placementTotal: number;
  unplacedTotal: number;
  result: Nest2dLinearResult;
}

/** The document schema id. */
export const NEST_2D_DOCUMENT_SCHEMA = "s.nest.nest2d";
