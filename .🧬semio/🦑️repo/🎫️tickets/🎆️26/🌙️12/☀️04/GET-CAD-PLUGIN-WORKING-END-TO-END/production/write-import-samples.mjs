// 📥️ Writes the CAD import samples with third-party writers only: three.js (OBJ, STL, PLY) and glTF-Transform (GLB).
// Usage: node write-import-samples.mjs   (from anywhere inside the repository)
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

let root = dirname(fileURLToPath(import.meta.url));
while (!existsSync(join(root, "Cargo.toml"))) root = dirname(root);
const require = createRequire(join(root, "package.json"));
const load = (name) => import(pathToFileURL(require.resolve(name)).href);

globalThis.requestAnimationFrame = (callback) => callback();
const THREE = await load("three");
const { OBJExporter } = await load("three/examples/jsm/exporters/OBJExporter.js");
const { STLExporter } = await load("three/examples/jsm/exporters/STLExporter.js");
const { PLYExporter } = await load("three/examples/jsm/exporters/PLYExporter.js");
const { Document, NodeIO } = await load("@gltf-transform/core");

const out = join(root, "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/📥️samples");
mkdirSync(out, { recursive: true });

// Metres, Z up.
const parts = [
  { name: "Slab", size: [4, 3, 0.2], centre: [2, 1.5, -0.1], color: [0.66, 0.66, 0.63] },
  { name: "Wall", size: [4, 0.3, 2.5], centre: [2, 0.15, 1.25], color: [0.65, 0.31, 0.23] },
];
const mesh = (part) => {
  const result = new THREE.Mesh(new THREE.BoxGeometry(...part.size).translate(...part.centre));
  result.name = part.name;
  return result;
};
const scene = new THREE.Scene();
scene.add(...parts.map(mesh));
scene.updateMatrixWorld(true);

writeFileSync(join(out, "🧱️two-parts.obj"), new OBJExporter().parse(scene));
writeFileSync(join(out, "🧱️wall.stl"), new STLExporter().parse(mesh(parts[1])));
writeFileSync(join(out, "🧱️wall.ply"), new PLYExporter().parse(mesh(parts[1]), () => {}, { binary: false, excludeAttributes: ["normal", "uv"] }));

// glTF is Y up: CAD (x, y, z) is (x, z, -y). Each part sits on a node of its own, placed by the node's translation.
const document = new Document();
const buffer = document.createBuffer();
const sceneNode = document.createScene("Building");
for (const part of parts) {
  const [w, d, h] = part.size;
  const box = new THREE.BoxGeometry(w, h, d);
  const accessor = (array, type) => document.createAccessor().setType(type).setArray(array).setBuffer(buffer);
  const material = document.createMaterial(part.name).setBaseColorFactor([...part.color.map((c) => new THREE.Color().setRGB(c, 0, 0, THREE.SRGBColorSpace).r), 1]);
  const primitive = document
    .createPrimitive()
    .setAttribute("POSITION", accessor(new Float32Array(box.attributes.position.array), "VEC3"))
    .setIndices(accessor(new Uint16Array(box.index.array), "SCALAR"))
    .setMaterial(material);
  const [x, y, z] = part.centre;
  sceneNode.addChild(document.createNode(part.name).setMesh(document.createMesh(part.name).addPrimitive(primitive)).setTranslation([x, z, -y]));
}
writeFileSync(join(out, "🧱️two-parts.glb"), await new NodeIO().writeBinary(document));
