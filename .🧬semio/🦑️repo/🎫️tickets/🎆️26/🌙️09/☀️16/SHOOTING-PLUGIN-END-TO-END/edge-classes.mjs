/** 🔬️ Counts the line candidates of the three real models per edge class, using the drawing's own model baking. */
import { join } from "node:path";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import * as THREE from "three";
import { bakeModel, collectPrimitives, surfaceContacts } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🧊️model/🟦️.ts";
import { ICON_SOURCE_NODE } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🗂️layers/🟦️.ts";
import { Slices } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/⏱️slices/🟦️.ts";

const root = join(import.meta.dir, "../../../../../../..");
const gltf = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧊️gltf";
const models = {
  metabolism: "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🖼️assets/🌱️metabolism/🏙️metabolism-model/🧊️.glb",
  house: gltf + "/🏠️house/🏠️house.glb",
  components: gltf + "/🪑️components/🪑️components.glb",
};
for (const [name, path] of Object.entries(models)) {
  const bytes = await Bun.file(join(root, path)).arrayBuffer();
  const loaded = await new Promise((resolve, reject) => new GLTFLoader().parse(bytes, "", resolve, reject));
  loaded.scene.traverse((object) => { if (object.isMesh || object.isLine) object.userData[ICON_SOURCE_NODE] = loaded.parser.associations.get(object)?.nodes ?? loaded.parser.associations.get(object.parent)?.nodes ?? object.uuid; });
  const model = await bakeModel(collectPrimitives(loaded.scene, new THREE.PerspectiveCamera()), new Slices());
  let start = performance.now();
  const count = { bodies: model.bodies.length, faces: model.count, edges: 0, boundary: 0, crease: 0, manifoldSharp: 0, manyFaces: 0, lines: 0 };
  for (const { topology } of model.bodies) {
    count.edges += topology.edges;
    for (let edge = 0; edge < topology.edges; edge++) {
      const faces = topology.edgeFaces(edge).length;
      const crease = topology.isCrease(edge, 30);
      if (faces === 1) count.boundary++;
      else if (crease) count.crease++;
      if (faces > 2) count.manyFaces++;
      if (faces === 1 || crease) count.lines++;
    }
  }
  const kinds = {};
  for (const [body, { topology, faces }] of model.bodies.entries()) {
    for (let edge = 0; edge < topology.edges; edge++) {
      if (!(topology.edgeFaces(edge).length === 1 || topology.isCrease(edge, 30))) continue;
      const [a, b] = topology.points(edge).map((p) => new THREE.Vector3(...p));
      const u = b.clone().sub(a).normalize();
      const dirs = topology.edgeFaces(edge).map((local) => {
        const at = faces[local] * 9;
        const corners = [0, 3, 6].map((o) => new THREE.Vector3().fromArray(model.corners, at + o));
        const third = corners.find((c) => c.distanceTo(a) > 1e-6 && c.distanceTo(b) > 1e-6);
        const d = third.sub(a);
        return d.addScaledVector(u, -d.dot(u)).normalize();
      });
      const unique = dirs.filter((d, i) => dirs.findIndex((e) => e.dot(d) > 0.99999) === i);
      const flat = unique.length === 2 && unique[0].dot(unique[1]) < -0.99999;
      const key = `n=${dirs.length} unique=${unique.length}${flat ? " flat" : ""}`;
      kinds[key] = (kinds[key] ?? 0) + 1;
    }
  }
  console.log(name, JSON.stringify(kinds));
  if (name === "house") {
    const contacts = await surfaceContacts(model, new Slices());
    const normal = (face) => [...model.normals.slice(face * 3, face * 3 + 3)].map((v) => +v.toFixed(3));
    const len = (p) => Math.hypot(...p[0].map((v, i) => v - p[1][i]));
    const fmt = (p) => p.map((q) => q.map((v) => +v.toFixed(3)).join(",")).join(" - ");
    console.log("contacts", contacts.length, "total", contacts.reduce((n, c) => n + len(c.points), 0).toFixed(1));
    const parallel = contacts.filter((c) => Math.abs(normal(c.triangles[0]).reduce((n, v, i) => n + v * normal(c.triangles[1])[i], 0)) > 0.9999);
    console.log("contact parallel", parallel.length, parallel.reduce((n, c) => n + len(c.points), 0).toFixed(1));
    for (const c of parallel.sort((a, b) => len(b.points) - len(a.points)).slice(0, 6)) console.log("contact par", fmt(c.points), normal(c.triangles[0]), model.slots[c.triangles[0]], model.slots[c.triangles[1]]);
    const diagonal = (p) => p[0].filter((v, i) => Math.abs(v - p[1][i]) > 1e-3).length >= 2;
    for (const c of contacts.filter((c) => diagonal(c.points)).sort((a, b) => len(b.points) - len(a.points)).slice(0, 8)) console.log("contact", fmt(c.points), normal(c.triangles[0]), normal(c.triangles[1]), model.slots[c.triangles[0]], model.slots[c.triangles[1]]);
    const edges = [];
    for (const [b, { topology, faces }] of model.bodies.entries()) for (let e = 0; e < topology.edges; e++) if ((topology.edgeFaces(e).length === 1 || topology.isCrease(e, 30)) && diagonal(topology.points(e))) edges.push({ b, p: topology.points(e), n: topology.edgeFaces(e).map((l) => normal(faces[l])) });
    console.log("diagonal line edges", edges.length);
    for (const e of edges.sort((a, b) => len(b.p) - len(a.p)).slice(0, 8)) console.log("edge", e.b, fmt(e.p), JSON.stringify(e.n));
  }
  console.log(name, JSON.stringify(count), `${(performance.now() - start).toFixed(1)} ms`);
}
