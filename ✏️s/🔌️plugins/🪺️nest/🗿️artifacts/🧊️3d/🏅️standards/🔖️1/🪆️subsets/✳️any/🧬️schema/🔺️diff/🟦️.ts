/** 🔺️ The sparse delta of one `s.nest.nest3d` mutation: removed ids at their base index, inserted rows at their after index, moved ids and replaced rows. */

import type { Container3d, ContainerMetadata3d, ContainerShape3d, Obstacle, Shape3d, Part3d, PartMetadata3d, Placement3d, PlacementKey, Balance, Objective3d } from "../📸️snapshot/🟦️";

export interface Nest3dRows<Row, Patch = { row: Row | null }> {
  removed: { id: string; index: number }[];
  inserted: { index: number; row: Row }[];
  moved: { id: string; from: number; to: number }[];
  modified: { id: string; patch: Patch }[];
}

export type Rules3dEdit =
  | { kind: "clearance"; expected: number; replacement: number }
  | { kind: "objective"; expected: Objective3d; replacement: Objective3d }
  | { kind: "minSupportRatio"; expected: number; replacement: number }
  | { kind: "gravity"; expected: boolean; replacement: boolean }
  | { kind: "lifoUnload"; expected: boolean; replacement: boolean }
  | { kind: "noInterlocking"; expected: boolean; replacement: boolean }
  | { kind: "cavityNesting"; expected: boolean; replacement: boolean }
  | { kind: "workLimit"; expected: number | null; replacement: number | null }
  | { kind: "seed"; expected: number; replacement: number }
  | { kind: "targetVolume"; expected: number | null; replacement: number | null }
  | { kind: "searchLanes"; expected: number | null; replacement: number | null }
  | { kind: "stallRounds"; expected: number | null; replacement: number | null }
  | { kind: "balance"; expected: Balance | null; replacement: Balance | null }
  | { kind: "balanceX"; expected: number; replacement: number }
  | { kind: "balanceY"; expected: number; replacement: number };

export interface Rules3dPatch { edits: Rules3dEdit[] }

export interface Nest3dDiff {
  rules: Rules3dPatch | null;
  parts: Nest3dRows<Part3d, { row?: Part3d | null; shape?: Shape3d | null; metadata?: PartMetadata3d | null; quantity?: number | null; preserveQuantity?: boolean; preserveMetadata?: boolean }>;
  containers: Nest3dRows<Container3d, { row?: Container3d | null; shape?: ContainerShape3d | null; obstacles?: { id: string; before?: string; replacement?: Obstacle }[]; metadata?: ContainerMetadata3d | null; meshScale?: [number, number, number] | null; quantity?: number | null; preserveQuantity?: boolean; preserveMetadata?: boolean }>;
  placements: Nest3dRows<Placement3d>;
  waitingReservations: Nest3dRows<PlacementKey>;
}
