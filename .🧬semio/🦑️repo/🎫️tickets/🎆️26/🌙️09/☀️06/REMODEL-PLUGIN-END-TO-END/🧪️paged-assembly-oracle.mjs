/** 🏘️ Independently checks the authored paged assembly and its refused variants. */
import assert from "node:assert/strict";
import { BufferGeometry, Float32BufferAttribute, Quaternion, Uint32BufferAttribute } from "three";

const { assembly } = await Bun.file(process.argv[2]).json();
const original = {
  components: assembly.components,
  instances: assembly.instances.map(id => ({ id, component: id.split("-")[1], rotation: [0, 0, 0, 1] })),
  indices: assembly.triangles,
};

function valid(scene) {
  const mesh = new BufferGeometry();
  mesh.setAttribute("position", new Float32BufferAttribute(assembly.positions, 3));
  mesh.setIndex(new Uint32BufferAttribute(scene.indices, 1));
  const components = new Set(scene.components);
  return components.size === scene.components.length
    && new Set(scene.instances.map(({ id }) => id)).size === scene.instances.length
    && scene.instances.every(({ component, rotation }) => components.has(component) && Math.abs(new Quaternion(...rotation).lengthSq() - 1) <= 1e-6)
    && Array.from(mesh.index.array).every(index => index < mesh.attributes.position.count);
}

assert.equal(valid(original), true);
for (const fault of assembly.invalid) {
  const scene = structuredClone(original);
  switch (fault) {
    case "duplicate-component": scene.components[1] = scene.components[0]; break;
    case "duplicate-instance": scene.instances[1].id = scene.instances[0].id; break;
    case "missing-component": scene.instances[0].component = "missing"; break;
    case "invalid-transform": scene.instances[0].rotation = [0, 0, 0, 0]; break;
    case "mesh-index": scene.indices[2] = assembly.badIndex; break;
    default: throw Error(fault);
  }
  assert.equal(valid(scene), false, fault);
}
console.log(JSON.stringify({ accepted: 1, refused: assembly.invalid.length }));
