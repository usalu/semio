/** 🌱️ `create-scene` wire twin: the flat `Apply` payload `GltfCreateScenePayload` and the phase wire `CreateSceneMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireBoolean, gltfWireInteger, gltfWireObject, gltfWireOptional, gltfWireRequired, parseGltfScene, type GltfScene } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfCreateScenePayload {
  position: number;
  scene?: GltfScene;
  restoring?: boolean;
}

export type CreateSceneMutation = GltfApplyPhase<GltfCreateScenePayload>;

export const parseGltfCreateScenePayload = gltfWireObject<GltfCreateScenePayload>({ position: gltfWireRequired(gltfWireInteger(4294967295)), scene: gltfWireOptional(parseGltfScene), restoring: gltfWireOptional(gltfWireBoolean) });
export const parseCreateSceneMutation = gltfWireApplyPhase(parseGltfCreateScenePayload);
