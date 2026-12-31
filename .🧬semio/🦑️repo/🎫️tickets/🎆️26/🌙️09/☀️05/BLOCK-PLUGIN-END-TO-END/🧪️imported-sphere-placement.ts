/** 🧪️ Checks the original Block sphere GLB through Three's real loader and native placement boundary. */
import { readFile } from "node:fs/promises";
import { resolve, dirname } from "node:path";
import { pathToFileURL, fileURLToPath } from "node:url";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import * as THREE from "three";

const root = process.cwd(), ticket = dirname(fileURLToPath(import.meta.url));
const base = "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports";
const moduleAt = (name: string) => import(pathToFileURL(resolve(root, base, name)).href);
const attachments = await import(pathToFileURL(resolve(root, "🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/glb-attachments.ts")).href);
const { prepareCutModels } = await moduleAt("🔪️solid-cut/🧩️placed/🟦️.ts");
const { Slices } = await moduleAt("🖋️drawing/⏱️slices/🟦️.ts");
const { cutSection } = await moduleAt("✂️section-cut/🟦️.ts");
const original = new Uint8Array(await readFile(resolve(ticket, "🗑️generated/pinned-Sphere.sbrep")));
const bytes = new Uint8Array(await readFile(resolve(ticket, "🗑️generated/pinned-Sphere-preview.glb")));
const loaded = await new GLTFLoader().parseAsync(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength), "");
const extensions = loaded.parser.json.extensions;
const sourceIndex = attachments.brepAttachmentIndex(extensions[attachments.GLB_BREP_SOURCE_EXTENSION]);
if (sourceIndex === undefined || extensions[attachments.GLB_BREP_TOPOLOGY_EXTENSION] !== undefined) throw Error("unexpected attachment contract");
const source = new Uint8Array(await loaded.parser.getDependency("bufferView", sourceIndex));
if (!attachments.isBrepSourceCarrier(source) || source.length !== original.length || source.some((value, i) => value !== original[i])) throw Error("native source changed");
const subject = new THREE.Group(), cutter = new THREE.Group();
subject.add(loaded.scene.clone(true)); cutter.add(loaded.scene.clone(true));
cutter.position.x = 0.02;
const result = await prepareCutModels([{ model: subject, hasBrep: true }, { model: cutter, role: "cutter", hasBrep: true }], new Slices());
if (result.length !== 1 || result[0].cutAccuracy !== "mesh" || result[0].hasBrep !== false) throw Error("mesh fallback was not identified");
let volume = 0;
result[0].model.updateMatrixWorld(true);
result[0].model.traverse(object => {
  if (!(object instanceof THREE.Mesh)) return;
  const positions = object.geometry.getAttribute("position"), indices = object.geometry.getIndex();
  for (let i = 0; i < (indices?.count ?? positions.count); i += 3) {
    const [a, b, c] = [0, 1, 2].map(j => new THREE.Vector3().fromBufferAttribute(positions, indices?.getX(i + j) ?? i + j).applyMatrix4(object.matrixWorld));
    volume += a.dot(b.clone().cross(c)) / 6;
  }
});
const radius = 0.02, distance = 0.02;
const analytic = 4 * Math.PI * radius ** 3 / 3 - Math.PI * (4 * radius + distance) * (2 * radius - distance) ** 2 / 12;
if (Math.abs(Math.abs(volume) - analytic) / analytic > 0.3) throw Error("preview volume outside tessellation tolerance");
result[0].dispose?.();
const mesh = (model: THREE.Group): THREE.Mesh => {
  let found: THREE.Mesh | undefined;
  model.traverse(object => { if (object instanceof THREE.Mesh) found = object; });
  if (!found) throw Error("missing GLB mesh");
  return found;
};
const band = { radius: 0.04, frame: { origin: [0, 0, 0], x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1] } } as const;
const mismatched = await prepareCutModels([
  { model: subject, hasBrep: true, sphere: { frame: mesh(subject), band } },
  { model: cutter, role: "cutter", hasBrep: true, sphere: { frame: mesh(cutter), band } },
], new Slices());
if (mismatched[0].cutAccuracy !== "mesh" || mismatched[0].sphereCavities !== undefined || mismatched[0].sphere !== undefined) throw Error("foreign topology was trusted");
mismatched[0].dispose?.();
const second = new THREE.Group(); second.add(loaded.scene.clone(true)); second.position.x = -0.02;
const multiple = await prepareCutModels([
  { model: subject, hasBrep: true }, { model: cutter, role: "cutter", hasBrep: true }, { model: second, role: "cutter", hasBrep: true },
], new Slices());
if (multiple[0].cutAccuracy !== "mesh" || multiple[0].sphereCavities !== undefined) throw Error("multiple imported cuts claimed exactness");
let multiVolume = 0;
const corners: number[] = [];
multiple[0].model.updateMatrixWorld(true);
multiple[0].model.traverse(object => {
  if (!(object instanceof THREE.Mesh)) return;
  const positions = object.geometry.getAttribute("position"), indices = object.geometry.getIndex();
  for (let i = 0; i < (indices?.count ?? positions.count); i += 3) {
    const [a, b, c] = [0, 1, 2].map(j => new THREE.Vector3().fromBufferAttribute(positions, indices?.getX(i + j) ?? i + j).applyMatrix4(object.matrixWorld));
    multiVolume += a.dot(b.clone().cross(c)) / 6;
    corners.push(...a.toArray(), ...b.toArray(), ...c.toArray());
  }
});
const multiAnalytic = 4 * Math.PI * radius ** 3 / 3 - 2 * Math.PI * (4 * radius + distance) * (2 * radius - distance) ** 2 / 12;
if (Math.abs(Math.abs(multiVolume) - multiAnalytic) / multiAnalytic > 0.3) throw Error("multi-cutter volume outside tessellation tolerance");
const section = cutSection({ origin: [0, 0, 0], normal: [0, 0, 1] }, corners, Array<number>(corners.length / 9).fill(0));
const sectionArea = section.bodies.flatMap(body => body.triangles).reduce((sum, [a, b, c]) => sum + new THREE.Triangle(new THREE.Vector3(...a), new THREE.Vector3(...b), new THREE.Vector3(...c)).getArea(), 0);
const lensArea = 2 * radius ** 2 * Math.acos(distance / (2 * radius)) - distance / 2 * Math.sqrt(4 * radius ** 2 - distance ** 2);
const analyticSection = Math.PI * radius ** 2 - 2 * lensArea;
if (Math.abs(sectionArea - analyticSection) / analyticSection > 0.3) throw Error("multi-cutter section outside tessellation tolerance");
multiple[0].dispose?.();
console.log(JSON.stringify({ meshCount: loaded.scene.children.length, sourceBytes: source.length, topology: false, accuracy: "mesh", volume: Math.abs(volume), analytic, multiVolume: Math.abs(multiVolume), multiAnalytic, sectionArea, analyticSection }));
