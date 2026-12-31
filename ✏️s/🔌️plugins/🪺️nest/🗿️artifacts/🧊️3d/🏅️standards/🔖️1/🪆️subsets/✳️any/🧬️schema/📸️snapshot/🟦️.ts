/** 🧊️ The persisted `s.nest.nest3d` document. Millimetres, kilograms, z up; `world = rotate(q, local) + (x, y, z)`. */

export const NEST3D_DOCUMENT_SCHEMA = "s.nest.nest3d";

export type Vector3 = [number, number, number];
export type Quaternion = [number, number, number, number];

export interface Color {
  r: number;
  g: number;
  b: number;
  a: number;
}

export interface MeshChild {
  childId: string;
  target: { artifactId: string; dialect: { artifactKind: string; standard: string; subset: string } };
}

export type Shape3d =
  | { kind: "box"; width: number; depth: number; height: number }
  | { kind: "mesh"; positions: number[]; indices: number[] }
  | { kind: "meshChild"; child: MeshChild };

export type ContainerShape3d =
  | { kind: "box"; width: number; depth: number; height: number }
  | { kind: "cylinder"; radius: number; height: number }
  | { kind: "mesh"; positions: number[]; indices: number[]; sourceId: string; scale: Vector3 }
  | { kind: "meshChild"; child: MeshChild; scale: [number, number, number] };

export type Orientation3d = "Fixed" | "Upright" | "Quarter" | "Free" | { List: { quaternions: Quaternion[] } };

export interface Part3d {
  id: string;
  label?: string;
  shape: Shape3d;
  quantity: number;
  priority?: number;
  value?: number;
  mass?: number;
  centreOfMass?: Vector3;
  orientation?: Orientation3d;
  stackable?: boolean;
  maxLoad?: number;
  fragile?: boolean;
  group?: string;
  unloadOrder?: number;
  clearance?: number;
  allowedContainerIds?: string[];
  material?: string;
  color?: Color;
}

export type PartMetadata3d = Omit<Part3d, "id" | "shape" | "quantity">;

export interface Obstacle {
  id: string;
  x: number;
  y: number;
  z: number;
  width: number;
  depth: number;
  height: number;
}

export type LoadingSide = "PlusX" | "MinusX" | "PlusY" | "MinusY" | "Top";

export interface Container3d {
  id: string;
  label?: string;
  shape: ContainerShape3d;
  obstacles?: Obstacle[];
  quantity: number;
  cost?: number;
  maxMass?: number;
  wallClearance?: number;
  loadingSide?: LoadingSide;
  material?: string;
}

export type ContainerMetadata3d = Omit<Container3d, "id" | "shape" | "quantity" | "obstacles">;

export type Objective3d = "MinimiseExtent" | "MinimiseCount" | "MinimiseCost" | "MaximiseValue" | "SubsetSum";

export interface Balance {
  maxOffsetX: number;
  maxOffsetY: number;
}

export interface Rules3d {
  clearance: number;
  objective: Objective3d;
  minSupportRatio: number;
  gravity: boolean;
  balance?: Balance;
  lifoUnload: boolean;
  noInterlocking: boolean;
  cavityNesting: boolean;
  workLimit?: number;
  targetVolume?: number;
  searchLanes?: number;
  stallRounds?: number;
  seed: number;
}

export interface Pose3d {
  x: number;
  y: number;
  z: number;
  qx: number;
  qy: number;
  qz: number;
  qw: number;
}

export interface PlacementKey {
  partId: string;
  copy: number;
}

export interface Placement3d extends PlacementKey {
  containerId: string;
  containerCopy: number;
  pose: Pose3d;
  pinned: boolean;
}

export interface Nest3dSnapshot {
  parts: Part3d[];
  containers: Container3d[];
  rules: Rules3d;
  placements: Placement3d[];
  waitingReservations: PlacementKey[];
}
