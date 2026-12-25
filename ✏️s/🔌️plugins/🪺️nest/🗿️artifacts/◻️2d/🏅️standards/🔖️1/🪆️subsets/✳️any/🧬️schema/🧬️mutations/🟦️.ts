/** 🧬️ The mutations of `s.nest.nest2d`. */
import type { Nest2dArcSegment, Nest2dContour, Nest2dCorner, Nest2dCubicSegment, Nest2dInstanceKey, Nest2dLineSegment, Nest2dListOrientation, Nest2dMargin, Nest2dObjective, Nest2dOrientation, Nest2dPart, Nest2dPlacement, Nest2dPose, Nest2dQualityZone, Nest2dRectangle, Nest2dRules, Nest2dSegment, Nest2dSnapshot, Nest2dStepOrientation, Nest2dStock, Nest2dStockOutline, Nest2dZone, Nest2dZoneKind } from "../📸️snapshot/🟦️.ts";

/** Adds one part at its canonical position. */
export interface Nest2dCreatePart {
  part: Nest2dPart;
}

/** Deletes one part together with its placements. */
export interface Nest2dDeletePart {
  id: string;
}

/** Replaces one part record; lowering the quantity drops the placements of the removed copies. */
export interface Nest2dChangePart {
  part: Nest2dPart;
}

/** Adds one stock piece at its canonical position. */
export interface Nest2dCreateStock {
  stock: Nest2dStock;
}

/** Deletes one stock piece together with the placements on it. */
export interface Nest2dDeleteStock {
  id: string;
}

/** Replaces one stock record; lowering the quantity drops the placements on the removed copies. */
export interface Nest2dChangeStock {
  stock: Nest2dStock;
}

/** Replaces the nesting rules. */
export interface Nest2dChangeRules {
  rules: Nest2dRules;
}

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

/** Every durable change, externally tagged. */
export type Nest2dMutation = { CreatePart: Nest2dCreatePart } | { DeletePart: Nest2dDeletePart } | { ChangePart: Nest2dChangePart } | { CreateStock: Nest2dCreateStock } | { DeleteStock: Nest2dDeleteStock } | { ChangeStock: Nest2dChangeStock } | { ChangeRules: Nest2dChangeRules } | { MovePlacements: Nest2dMovePlacements } | { SetPlacements: Nest2dSetPlacements } | { PinPlacements: Nest2dPinPlacements } | { UnpinPlacements: Nest2dUnpinPlacements } | { UnplacePlacements: Nest2dUnplacePlacements } | { ReplaceContent: Nest2dReplaceContent };

/** The kebab-case kinds in declaration order. */
export const NEST_2D_MUTATION_KINDS = ["create-part", "delete-part", "change-part", "create-stock", "delete-stock", "change-stock", "change-rules", "move-placements", "set-placements", "pin-placements", "unpin-placements", "unplace-placements", "replace-content"] as const;
