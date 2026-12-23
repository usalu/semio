/** 📦️ Writes the identity scenes as mesh JSON for the native drawing: `bun drawing-scenes-json.ts <folder> [scene ...]`. */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import * as THREE from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { ICON_SOURCE_LAYER } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🟦️.ts";
import { buildScene, type SceneKind } from "./drawing-scenes.ts";

const [folder, ...only] = process.argv.slice(2);
if (!folder) throw new Error("usage: <folder> [scene ...]");
mkdirSync(folder, { recursive: true });
const root = join(import.meta.dir, "../../../../../../..");
const gltf = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧊️gltf";
const models: Record<string, string> = { house: `${gltf}/🏠️house/🏠️house.glb`, components: `${gltf}/🪑️components/🪑️components.glb` };
const names = ["sphere-3000", "sphere-100000", "boxes-3000", "boxes-100000", "pins-3000", "pins-100000", "field-10000", "crossing-3000", "crossing-12000", "glass-3000", "slabs-0", ...Object.keys(models)];

async function load(name: string): Promise<THREE.Object3D> {
  if (!models[name]) return buildScene(name.split("-")[0] as SceneKind, Number(name.split("-")[1]));
  const bytes = readFileSync(join(root, models[name]));
  const { scene } = await new GLTFLoader().parseAsync(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) as ArrayBuffer, "");
  scene.rotation.x = Math.PI / 2;
  return scene;
}

for (const name of only.length ? only : names) {
  const model = await load(name);
  model.updateMatrixWorld(true);
  const primitives: object[] = [], lines: object[] = [];
  const point = new THREE.Vector3();
  model.traverse((object) => {
    const { geometry, material } = object as THREE.Mesh;
    if (!geometry) return;
    const layer = String(object.userData[ICON_SOURCE_LAYER] ?? "");
    const position = geometry.getAttribute("position");
    const positions = Array.from({ length: position.count }, (_, at) => point.fromBufferAttribute(position, at).applyMatrix4(object.matrixWorld).toArray());
    if (!(object as THREE.Mesh).isMesh) {
      for (let at = 1; at < positions.length; at++) lines.push({ layer, points: [positions[at - 1], positions[at]] });
      return;
    }
    const indices = geometry.index ? Array.from(geometry.index.array) : positions.map((_, at) => at);
    const node = primitives.length;
    for (const { start, count, materialIndex } of Array.isArray(material) ? geometry.groups : [{ start: 0, count: indices.length, materialIndex: 0 }]) {
      const own = (Array.isArray(material) ? material[materialIndex ?? 0] : material) as THREE.MeshStandardMaterial;
      primitives.push({ layer, node, color: `#${own.color.getHexString()}`, opacity: own.transparent ? own.opacity : 1, doubleSided: own.side === THREE.DoubleSide, positions, indices: indices.slice(start, start + count) });
    }
  });
  const { center, radius } = new THREE.Box3().setFromObject(model).getBoundingSphere(new THREE.Sphere());
  writeFileSync(join(folder, `${name}.json`), JSON.stringify({ center: center.toArray(), radius, mesh: { primitives, lines } }));
}
