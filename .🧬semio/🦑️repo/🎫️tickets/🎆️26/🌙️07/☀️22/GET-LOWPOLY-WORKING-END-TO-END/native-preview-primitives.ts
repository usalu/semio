import { dlopen, FFIType, suffix } from "bun:ffi";
import { mkdir } from "node:fs/promises";
import { dirname, join } from "node:path";

function item(source: string, marker: string) {
  const start = source.indexOf(marker);
  if (start < 0) throw new Error("Missing Rust item " + marker);
  let balance = 0;
  let opened = false;
  for (let cursor = start; cursor < source.length; cursor++) {
    if (source[cursor] === "{") { balance++; opened = true; }
    if (source[cursor] === "}") balance--;
    if (opened && balance === 0) return source.slice(start, cursor + 1);
  }
  throw new Error("Missing close for " + marker);
}

const commands = "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🎮️execution/🔌️device/🖌️commands";
const algebra = "🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math";
const overlay = "🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🌉️bridge/🖌️overlays-and-gumball/🦀️.rs";
const [copy, vectors, world, scalar, camera, fixture] = await Promise.all([
  Bun.file(commands + "/🦀️.rs").text(),
  Bun.file(commands + "/🧪️tests/copy.csv").text(),
  Bun.file(overlay).text(),
  Bun.file(algebra + "/🧮️algebra/🦀️.rs").text(),
  Bun.file(algebra + "/🎥️camera/🦀️.rs").text(),
  Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧪️tests/🔬️unit/🖼️reference-and-pick-lane-laws/component-preview.json").json(),
]);
const checks = vectors.trim().split("\n").map(row => {
  const columns = row.split(",");
  return "valid_buffer_copy(" + columns.slice(0, 5).join(",") + ") == " + (columns[5] === "1");
});
const triple = (v: number[]) => v.map(x => String(x) + (Number.isInteger(x) ? ".0" : "")).join(",");
const points = (v: number[][]) => v.map(p => "Vec3::new(" + triple(p) + ")").join(",");
const rust = [
  "#![allow(dead_code)]",
  item(copy, "fn valid_buffer_copy"),
  "#[unsafe(no_mangle)] pub extern \"C\" fn copy_bounds() -> bool {" + checks.join("&&") + "}",
  "#[derive(Clone,Copy)] pub struct Vec3 { x:f32, y:f32, z:f32 }",
  "impl Vec3 {",
  "const ZERO: Self = Self::new(0.0,0.0,0.0);",
  "const fn new(x:f32,y:f32,z:f32)->Self { Self {x,y,z} }",
  "fn add(self,other:Self)->Self { self.add_m(other) }",
  "fn sub(self,other:Self)->Self { self.sub_m(other) }",
  "}",
  item(scalar, "pub trait Vec3Math"),
  item(scalar, "impl Vec3Math for Vec3"),
  item(camera, "pub fn rotate_vector"),
  "pub struct WorldComponentTransform { instance_id: String, vertex_ids: Vec<u32> }",
  "#[derive(Clone,Copy)]",
  item(world, "pub struct WorldComponentPreviewMotion"),
  item(world, "impl WorldComponentPreviewMotion"),
  "#[derive(Clone,Copy)] enum Mesh3dField { VertexIds, EdgeVertexIds }",
  "#[derive(Clone,Copy)] struct Mesh3dLease;",
  "impl Mesh3dLease { fn u32(self,field:Mesh3dField,index:u32)->Result<u32,()> { match field { Mesh3dField::VertexIds => Ok(index+1), Mesh3dField::EdgeVertexIds => [1,2,2,4].get(index as usize).copied().ok_or(()) } } fn edge(self,index:u32)->Result<[[f32;3];2],()> { [[ [0.0,0.0,0.0],[1.0,0.0,0.0] ],[ [1.0,0.0,0.0],[1.0,1.0,0.0] ]].get(index as usize).copied().ok_or(()) } fn edge_with_vertex_ids(self,index:u32)->Result<([[f32;3];2],Option<[u32;2]>),()> { Ok((self.edge(index)?,Some([2*index,2*index+1].map(|i| self.u32(Mesh3dField::EdgeVertexIds,i).unwrap())))) } }",
  "#[derive(Clone,Copy)] struct Mat4;",
  "impl Mat4 { fn transform_point(self, local:Vec3)->Vec3 { local } }",
  item(world, "fn component_overlay_vertex"),
  item(world, "fn component_overlay_edge"),
  "#[unsafe(no_mangle)] pub extern \"C\" fn selected_points() -> bool {",
  "let target = WorldComponentTransform { instance_id: String::from(\"obj-1\"), vertex_ids: vec![" + fixture.selected.join(",") + "] };",
  "let motion = WorldComponentPreviewMotion { target: &target, pivot: Vec3::ZERO, translation: Vec3::new(" + triple(fixture.move) + "), axis: Vec3::ZERO, angle: 0.0, scale: Vec3::new(1.0,1.0,1.0) };",
  "let points = [" + points(fixture.positions) + "];",
  "let expected = [" + points(fixture.updated) + "];",
  "let equal = |a:Vec3,b:Vec3| (a.sub(b)).length_m() < 1e-5;",
  "if !points.into_iter().zip(expected).enumerate().all(|(index,(point,want))| equal(component_overlay_vertex(Some(motion), Mesh3dLease, Mesh3dField::VertexIds, index as u32, Mat4, point),want)) { return false; }",
  "for (index, endpoints) in [[0,1],[1,3]].into_iter().enumerate() {",
  "let actual = component_overlay_edge(Some(motion), Mesh3dLease, index as u32, Mat4).unwrap();",
  "if !actual.into_iter().zip(endpoints.map(|i| expected[i])).all(|(a,b)| equal(a,b)) { return false; }",
  "}",
  "true }",
].join("\n");
const output = join(import.meta.dir, "🗑️generated", "native-preview-primitives." + suffix);
await mkdir(dirname(output), { recursive: true });
const built = Bun.spawnSync(["repo", "tools", "exec", "--light", "rustc", "--", "--crate-type=cdylib", "--edition=2024", "-o", output, "-"], {
  stdin: Buffer.from(rust), stdout: "inherit", stderr: "inherit",
});
if (built.exitCode !== 0) process.exit(built.exitCode);
const compiled = dlopen(output, { copy_bounds: { returns: FFIType.bool }, selected_points: { returns: FFIType.bool } });
const results = { copyVectors: checks.length, correctCopyBounds: compiled.symbols.copy_bounds(), correctPointsAndEdges: compiled.symbols.selected_points() };
compiled.close();
console.log(JSON.stringify(results));
process.exit(results.correctCopyBounds && results.correctPointsAndEdges ? 0 : 1);
