/** 🕵️ Traces the visible lines of the metabolism drawing that end inside a face back to model edges, using the drawing's own model baking. */
import { join } from "node:path";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import * as THREE from "three";
import { bakeModel, collectPrimitives, surfaceContacts } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🧊️model/🟦️.ts";
import { ICON_SOURCE_NODE } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🗂️layers/🟦️.ts";
import { Occluders } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/📐️line-visibility/🟦️.ts";
import { Slices } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/⏱️slices/🟦️.ts";

const root = join(import.meta.dir, "../../../../../../..");
const gltf = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧊️gltf";
const models = {
  metabolism: "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🖼️assets/🌱️metabolism/🏙️metabolism-model/🧊️.glb",
  house: gltf + "/🏠️house/🏠️house.glb",
  components: gltf + "/🪑️components/🪑️components.glb",
};
const bytes = await Bun.file(join(root, models.metabolism)).arrayBuffer();
const loaded = await new Promise((resolve, reject) => new GLTFLoader().parse(bytes, "", resolve, reject));
loaded.scene.rotation.x = Math.PI / 2;
const primitives = collectPrimitives(loaded.scene, new THREE.PerspectiveCamera());
const model = await bakeModel(primitives, new Slices());
const camera = new THREE.OrthographicCamera(-1, 1, 1, -1, 0.1, 1000);
camera.position.set(30, 25, 40);
camera.lookAt(0, 0, 0);
camera.updateMatrixWorld();
const viewed = (p) => new THREE.Vector3(...p).applyMatrix4(camera.matrixWorldInverse);
const all = [];
for (let i = 0; i < model.count * 3; i++) all.push(viewed([...model.corners.slice(i * 3, i * 3 + 3)]));
const low = [Math.min(...all.map((p) => p.x)), Math.max(...all.map((p) => p.y))];
const scale = (923.5 - 265) / (Math.max(...all.map((p) => p.x)) - low[0]);
const screen = (v) => [265 + (v.x - low[0]) * scale, 166 + (low[1] - v.y) * scale, -v.z];
const faces = Array.from({ length: model.count }, (_, f) => [0, 1, 2].map((c) => screen(all[f * 3 + c])));
const xs = faces.flat().map((p) => p[0]), ys = faces.flat().map((p) => p[1]);
console.log("extent", Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys));
const pts = faces.flat();
for (const [label, pick] of [["left", (a, b) => a[0] - b[0]], ["right", (a, b) => b[0] - a[0]], ["top", (a, b) => a[1] - b[1]], ["bottom", (a, b) => b[1] - a[1]]]) console.log("extreme", label, [...pts].sort(pick)[0].slice(0, 2).map(Math.round).join());
console.log("bottom check", Math.max(...faces.flat().map((p) => p[1])).toFixed(1), "expected 637");
const front = (x, y) => {
  let best;
  for (const [f, [a, b, c]] of faces.entries()) {
    const d = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
    if (Math.abs(d) < 1e-9) continue;
    const u = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / d, v = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / d, w = 1 - u - v;
    if (u < 0 || v < 0 || w < 0) continue;
    const z = u * a[2] + v * b[2] + w * c[2];
    if (!best || z > best.z) best = { f, z };
  }
  return best;
};
const edges = [];
for (const [b, { topology, faces: members }] of model.bodies.entries()) for (let e = 0; e < topology.edges; e++) if (topology.isBoundary(e) || topology.isCrease(e, 30)) edges.push({ b, points: topology.points(e), slots: topology.edgeFaces(e).map((l) => model.slots[members[l]]) });
for (const c of await surfaceContacts(model, new Slices())) edges.push({ b: "contact", points: c.points, slots: c.triangles.map((f) => model.slots[f]) });
const occluders = new Occluders(1200, 900);
const material = (f) => { const m = primitives[model.slots[f]].object.material; return Array.isArray(m) ? m[model.materials[f]] : m; };
const turn = (f) => { const [a, b, c] = faces[f]; return -((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])); };
for (const [f, t] of faces.entries()) if (material(f).opacity >= 1 && (material(f).side !== THREE.FrontSide || turn(f) > 0)) occluders.add(t);
const candidates = [];
for (const [b, { topology, faces: members }] of model.bodies.entries()) {
  const facing = members.length ? Array.from(members, (f) => turn(f)) : [];
  for (let e = 0; e < topology.edges; e++) {
    const why = [topology.isBoundary(e) && "boundary", topology.isCrease(e, 30) && "crease", topology.isSilhouette(e, facing) && "silhouette"].filter(Boolean);
    if (why.length) candidates.push({ label: `body ${b} ${why.join("+")} faces ${topology.edgeFaces(e).map((l) => `${members[l]}:slot${model.slots[members[l]]}`).join()}`, points: topology.points(e) });
  }
}
for (const c of await surfaceContacts(model, new Slices())) candidates.push({ label: `contact slots ${c.triangles.map((f) => model.slots[f]).join()}`, points: c.points });
for (const line of model.lines) candidates.push({ label: `authored slot ${line.slot} ${primitives[line.slot].object.name}`, points: line.points });
console.log("authored", model.lines.length, "lines of faces", model.count);
for (const [label, p, q] of [["upper vertical", [643.25, 356.4], [643.25, 397.5]], ["short slanted", [629.2, 345.25], [655.9, 329.3]], ["right face", [833, 507.9], [852.3, 570]]]) {
  console.log("==", label);
  const u = [q[0] - p[0], q[1] - p[1]], length = Math.hypot(...u);
  for (const candidate of candidates) {
    const [a, c] = candidate.points.map((point) => screen(viewed(point)));
    const off = (r) => Math.abs((r[0] - p[0]) * u[1] - (r[1] - p[1]) * u[0]) / length;
    const along = (r) => ((r[0] - p[0]) * u[0] + (r[1] - p[1]) * u[1]) / length;
    if (off(a) > 0.6 || off(c) > 0.6 || Math.max(along(a), along(c)) < 1 || Math.min(along(a), along(c)) > length - 1) continue;
    const scan = occluders.classify([a, c]);
    let step = scan.next();
    while (!step.done) step = scan.next();
    console.log(" ", candidate.label, "px", [a, c].map((r) => r.map((v) => +v.toFixed(2)).join()).join(" - "), "spans", JSON.stringify(step.value.map((s) => [+s.range[0].toFixed(3), +s.range[1].toFixed(3), s.hidden ? "h" : "v"])), "3d", candidate.points.map((v) => v.map((n) => +n.toFixed(3)).join()).join(" - "));
  }
}
