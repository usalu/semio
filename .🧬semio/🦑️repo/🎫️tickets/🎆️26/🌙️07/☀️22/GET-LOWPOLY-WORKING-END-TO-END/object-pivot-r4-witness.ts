/** 🎯️ Compares the actual object-transform leaf with the visible mesh-centred pivot. */
import { strict as assert } from "node:assert";
import { mkdirSync, writeFileSync } from "node:fs";
import { Matrix4, Vector3 } from "three";
const file = "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧲️transform/🦀️.rs";
const modelFile = "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🌐️model/🦀️.rs";
const source = await Bun.file(file).text();
const model = await Bun.file(modelFile).text();
function functionText(marker: string) { const start=source.indexOf(marker); assert(start>=0); const open=source.indexOf("{",start);let i=open+1,depth=1;while(depth&&i<source.length){if(source[i]==="{")depth++;else if(source[i]==="}")depth--;i++;}assert.equal(depth,0);return source.slice(start,i); }
const pivot = model.slice(model.indexOf("fn gumball_pivot("),model.indexOf("fn placed_pivot_vertex("));
assert(pivot.includes("mesh.vertex_count()") && pivot.includes("pivot.of_iter(points"), "current Model computes its pivot from placed geometry");
const leaves = functionText("fn object_leaves(");
assert(leaves.includes("object.transform.position") && leaves.includes("pivot_kind.of(&origins"), "current commit computes its pivot from object origins");
const rust = `
type Matrix=[[f64;3];3];
${functionText("fn product(")}
${functionText("fn apply(")}
${functionText("fn axis_matrix(")}
#[derive(Clone,Copy)] enum LowpolyPivot{Median}
impl LowpolyPivot{fn of(self,points:&[[f64;3]],_: [f64;3],_:Option<[f64;3]>,_: [f64;3])->[f64;3]{std::array::from_fn(|i|points.iter().map(|p|p[i]).sum::<f64>()/points.len() as f64)}}
#[derive(Clone)] struct Transform{position:[f32;3],rotation:[f32;3],scale:[f32;3]}
struct LowpolyObject{id:String,transform:Transform}
enum LowpolyGumballMotion{Translate([f32;3]),Rotate{axis:[f32;3],angle:f32},Scale{factor:[f32;3],frame:Option<[f32;4]>}}
struct MoveObject{id:String,new_position:[f32;3]} struct RotateObject{id:String,new_rotation:[f32;3]} struct ScaleObject{id:String,new_scale:[f32;3]}
enum LowpolyMutation{MoveObject(MoveObject),RotateObject(RotateObject),ScaleObject(ScaleObject)}
fn turned_rotation(_:[f32;3],_:[f32;3],_:f32)->[f32;3]{[0.0,0.0,90.0]}
${leaves}
fn main(){let object=LowpolyObject{id:"a".into(),transform:Transform{position:[0.0;3],rotation:[0.0;3],scale:[1.0;3]}};let result=object_leaves(&[&object],LowpolyPivot::Median,None,LowpolyGumballMotion::Rotate{axis:[0.0,0.0,1.0],angle:std::f32::consts::FRAC_PI_2});assert_eq!(result.len(),1);assert!(matches!(&result[0],LowpolyMutation::RotateObject(_)));println!("origin remains 0 0 0");}
`;
const dir=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️22/GET-LOWPOLY-WORKING-END-TO-END/🗑️generated/object-pivot";mkdirSync(dir,{recursive:true});writeFileSync(`${dir}/main.rs`,rust);
const build=Bun.spawnSync(["rustup","run","stable","rustc","--edition","2024",`${dir}/main.rs`,"-o",`${dir}/main`],{env:process.env,stderr:"pipe"});assert.equal(build.exitCode,0,build.stderr.toString());
const run=Bun.spawnSync([`${dir}/main`],{stderr:"pipe"});assert.equal(run.exitCode,0,run.stderr.toString());
const origin=new Vector3(0,0,0), centre=new Vector3(1,0,0), rotation=new Matrix4().makeRotationZ(Math.PI/2);
const committed=origin.clone().applyMatrix4(rotation);
const preview=origin.clone().sub(centre).applyMatrix4(rotation).add(centre);
assert(preview.distanceTo(committed)>1);
console.log(`Current object leaf keeps origin ${committed.toArray()}, while the visible-pivot preview moves it to ${preview.toArray()}.`);
