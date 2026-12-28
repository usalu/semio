/** 📝️ `change-camera` wire twin: the flat `Apply` payload `GltfChangeCameraPayload` and the phase wire `ChangeCameraMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { type GltfCameraProjection, gltfWireIndex, gltfWireNullable, gltfWireObject, gltfWireRequired, gltfWireString, parseGltfCameraProjection } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfChangeCameraPayload {
  camera: bigint;
  name: string | null;
  projection: GltfCameraProjection;
}

export type ChangeCameraMutation = GltfApplyPhase<GltfChangeCameraPayload>;

export const parseGltfChangeCameraPayload = gltfWireObject<GltfChangeCameraPayload>({ camera: gltfWireRequired(gltfWireIndex), name: gltfWireRequired(gltfWireNullable(gltfWireString)), projection: gltfWireRequired(parseGltfCameraProjection) });
export const parseChangeCameraMutation = gltfWireApplyPhase(parseGltfChangeCameraPayload);
