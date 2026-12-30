/** 🧭 Checks the exact native preview and guest axis conversion against the shared Three.js fixture. */
import * as assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { resolve } from "node:path";
import { Matrix4, Quaternion, Vector3 } from "three";

const sourceRoot = process.argv[2] ?? ".";
const fixture = await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧩️component/component-scale-frame.json").json();
const source = {
  bridge: await Bun.file(resolve(sourceRoot, "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌉️args-bridge/🦀️.rs")).text(),
  axes: await Bun.file(resolve(sourceRoot, "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧭️axes/🦀️.rs")).text(),
  diff: await Bun.file(resolve(sourceRoot, "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs")).text(),
  native: await Bun.file(resolve(sourceRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🌉️bridge/🖌️overlays-and-gumball/🦀️.rs")).text(),
  lock: await Bun.file(resolve(sourceRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧩️components/🔐️gumball-lock/🦀️.rs")).text(),
};
function rustItem(text: string, start: string): string {
  const offset = text.indexOf(start);
  assert.ok(offset >= 0, start);
  let balance = 1;
  let index = text.indexOf("{", offset) + 1;
  while (balance && index < text.length) {
    if (text[index] === "{") balance++;
    if (text[index] === "}") balance--;
    index++;
  }
  assert.equal(balance, 0, start);
  return text.slice(offset, index);
}
const cases = [
  fixture,
  { frame: new Quaternion().setFromAxisAngle(new Vector3(1, -3, 5).normalize(), 0.84).toArray(), factors: [0.25, 2.7, 0.8], pivot: [0.5,-2,7], point: [4,1,-1] },
];
const temp = resolve(import.meta.dir, "🗑️generated", "component-scale-frame");
await mkdir(temp, { recursive: true });
const literals = cases.map(test => [test.frame, test.factors, test.pivot, test.point].map(values => "[" + values.map(value => value + "f32").join(",") + "]").join(",")).map(row => "(" + row + ")").join(",");
const rust = [
  `#[derive(Copy,Clone,PartialEq)]
struct Vec3 { x:f32, y:f32, z:f32 }
impl Vec3 {
    fn new(x:f32,y:f32,z:f32)->Self { Self{x,y,z} }
    fn add(self,v:Self)->Self { Self::new(self.x+v.x,self.y+v.y,self.z+v.z) }
    fn sub(self,v:Self)->Self { self.add(v.scale(-1.0)) }
    fn scale(self,v:f32)->Self { Self::new(self.x*v,self.y*v,self.z*v) }
    fn cross(self,v:Self)->Self { Self::new(self.y*v.z-self.z*v.y,self.z*v.x-self.x*v.z,self.x*v.y-self.y*v.x) }
}
struct WorldComponentTransform { vertex_ids:Vec<u32> }
enum DslValue { Number(f64), Array(Vec<DslValue>) }
fn float(value:f64)->DslValue { DslValue::Number(value) }
fn float_of(value:&DslValue)->Option<f64> { if let DslValue::Number(n)=value {Some(*n)} else {None} }
fn put(entries:&mut Vec<(String,DslValue)>,key:&str,value:DslValue) {
    entries.retain(|(existing, _)| existing != key);
    entries.push((key.into(),value));
}`,
  rustItem(source.axes, "pub fn from_view"),
  rustItem(source.axes, "pub fn to_view"),
  rustItem(source.axes, "pub fn scale_from_view"),
  rustItem(source.bridge, "fn document_axes("),
  rustItem(source.bridge, "fn document_scale(").replace("use semio_s_artifact_lowpoly_lowpoly_model::axes::{from_view, scale_from_view};", ""),
  rustItem(source.diff, "pub fn lowpoly_oriented_scale_linear"),
  rustItem(source.lock, "pub fn gumball_turned"),
  "#[derive(Clone, Copy)]" + rustItem(source.native, "pub struct WorldComponentPreviewMotion"),
  rustItem(source.native, "impl WorldComponentPreviewMotion").replace("rotate_vector(scaled, self.axis, self.angle)", "unreachable!()"),
  `fn main() {
    for (frame, factors, pivot, point) in [${literals}] {
        let v = |[x,y,z]:[f32;3]| Vec3::new(x,y,z);
        let target = WorldComponentTransform{vertex_ids:vec![4]};
        let preview = WorldComponentPreviewMotion{target:&target,pivot:v(pivot),translation:v([0.0;3]),axis:v([0.0;3]),angle:0.0,scale:v(factors),scale_frame:frame};
        assert!(preview.point(5,v(point))==v(point));
        let p = preview.point(4,v(point));
        let mut args = vec![("scale_frame".into(),DslValue::Array(frame.map(f64::from).into_iter().map(float).collect()))];
        for (key,value) in ["sx","sy","sz"].into_iter().zip(factors) { args.push((key.into(),float(f64::from(value)))); }
        let decoded = document_scale(args);
        let find = |name| &decoded.iter().find(|(key,_)| key==name).unwrap().1;
        let DslValue::Array(items) = find("scale_frame") else { panic!("scale frame") };
        let rotation = std::array::from_fn(|i| float_of(&items[i]).unwrap() as f32);
        let factors = ["sx","sy","sz"].map(|key| float_of(find(key)).unwrap() as f32);
        let linear = lowpoly_oriented_scale_linear(factors, rotation, false).unwrap();
        let base = from_view(pivot.map(f64::from));
        let point = from_view(point.map(f64::from));
        let committed = to_view(std::array::from_fn(|row| base[row] + (0..3).map(|column| linear[row][column]*(point[column]-base[column])).sum::<f64>()));
        println!("{} {} {} {} {} {}",p.x,p.y,p.z,committed[0],committed[1],committed[2]);
    }
}`,
].join("\n");
await Bun.write(temp + "/main.rs", rust);
const binary = resolve(temp, process.platform === "win32" ? "main.exe" : "main");
const compile = Bun.spawnSync(["repo","tools","exec","--light","rustup","--","run","stable","rustc","--edition=2024",resolve(temp,"main.rs"),"-o",binary], { stdout:"inherit", stderr:"pipe" });
assert.equal(compile.exitCode, 0, compile.stderr.toString());
const execution = Bun.spawnSync([binary], { stdout:"pipe", stderr:"inherit" });
assert.equal(execution.exitCode, 0);
const rows = execution.stdout.toString().trim().split("\n");
assert.equal(rows.length, cases.length);
for (const [index, test] of cases.entries()) {
  const q = new Matrix4().makeRotationFromQuaternion(new Quaternion().fromArray(test.frame).normalize());
  const scale = new Matrix4().makeScale(test.factors[0], test.factors[1], test.factors[2]);
  const pivot = new Vector3().fromArray(test.pivot);
  const expected = new Vector3().fromArray(test.point).sub(pivot).applyMatrix4(q.clone().multiply(scale).multiply(q.clone().invert())).add(pivot).toArray();
  const actual = rows[index]!.split(" ").map(Number);
  for (const [axis, value] of [...expected, ...expected].entries()) assert.ok(Math.abs(value - actual[axis]!) < 4e-6, `case ${index}, component ${axis}: ${value} vs ${actual[axis]}`);
}
console.log("Native preview and guest committed component scale agree with Three.js on both fixtures.");
