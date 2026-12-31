/** 🧩️ Persisted omitted GLB chunk provenance mutation. */
import { gltfWireBoolean, gltfWireObject, gltfWireRequired } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";
export interface GltfChangeOmittedOpaqueGlbChunksPayload { value: boolean }
export type ChangeOmittedOpaqueGlbChunksMutation = GltfApplyPhase<GltfChangeOmittedOpaqueGlbChunksPayload>;
export const parseGltfChangeOmittedOpaqueGlbChunksPayload = gltfWireObject<GltfChangeOmittedOpaqueGlbChunksPayload>({ value: gltfWireRequired(gltfWireBoolean) });
export const parseChangeOmittedOpaqueGlbChunksMutation = gltfWireApplyPhase(parseGltfChangeOmittedOpaqueGlbChunksPayload);
