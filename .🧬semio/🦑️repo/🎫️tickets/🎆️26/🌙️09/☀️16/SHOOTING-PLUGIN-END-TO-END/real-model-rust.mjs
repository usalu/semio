// 🏛️ Feeds the real GLB models to the Rust exporter as neutral triangle dumps, compares its drawings with React's
// (layers, paint count, line length per class), rasterizes them and prepares framed cases for the three.js oracle.
// usage: node real-model-rust.mjs <repo> <native test binary> <ticket>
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
const out = join(ticket, "🗑️generated", "real-models-rust");
const react = join(ticket, "🗑️generated", "real-models");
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
const drawing = { background: true, fill: true, visibleLines: true, hiddenLines: false, outlineLines: true, visibleColor: "#111111", outlineColor: "#000000", visibleWidth: 0.75, outlineWidth: 1.5 };
const styles = { shaded: {}, tones: { fillStyle: "tones", fillTones: 3 }, flat: { fillStyle: "flat", hiddenLines: true, hiddenColor: "#b0b0b0", hiddenWidth: 0.5 } };
const camera = { position: [30, 25, 40], target: [0, 0, 0], up: [0, 1, 0], zoom: 1, projection: "orthographic" };
const cases = [];
for (const [name, mesh] of Object.entries(meshes)) {
  for (const [style, extra] of Object.entries(styles)) cases.push({ name: `${name}-${style}`, mesh: name, request: { width: 1200, height: 900, fit: { enabled: true, padding: 1.02 }, background: "#ffffff", camera, lights, drawing: { ...drawing, ...extra } }, expected: null });
}
/** 🖼️ One exactly framed case per model: no fit, so the oracle's three.js camera needs none. */
const framed = Object.entries(meshes).map(([name, mesh]) => {
  const box = new THREE.Box3().setFromPoints(mesh.primitives.flatMap((part) => part.positions.map((point) => new THREE.Vector3().fromArray(point))));
  const center = box.getCenter(new THREE.Vector3());
  const eye = new THREE.OrthographicCamera();
  eye.position.fromArray(camera.position);
  eye.lookAt(0, 0, 0);
  eye.updateMatrixWorld();
  const corners = [0, 1, 2, 3, 4, 5, 6, 7].map((mask) => new THREE.Vector3(...["x", "y", "z"].map((axis, at) => (mask & (1 << at) ? box.max : box.min)[axis])).sub(center).applyQuaternion(eye.quaternion.clone().invert()));
  const zoom = Math.min(560 / (2 * Math.max(...corners.map((point) => Math.abs(point.x)))), 420 / (2 * Math.max(...corners.map((point) => Math.abs(point.y)))));
  const position = center.clone().add(new THREE.Vector3().fromArray(camera.position)).toArray();
  return { name: `${name}-framed`, mesh: name, request: { width: 600, height: 450, camera: { ...camera, position, target: center.toArray(), zoom }, lights, drawing: { ...drawing, background: false } }, expected: null };
});
const fixture = join(out, "fixture.json");
writeFileSync(fixture, JSON.stringify({ meshes, cases: [...cases, ...framed] }));
execFileSync(binary, ["clean_drawing_matches"], { env: { ...process.env, CLEAN_DRAWING_FIXTURE: fixture, CLEAN_DRAWING_OUT: out }, stdio: "inherit" });

function measure(markup) {
  const layers = [...new Set([...markup.matchAll(/inkscape:label="([^"]*)"/g)].map((match) => match[1]))].sort();
  const fills = markup.match(/<g id="fills"[^>]*>(.*?)(?=<g id="[a-z]+-lines"|<\/svg>)/s)?.[1] ?? "";
  const paths = [...fills.matchAll(/<path [^>]*>/g)].map((match) => match[0]);
  const lengths = {};
  for (const [, name, body] of markup.matchAll(/<g id="(hidden|visible|outline)-lines"[^>]*>(.*?)(?=<g id="[a-z]+-lines"|<\/svg>)/gs)) {
    lengths[name] = 0;
    for (const [, data] of body.matchAll(/ d="([^"]*)"/g)) {
      for (const subpath of data.split("M").slice(1)) {
        const points = [...subpath.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].map((point) => [Number(point[1]), Number(point[2])]);
        if (subpath.includes("Z")) points.push(points[0]);
        for (let at = 1; at < points.length; at += 1) lengths[name] += Math.hypot(points[at][0] - points[at - 1][0], points[at][1] - points[at - 1][1]);
      }
    }
  }
  return { layers, paints: paths.filter((path) => !path.includes('data-role="backing"')).length, backings: paths.filter((path) => path.includes('data-role="backing"')).length, lengths };
}

for (const { name } of cases) {
  const ours = readFileSync(join(out, `${name}.svg`), "utf8");
  await sharp(Buffer.from(ours)).png().toFile(join(out, `${name}.png`));
  if (!existsSync(join(react, `${name}.svg`))) continue;
  const [a, b] = [measure(ours), measure(readFileSync(join(react, `${name}.svg`), "utf8"))];
  const classes = ["hidden", "visible", "outline"].filter((key) => key in a.lengths || key in b.lengths).map((key) => `${key} ${(a.lengths[key] ?? 0).toFixed(0)}/${(b.lengths[key] ?? 0).toFixed(0)}`);
  const only = (left, right) => left.filter((layer) => !right.includes(layer));
  console.log(`${name}: rust/react layers ${a.layers.length}/${b.layers.length}${only(a.layers, b.layers).length + only(b.layers, a.layers).length ? ` (rust only ${only(a.layers, b.layers)}, react only ${only(b.layers, a.layers)})` : ""}, paints ${a.paints}/${b.paints}, backings ${a.backings}/${b.backings}, ${classes.join(", ")}`);
}
