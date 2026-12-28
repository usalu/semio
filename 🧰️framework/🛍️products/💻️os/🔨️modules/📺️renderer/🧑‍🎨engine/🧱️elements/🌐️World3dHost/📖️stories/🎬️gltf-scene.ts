/** 🎬️ A scene as the glTF viewport publishes one, written by hand: typed mesh bodies, materials and a picture on the
 * records, instance matrices, and a rig with a skin, a morph target, two lights and a camera. Z is up.
 *
 * 🧱️ Child module of {@link ./🧪️.story.tsx | the World3dHost stories}.
 */
const encode = (array: Float32Array | Uint32Array): string => btoa(String.fromCharCode(...new Uint8Array(array.buffer)));
const f32 = (values: readonly number[]) => ({ f32: encode(Float32Array.from(values)) });
const u32 = (values: readonly number[]) => ({ u32: encode(Uint32Array.from(values)) });

const CHECKER = "iVBORw0KGgoAAAANSUhEUgAAAAgAAAAICAIAAABLbSncAAAAGUlEQVR4nGPQiDrxrEIDk2TAKgokGQalDgAulVoBmCptewAAAABJRU5ErkJggg==";

const move = (x: number, y: number, z: number) => [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, x, y, z, 1];
const node = (parent: number, translation: readonly number[], rotation: readonly number[] = [0, 0, 0, 1], weights: readonly number[] = []) => ({ id: "", parent, translation, rotation, scale: [1, 1, 1], weights });

const MESHES = [
  { id: "image-0", image: { mime: "image/png", base64: CHECKER } },
  {
    id: "mesh-0-0",
    data: { positions: f32([-0.3, 0, 0, 0.3, 0, 0, -0.3, 0, 1, 0.3, 0, 1, -0.3, 0, 2, 0.3, 0, 2]), indices: u32([0, 1, 3, 0, 3, 2, 2, 3, 5, 2, 5, 4]), joints: u32([0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0]), weights: f32([1, 0, 0, 0, 1, 0, 0, 0, 0.5, 0.5, 0, 0, 0.5, 0.5, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0]) },
    material: { baseColor: [0.8, 0.2, 0.2, 1], metallic: 0, roughness: 0.6, doubleSided: true },
  },
  {
    id: "mesh-1-0",
    data: { positions: f32([-0.6, -0.6, 0, 0.6, -0.6, 0, 0.6, 0.6, 0, -0.6, 0.6, 0, 0, 0, 0.4]), indices: u32([0, 1, 4, 1, 2, 4, 2, 3, 4, 3, 0, 4]), morphs: [{ positions: f32([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1.2]) }] },
    material: { baseColor: [0.2, 0.6, 0.3, 1], metallic: 0.2, roughness: 0.4, clearcoat: 1, doubleSided: true },
  },
  {
    id: "mesh-2-0",
    data: { positions: f32([-0.6, 0, 0, 0.6, 0, 0, 0.6, 0, 1.2, -0.6, 0, 1.2]), indices: u32([0, 1, 2, 0, 2, 3]), uvs: f32([0, 1, 1, 1, 1, 0, 0, 0]) },
    material: { baseColor: [1, 1, 1, 1], metallic: 0, roughness: 0.8, baseColorTexture: "image-0", textureSamplers: { baseColorTexture: { magFilter: 9728 } }, doubleSided: true },
  },
];

const INSTANCES = [
  { id: "node-0-0", meshId: "mesh-0-0", matrix: move(-2, 0, 0), interactionId: "node-0", label: "Skin" },
  { id: "node-3-0", meshId: "mesh-1-0", matrix: move(0, 0, 0), interactionId: "node-3", label: "Morph" },
  { id: "node-4-0", meshId: "mesh-2-0", matrix: move(2, 0, 0), interactionId: "node-4", label: "Texture" },
];

const channel = (target: number, path: string, times: readonly number[], values: readonly number[]) => ({ node: target, path, interpolation: "LINEAR", times: f32(times), values: f32(values) });
const HALF = Math.SQRT1_2;

const RIG = {
  nodes: [node(-1, [-2, 0, 0]), node(-1, [-2, 0, 0]), node(1, [0, 0, 1]), node(-1, [0, 0, 0], [0, 0, 0, 1], [0]), node(-1, [2, 0, 0]), node(-1, [0, 0, 4], [0.3826834323650898, 0, 0, 0.9238795325112867]), node(-1, [1, -2, 2]), node(-1, [0, -7, 1.5], [HALF, 0, 0, HALF])].map((entry, at) => ({ ...entry, id: `node-${at}` })),
  frame: move(0, 0, 0),
  skins: [{ joints: [1, 2], inverseBind: f32([...move(0, 0, 0), ...move(0, 0, -1)]) }],
  bindings: [{ instance: "node-0-0", node: 0, skin: 0 }],
  clips: [
    { id: "animation-0", name: "Bend", channels: [channel(2, "rotation", [0, 1, 2], [0, 0, 0, 1, HALF, 0, 0, HALF, 0, 0, 0, 1])] },
    { id: "animation-1", name: "Morph and turn", channels: [channel(3, "weights", [0, 1, 2], [0, 1, 0]), channel(4, "rotation", [0, 1, 2], [0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, -1])] },
  ],
  lights: [
    { node: 5, type: "directional", color: [1, 0.95, 0.9], intensity: 1.5 },
    { node: 6, type: "point", color: [0.4, 0.6, 1], intensity: 20 },
  ],
  cameras: [{ node: 7, id: "camera-0", name: "Front", type: "perspective", yfov: 0.6, znear: 0.1, zfar: 100 }],
};

export const gltfStoryScene = (environment: Readonly<Record<string, unknown>>) => ({
  cameraJson: JSON.stringify({ position: [5, -8, 4], target: [0, 0, 1], fov: 40 }),
  meshesJson: JSON.stringify(MESHES),
  instancesJson: JSON.stringify(INSTANCES),
  selectionJson: "{}",
  interactionJson: '{"activeUtility":"select"}',
  environmentJson: JSON.stringify(environment),
  rigJson: JSON.stringify(RIG),
});
