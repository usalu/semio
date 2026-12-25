/** 🧬️ The thirteen `s.nest.nest3d` mutations, internally tagged by `mutation`. */

import type { Container3d, Nest3dSnapshot, Part3d, Placement3d, PlacementKey, Rules3d } from "../📸️snapshot/🟦️";

export interface Nest3dCreatePart { mutation: "createPart"; part: Part3d }
export interface Nest3dDeletePart { mutation: "deletePart"; id: string }
export interface Nest3dChangePart { mutation: "changePart"; part: Part3d }
export interface Nest3dCreateContainer { mutation: "createContainer"; container: Container3d }
export interface Nest3dDeleteContainer { mutation: "deleteContainer"; id: string }
export interface Nest3dChangeContainer { mutation: "changeContainer"; container: Container3d }
export interface Nest3dChangeRules { mutation: "changeRules"; rules: Rules3d }
export interface Nest3dMovePlacements { mutation: "movePlacements"; placements: Placement3d[] }
export interface Nest3dSetPlacements { mutation: "setPlacements"; placements: Placement3d[] }
export interface Nest3dPinPlacements { mutation: "pinPlacements"; keys: PlacementKey[] }
export interface Nest3dUnpinPlacements { mutation: "unpinPlacements"; keys: PlacementKey[] }
export interface Nest3dUnplacePlacements { mutation: "unplacePlacements"; keys: PlacementKey[] }
export interface Nest3dReplaceContent { mutation: "replaceContent"; content: Nest3dSnapshot }

export type Nest3dMutation =
  | Nest3dCreatePart
  | Nest3dDeletePart
  | Nest3dChangePart
  | Nest3dCreateContainer
  | Nest3dDeleteContainer
  | Nest3dChangeContainer
  | Nest3dChangeRules
  | Nest3dMovePlacements
  | Nest3dSetPlacements
  | Nest3dPinPlacements
  | Nest3dUnpinPlacements
  | Nest3dUnplacePlacements
  | Nest3dReplaceContent;

export const NEST3D_MUTATION_KINDS = ["create-part", "delete-part", "change-part", "create-container", "delete-container", "change-container", "change-rules", "move-placements", "set-placements", "pin-placements", "unpin-placements", "unplace-placements", "replace-content"] as const;
