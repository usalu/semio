import Module from "manifold-3d";
const wasm = await Module();
wasm.setup();
const { Manifold } = wasm;
const a = Manifold.cube([1, 1, 1], true);
const b = Manifold.cube([1, 1, 1], true).translate([0.5, 0.5, 0.5]);
for (const [name, m] of [["union", a.add(b)], ["difference", a.subtract(b)], ["intersection", a.intersect(b)]]) {
  console.log(name, m.volume(), m.surfaceArea(), m.numTri(), m.genus(), m.status());
}
