/** 🔬️ Lists every triangle under chosen pixels of the house shot, with its depth, so the front-surface disagreement can be measured. */
import { readFileSync } from "node:fs";
import * as THREE from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { buildIconCamera, iconRenderCameraPose } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🟦️.tsx";

const bytes = readFileSync("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧊️gltf/🏠️house/🏠️house.glb");
const gltf = await new Promise<any>((resolve, reject) => new GLTFLoader().parse(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength), "", resolve, reject));
const root = new THREE.Group();
const frame = new THREE.Group();
frame.rotation.x = Math.PI / 2;
frame.add(gltf.scene);
root.add(frame);
root.updateMatrixWorld(true);
const request: any = { width: 1200, height: 900, fit: { enabled: true, padding: 1.02 }, camera: { position: [30, 25, 40], target: [0, 0, 0], up: [0, 1, 0], zoom: 1, projection: "orthographic" } };
const camera = buildIconCamera(request, iconRenderCameraPose(request, root)) as THREE.OrthographicCamera;
camera.updateMatrixWorld(true);
console.log("zoom", camera.zoom, "distance", camera.position.length());
let order = 0;
const meshes: { mesh: THREE.Mesh; order: number }[] = [];
root.traverse((object) => { if (object instanceof THREE.Mesh) meshes.push({ mesh: object, order: order++ }); });
for (const [x, y] of JSON.parse(process.argv[2] ?? "[[650,292],[737,400],[756,400],[700,290]]")) {
  const ray = new THREE.Raycaster();
  ray.setFromCamera(new THREE.Vector2((x / 1200) * 2 - 1, 1 - (y / 900) * 2), camera);
  const hits = meshes.flatMap(({ mesh, order }) => ray.intersectObject(mesh, false).map((hit) => ({ order, name: mesh.name, color: (mesh.material as any).color?.getHexString(), depth: +hit.distance.toFixed(6), face: hit.faceIndex }))).sort((a, b) => a.depth - b.depth);
  console.log([x, y], hits.slice(0, 6));
}
