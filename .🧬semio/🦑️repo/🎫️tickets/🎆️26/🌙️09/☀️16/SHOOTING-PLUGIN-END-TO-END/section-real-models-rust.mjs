// 🔪️ Plans, a vertical section and a cut isometric view of the real GLB models through the Rust exporter, for inspection beside
// the React drawings of section-real-models.mjs. usage: node section-real-models-rust.mjs <repo> <native test binary> <ticket>
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";

const [repo, binary, ticket] = process.argv.slice(2);
const require = createRequire(join(repo, "package.json"));
const sharp = require("sharp");
const THREE = require("three");
const gltf = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧊️gltf";
const models = {
  metabolism: "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🖼️assets/🌱️metabolism/🏙️metabolism-model/🧊️.glb",
  house: gltf + "/🏠️house/🏠️house.glb",
  components: gltf + "/🪑️components/🪑️components.glb",
};
const out = join(ticket, "🗑️generated", "section-models-rust");
mkdirSync(out, { recursive: true });

function read(path) {
  const bytes = readFileSync(path);
  const length = bytes.readUInt32LE(12);
  const json = JSON.parse(bytes.subarray(20, 20 + length).toString("utf8"));
  const binary = bytes.subarray(28 + length);
  const values = (index) => {
    const accessor = json.accessors[index];
    const view = json.bufferViews[accessor.bufferView];
    const width = { SCALAR: 1, VEC2: 2, VEC3: 3, VEC4: 4 }[accessor.type];
    const [size, reader] = { 5121: [1, "readUInt8"], 5123: [2, "readUInt16LE"], 5125: [4, "readUInt32LE"], 5126: [4, "readFloatLE"] }[accessor.componentType];
    const start = (view.byteOffset ?? 0) + (accessor.byteOffset ?? 0);
    return Array.from({ length: accessor.count }, (_, item) => Array.from({ length: width }, (_, at) => binary[reader](start + item * (view.byteStride ?? width * size) + at * size)));
  };
  return { json, values };
}

/** 🧊️ Every drawn primitive in the z-up frame the decoder bakes ([x, -z, y]), in the decoder's traversal order and with its layer rule. */
function dump(path) {
  const { json, values } = read(path);
  const primitives = [];
  const lines = [];
  const upright = new THREE.Matrix4().set(1, 0, 0, 0, 0, 0, -1, 0, 0, 1, 0, 0, 0, 0, 0, 1);
  const roots = json.scenes[json.scene ?? 0].nodes;
  let instance = 0;
  const visit = (index, parent, path, siblings) => {
    const node = json.nodes[index];
    const local = new THREE.Matrix4();
    if (node.matrix) local.fromArray(node.matrix);
    else local.compose(new THREE.Vector3().fromArray(node.translation ?? [0, 0, 0]), new THREE.Quaternion().fromArray(node.rotation ?? [0, 0, 0, 1]), new THREE.Vector3().fromArray(node.scale ?? [1, 1, 1]));
    const world = parent.clone().multiply(local);
    const stack = [...path, { node, siblings }];
    const own = instance++;
    for (const primitive of json.meshes[node.mesh]?.primitives ?? []) {
      let only = true;
      let named;
      for (const step of stack) {
        only &&= step.siblings === 1;
        if (!only && step.node.name) {
          named = step.node.name;
          break;
        }
      }
      const material = json.materials?.[primitive.material] ?? {};
      const layer = [...stack].reverse().map((step) => step.node.extras?.layer).find(Boolean) ?? named ?? (json.meshes[node.mesh].name || material.name || "");
      const positions = values(primitive.attributes.POSITION).map((point) => new THREE.Vector3().fromArray(point).applyMatrix4(world).toArray().map(Math.fround));
      let indices = primitive.indices === undefined ? positions.map((_, at) => at) : values(primitive.indices).map((value) => value[0]);
      const mode = primitive.mode ?? 4;
      if (mode < 4) {
        const step = mode === 1 ? 2 : 1;
        const count = mode === 1 ? indices.length - 1 : mode === 2 ? indices.length : indices.length - 1;
        for (let at = 0; at < count; at += step) lines.push({ points: [positions[indices[at]], positions[indices[(at + 1) % indices.length]]], layer });
        continue;
      }
      if (mode !== 4) throw new Error(`${path}: triangle mode ${mode}`);
      if (world.determinant() < 0) indices = indices.map((_, at) => indices[at - (at % 3) + [0, 2, 1][at % 3]]);
      const [red, green, blue, alpha] = material.pbrMetallicRoughness?.baseColorFactor ?? [1, 1, 1, 1];
      primitives.push({ positions, indices, color: [red, green, blue], opacity: material.alphaMode === "BLEND" ? alpha : 1, doubleSided: material.doubleSided ?? false, emissive: material.emissiveFactor ?? [0, 0, 0], layer, node: own });
    }
    for (const child of node.children ?? []) visit(child, world, stack, node.children.length);
  };
  for (const root of roots) visit(root, upright, [], roots.length);
  return { primitives, lines };
}

const meshes = Object.fromEntries(Object.entries(models).map(([name, path]) => [name, dump(join(repo, path))]));
const lights = { ambientIntensity: 0.5, ambientColor: "#ffffff", sunAzimuth: 30, sunElevation: 45, sunIntensity: 0.8, sunColor: "#ffffff" };
const drawing = { background: true, fill: true, visibleLines: true, hiddenLines: false, outlineLines: true, visibleColor: "#111111", outlineColor: "#000000", visibleWidth: 0.75, outlineWidth: 1.5, fillStyle: "tones" };
const cases = Object.entries(meshes).flatMap(([name, mesh]) => {
  const box = new THREE.Box3().setFromPoints(mesh.primitives.flatMap((part) => part.positions.map((point) => new THREE.Vector3().fromArray(point))));
  const height = box.min.z + Math.min(1.2, (box.max.z - box.min.z) / 2);
  const level = (hatch) => ({ origin: [0, 0, height], normal: [0, 0, 1], hatch });
  const views = {
    plan: { camera: { position: [0, 0, 100], up: [0, 1, 0] }, section: level("solid") },
    "plan-hatched": { camera: { position: [0, 0, 100], up: [0, 1, 0] }, section: level("lines") },
    elevation: { camera: { position: [0, -100, 0], up: [0, 0, 1] }, section: { origin: box.getCenter(new THREE.Vector3()).toArray(), normal: [0, -1, 0], hatch: "solid" } },
    isometric: { camera: { position: [60, -60, 50], up: [0, 0, 1] }, section: level("cross") },
  };
  return Object.entries(views).map(([view, { camera, section }]) => ({ name: `${name}-${view}`, mesh: name, request: { width: 1200, height: 900, fit: { enabled: true, padding: 1.02 }, background: "#ffffff", camera: { ...camera, target: [0, 0, 0], zoom: 1, projection: "orthographic" }, lights, drawing, section }, expected: null }));
});
const fixture = join(out, "fixture.json");
writeFileSync(fixture, JSON.stringify({ meshes, cases }));
execFileSync(binary, ["clean_drawing_matches"], { env: { ...process.env, CLEAN_DRAWING_FIXTURE: fixture, CLEAN_DRAWING_OUT: out }, stdio: "inherit" });
for (const { name } of cases) {
  const markup = readFileSync(join(out, `${name}.svg`), "utf8");
  await sharp(Buffer.from(markup.replace(/width="[\d.]+mm" height="[\d.]+mm"/, 'width="1200" height="900"'))).png().toFile(join(out, `${name}.png`));
  console.log(name, `${Math.round(markup.length / 1024)} KiB`);
}
