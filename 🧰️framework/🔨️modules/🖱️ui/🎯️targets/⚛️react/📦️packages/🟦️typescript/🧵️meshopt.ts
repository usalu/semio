import type { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { MeshoptDecoder } from "three/examples/jsm/libs/meshopt_decoder.module.js";

/** 🧩️ Enables the bundled mesh compression decoder for a GLTF loader. */
export function enableGltfMeshopt(loader: GLTFLoader): GLTFLoader { return loader.setMeshoptDecoder(MeshoptDecoder); }

/** 📦️ Decodes one validated glTF Meshopt view in the caller’s execution context. */
export async function decodeGltfMeshopt(source: Uint8Array, count: number, stride: number, mode: string, filter: string): Promise<Uint8Array> {
  await MeshoptDecoder.ready;
  const result = new Uint8Array(count * stride);
  MeshoptDecoder.decodeGltfBuffer(result, count, stride, source, mode, filter);
  return result;
}
