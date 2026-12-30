/** 📍️ Confirms the mesh-space bounds pivot is the displayed document-space bounding box center. */
import * as assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { resolve } from "node:path";
import { Box3, Euler, Matrix4, Quaternion, Vector3 } from "three";

const fixture = await Bun.file("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🧭️gumball/🧪️tests/🔣️.json").json();
const source = await Bun.file("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🧭️gumball/🦀️.rs").text();
const axes = await Bun.file("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧭️axes/🦀️.rs").text();
function item(text: string, start: string) {
  const at = text.indexOf(start);
  assert.ok(at >= 0, start);
  let balance = 1;
  let end = text.indexOf("{", at) + 1;
  while (balance && end < text.length) {
    if (text[end] === "{") balance++;
    if (text[end] === "}") balance--;
    end++;
  }
  assert.equal(balance, 0, start);
  return text.slice(at, end);
}
const temp = resolve(import.meta.dir, "🗑️generated", "component-bounds-pivot");
await mkdir(temp, { recursive: true });
const literals = (numbers: number[], type: string) => "[" + numbers.map(number => number + type).join(",") + "]";
const rows = fixture.boundsPivots.map(({ position, rotation, scale, points }) =>
  `(LowpolyTransform { position:${literals(position,"f32")},rotation:${literals(rotation,"f32")},scale:${literals(scale,"f32")} },[${points.map(point=>literals(point,"f64"))}])`
).join(",");
const rust = [
  "struct LowpolyTransform { position:[f32;3],rotation:[f32;3],scale:[f32;3] }",
  "#[derive(Default,Clone,Copy,Debug)]" + item(source, "pub enum LowpolyPivot"),
  item(axes, "pub fn euler_degrees_to_quaternion"),
  item(axes, "pub fn quaternion_rotation_rows"),
  item(source, "fn product"),
  item(source, "pub fn world_origin_in"),
  source.includes("fn bounds_center(") ? item(source,"fn bounds_center(") : "",
  "impl LowpolyPivot {" + item(source,"pub fn of(") + (source.includes("fn component_pivot_in_mesh(") ? item(source,"pub fn component_pivot_in_mesh(") : "fn component_pivot_in_mesh(self,_object:&LowpolyTransform,points:&[[f64;3]],last:Option<[f64;3]>)->[f64;3]{self.of(points,[0.0;3],last,[0.0;3])}") + "}",
  `fn main(){ for (object,points) in [${rows}] { let p=LowpolyPivot::Bounds.component_pivot_in_mesh(&object,&points,None); println!("{} {} {}",p[0],p[1],p[2]); } }`,
].join("\n");
await Bun.write(temp+"/main.rs",rust);
const compile=Bun.spawnSync(["repo","tools","exec","--light","rustup","--","run","stable","rustc","--edition=2021",temp+"/main.rs","-o",temp+"/main"],{stdout:"inherit",stderr:"pipe"});
assert.equal(compile.exitCode,0,compile.stderr.toString());
const execution=Bun.spawnSync([temp+"/main"],{stdout:"pipe",stderr:"inherit"});
assert.equal(execution.exitCode,0);
const actual=execution.stdout.toString().trim().split("\n");
for(const [index,row] of fixture.boundsPivots.entries()){
  const [x,y,z]=row.rotation.map((degrees:number)=>degrees*Math.PI/180);
  const matrix=new Matrix4().compose(new Vector3().fromArray(row.position),new Quaternion().setFromEuler(new Euler(x,y,z,"XYZ")),new Vector3().fromArray(row.scale));
  const box=new Box3().setFromPoints(row.points.map((point:number[])=>new Vector3().fromArray(point).applyMatrix4(matrix)));
  const expected=box.getCenter(new Vector3()).applyMatrix4(matrix.clone().invert()).toArray();
  const fromRust=actual[index]!.split(" ").map(Number);
  for (const [axis,value] of expected.entries()) {
    assert.ok(Math.abs(value-fromRust[axis]!)<1e-8,`case ${index}, axis ${axis}: ${value} vs ${fromRust[axis]}`);
    assert.ok(Math.abs(value-row.local[axis])<1e-8,`fixture ${index}, axis ${axis}`);
  }
}
console.log("Component bounds pivot agrees with Three.js after a rotated, nonuniform placement.");
