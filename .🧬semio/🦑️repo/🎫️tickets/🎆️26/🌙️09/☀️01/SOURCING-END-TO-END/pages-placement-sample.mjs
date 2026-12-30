import { createHash } from "node:crypto";

/** 🔺 Creates an original asymmetric, double-sided triangle in the object's local frame. */
export function placementFixture() {
  const positions = [-0.4, -0.3, 0, 0.6, -0.2, 0, -0.2, 0.7, 0];
  const binary = Buffer.alloc(positions.length * 4);
  positions.forEach((value, index) => binary.writeFloatLE(value, index * 4));
  const gltf = {
    asset: { version: "2.0", generator: "semio placement browser fixture" },
    scene: 0,
    scenes: [{ nodes: [0] }],
    nodes: [{ mesh: 0 }],
    meshes: [{ primitives: [{ attributes: { POSITION: 0 }, material: 0 }] }],
    materials: [{ name: "Placement magenta", doubleSided: true, pbrMetallicRoughness: { baseColorFactor: [1, 0, 1, 1], metallicFactor: 0, roughnessFactor: 1 } }],
    buffers: [{ byteLength: binary.length }],
    bufferViews: [{ buffer: 0, byteOffset: 0, byteLength: binary.length, target: 34962 }],
    accessors: [{ bufferView: 0, byteOffset: 0, componentType: 5126, count: 3, type: "VEC3", min: [-0.4, -0.3, 0], max: [0.6, 0.7, 0] }],
  };
  const json = Buffer.from(JSON.stringify(gltf));
  const paddedJson = Buffer.alloc(Math.ceil(json.length / 4) * 4, 0x20);
  json.copy(paddedJson);
  const bytes = Buffer.alloc(12 + 8 + paddedJson.length + 8 + binary.length);
  bytes.writeUInt32LE(0x46546c67, 0);
  bytes.writeUInt32LE(2, 4);
  bytes.writeUInt32LE(bytes.length, 8);
  bytes.writeUInt32LE(paddedJson.length, 12);
  bytes.writeUInt32LE(0x4e4f534a, 16);
  paddedJson.copy(bytes, 20);
  const binaryHeader = 20 + paddedJson.length;
  bytes.writeUInt32LE(binary.length, binaryHeader);
  bytes.writeUInt32LE(0x004e4942, binaryHeader + 4);
  binary.copy(bytes, binaryHeader + 8);
  return { name: "placement.glb", mediaType: "model/gltf-binary", bytes, sha256: createHash("sha256").update(bytes).digest("hex") };
}
