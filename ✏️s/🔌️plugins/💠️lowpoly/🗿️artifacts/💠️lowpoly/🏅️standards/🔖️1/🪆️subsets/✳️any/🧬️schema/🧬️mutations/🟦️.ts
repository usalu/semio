import type{LowpolyMeshDelta,LowpolyMeshAttribute,LowpolyMeshState}from"../🕸️mesh/🟦️.ts";
/** 🧬️ LowpolyMutation dispatch — real facet mirror of the Rust `🦀️.rs` sibling's
 * `LowpolyMutation` enum (`dsl::Mutations`-derived, twenty-one variants: nine object-lane verbs, a
 * create/delete pair for the `mesh` CHILD slot, six paint-layer verbs, one pixel edit, one paint stroke and three selection motions).
 * Untagged-by-variant-name on the wire (`serde`'s default externally-tagged enum representation —
 * `{ "MoveObject": { … } }`, confirmed against the committed `🧪️tests/…/🦠️mutation/🔣️.json`
 * fixtures across every mutation family), never a `{ mutation, payload }` envelope. */
import type { ArtifactRef } from "@semio-tech/framework/schema/artifact-reference";
import type { LowpolyGroup, LowpolyObject, LowpolyPaintLayer } from "../🟦️.ts";

/** 🖼️ One contiguous run of RGBA bytes written into a paint-layer pixel buffer at `offset`. */
export interface PixelRun {
  offset: number;
  /** 💾️ base64-encoded RGBA bytes */
  bytes: string;
}

/** 📍️ One vertex and where it stands. */
export interface LowpolyVertexPosition {
  vertex: number;
  position: [number, number, number];
}

export type LowpolyMutation =
  | { CreateObject: { index: number; object: LowpolyObject } }
  | { DeleteObject: { id: string } }
  | { ReorderObjects: { id: string; toIndex: number } }
  | { RenameObject: { id: string; newName: string } }
  | { ChangeObjectSmoothShading: { id: string; newSmoothShading: boolean } }
  | { MoveObject: { id: string; newPosition: [number, number, number] } }
  | { RotateObject: { id: string; newRotation: [number, number, number] } }
  | { ScaleObject: { id: string; newScale: [number, number, number] } }
  | { CreateMesh: { id: string; childId: string; target: ArtifactRef; meshWorkspace: string; meshState:LowpolyMeshState|null; base?: string } }
  | { DeleteMesh: { id: string } }
  | { InsertPaintLayer: { objectId: string; index: number; layer: LowpolyPaintLayer } }
  | { RemovePaintLayer: { objectId: string; index: number; layerId?: string } }
  | { RenamePaintLayer: { objectId: string; index: number; newName: string; layerId?: string } }
  | { ChangePaintLayerVisible: { objectId: string; index: number; newVisible: boolean; layerId?: string } }
  | { ChangePaintLayerOpacity: { objectId: string; index: number; newOpacity: number; layerId?: string } }
  | { ChangePaintLayerBlendMode: { objectId: string; index: number; newBlendMode: string; layerId?: string } }
  | { EditPaintLayer: { objectId: string; layerIndex: number; runs: PixelRun[]; layerId?: string } }
  | { ApplyPaintStroke: { objectId: string; layerIndex: number; eraser: boolean; color: [number, number, number]; radius: number; hardness: number; opacity: number; spacing: number; square: boolean; points: [number, number][]; layerId?: string; surface?: boolean } }
  | { ReorderPaintLayer: { objectId: string; index: number; newIndex: number; layerId?: string } }
  | { DuplicatePaintLayer: { objectId: string; index: number; newName: string; layerId?: string; newId?: string } }
  | { ResizePaintTexture: { objectId: string; size: number; smooth: boolean } }
  | { MoveSelection: { objectId: string; vertexIds: number[]; offset: [number, number, number]; topology?: string } }
  | { RotateSelection: { objectId: string; vertexIds: number[]; pivot: [number, number, number]; axis: [number, number, number]; angle: number; topology?: string } }
  | { ScaleSelection: { objectId: string; vertexIds: number[]; pivot: [number, number, number]; factor: [number, number, number]; topology?: string } }
  | { SetVertexPositions: { objectId: string; positions: LowpolyVertexPosition[]; channels: LowpolyMeshAttribute[]; topology?: string } }
  | { CreateGroup: { index: number; group: LowpolyGroup } }
  | { DeleteGroup: { id: string } }
  | { RenameGroup: { id: string; newName: string } }
  | { ChangeGroupMembers: { id: string; members: string[] } }
  | { SpliceMesh: { objectId: string; delta: LowpolyMeshDelta; base?: string } };

/** 🏷️ The exact wire tag (Rust enum variant name / `dsl::Mutations` `aggregateVariant`) of every
 * [`LowpolyMutation`] member, in declaration order — mirrors `🦀️.rs`'s `KINDS` intent one
 * level up (PascalCase tag, not the kebab-case `semanticKind`). */
export const LOWPOLY_MUTATION_TAGS = [
  "CreateObject",
  "DeleteObject",
  "ReorderObjects",
  "RenameObject",
  "ChangeObjectSmoothShading",
  "MoveObject",
  "RotateObject",
  "ScaleObject",
  "CreateMesh",
  "DeleteMesh",
  "InsertPaintLayer",
  "RemovePaintLayer",
  "RenamePaintLayer",
  "ChangePaintLayerVisible",
  "ChangePaintLayerOpacity",
  "ChangePaintLayerBlendMode",
  "EditPaintLayer",
  "ApplyPaintStroke",
  "ReorderPaintLayer",
  "DuplicatePaintLayer",
  "MoveSelection",
  "RotateSelection",
  "ScaleSelection",
  "SetVertexPositions",
  "CreateGroup",
  "DeleteGroup",
  "RenameGroup",
  "ChangeGroupMembers",
  "SpliceMesh",
  "ResizePaintTexture",
] as const;
