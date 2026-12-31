/** 🧬️ The thirteen `s.nest.nest3d` mutations, internally tagged by `mutation`. */

import type { Container3d, Obstacle, ContainerShape3d, Nest3dSnapshot, Part3d, Shape3d, Placement3d, PlacementKey } from "../📸️snapshot/🟦️";
import type { Rules3dEdit } from "../🔺️diff/🟦️";

export interface Nest3dCreatePart { mutation: "createPart"; part: Part3d; placements: Placement3d[]; reservations: PlacementKey[]; counterpartSources: string[] }
export interface Nest3dDeletePart { mutation: "deletePart"; id: string; expected?: Part3d; expectedPlacements?: Placement3d[]; expectedReservations?: PlacementKey[] }
/** 🔒️ The current part quantity is retained. */
export interface Nest3dChangePart { mutation: "changePart"; id: string; expected: Shape3d; shape: Shape3d }
export interface Nest3dCreateContainer { mutation: "createContainer"; container: Container3d; placements: Placement3d[]; counterpartSources: string[] }
export interface Nest3dDeleteContainer { mutation: "deleteContainer"; id: string; expected?: Container3d; expectedPlacements?: Placement3d[] }
/** 🔒️ The current container quantity is retained. */
export interface Nest3dChangeContainer { mutation: "changeContainer"; id: string; expected: ContainerShape3d; shape: ContainerShape3d }
export type Nest3dResizeContainer = { mutation: "resizeContainer"; id: string } & (
  | { expected: Extract<ContainerShape3d, { kind: "box" }>; shape: Extract<ContainerShape3d, { kind: "box" }> }
  | { expected: Extract<ContainerShape3d, { kind: "cylinder" }>; shape: Extract<ContainerShape3d, { kind: "cylinder" }> }
);
export interface Nest3dScaleMeshContainer { mutation: "scaleMeshContainer"; id: string; expectedSourceId: string; expectedScale: [number, number, number]; scale: [number, number, number] }
export interface Nest3dSetPartMetadata { mutation: "setPartMetadata"; id: string; expected: Omit<Part3d, "id" | "shape" | "quantity">; metadata: Omit<Part3d, "id" | "shape" | "quantity"> }
export interface Nest3dSetPartQuantity { mutation: "setPartQuantity"; id: string; expected: number; quantity: number; restore: Placement3d[]; restoreReservations: PlacementKey[]; expectedPruned?: Placement3d[]; expectedPrunedReservations?: PlacementKey[] }
export type CopyState3d = { kind: "waiting" } | { kind: "reserved" } | { kind: "placed"; placement: Placement3d };
export interface CopyStateChange { key: PlacementKey; expected: CopyState3d; replacement: CopyState3d }
export interface Nest3dChangeCopyStates { mutation: "changeCopyStates"; packingSource?: string; changes: CopyStateChange[]; partSources?: string[]; containerSources?: string[] }
export interface Nest3dSetContainerMetadata { mutation: "setContainerMetadata"; id: string; expected: Omit<Container3d, "id" | "shape" | "quantity" | "obstacles">; metadata: Omit<Container3d, "id" | "shape" | "quantity" | "obstacles"> }
export interface Nest3dSetContainerQuantity { mutation: "setContainerQuantity"; id: string; expected: number; quantity: number; restore: Placement3d[]; expectedPruned?: Placement3d[] }
export interface Nest3dChangeRules { mutation: "changeRules"; edit: Rules3dEdit }
export interface Nest3dChangePlacements { mutation: "changePlacements"; changes: Omit<Nest3dChangePlacement, "mutation">[] }
export interface Nest3dChangePlacement { mutation: "changePlacement"; expected?: Placement3d; replacement?: Placement3d }
export interface Nest3dMovePlacements { mutation: "movePlacements"; placements: Placement3d[] }
export interface Nest3dSetPlacements { mutation: "setPlacements"; placements: Placement3d[] }
export interface Nest3dPinPlacements { mutation: "pinPlacements"; keys: PlacementKey[] }
export interface Nest3dUnpinPlacements { mutation: "unpinPlacements"; keys: PlacementKey[] }
export interface Nest3dUnplacePlacements { mutation: "unplacePlacements"; keys: PlacementKey[] }
export interface Nest3dReplaceContent { mutation: "replaceContent"; content: Nest3dSnapshot }

export interface Nest3dChangeObstacle { mutation: "changeObstacle"; containerId: string; obstacleId: string; expected?: Obstacle; replacement?: Obstacle; before?: string }

export type Nest3dMutation =
  | Nest3dCreatePart
  | Nest3dDeletePart
  | Nest3dChangePart
  | Nest3dCreateContainer
  | Nest3dDeleteContainer
  | Nest3dChangeContainer
  | Nest3dResizeContainer
  | Nest3dScaleMeshContainer
  | Nest3dSetPartMetadata
  | Nest3dSetPartQuantity
  | Nest3dSetContainerQuantity
  | Nest3dSetContainerMetadata
  | Nest3dChangeCopyStates
  | Nest3dChangeObstacle
  | Nest3dChangeRules
  | Nest3dChangePlacement
  | Nest3dChangePlacements
  | Nest3dMovePlacements
  | Nest3dSetPlacements
  | Nest3dPinPlacements
  | Nest3dUnpinPlacements
  | Nest3dUnplacePlacements
  | Nest3dReplaceContent;

export const NEST3D_MUTATION_KINDS = ["create-part", "delete-part", "change-part", "create-container", "delete-container", "change-container", "change-rules", "move-placements", "set-placements", "pin-placements", "unpin-placements", "unplace-placements", "replace-content", "resize-container", "change-placement", "change-placements", "scale-mesh-container", "set-part-quantity", "set-part-metadata", "set-container-quantity", "set-container-metadata", "change-copy-states", "change-obstacle"] as const;
