/** 🖋️ Compares exact Rust DXF reference clipping with independent Three.js geometry. */
import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { Box3, Ray, Vector3 } from "three";

const here = import.meta.dir, generated = join(here, "🗑️generated");
const fragment = JSON.parse(readFileSync(join(here, "bim-dxf-used-patterns-fragment-0828.json"), "utf8"));
const row = fragment.find((entry) => entry.path.endsWith("🖋️dxf/🦀️.rs"));
const staged = readFileSync(join(generated, "sheet-objects", row.after), "utf8");
assert.equal(Bun.SHA256.hash(staged, "hex"), row.after);
const handler = staged.slice(staged.indexOf("    fn layer("), staged.indexOf("    /// 🔤️ A text"));
const under = staged.slice(staged.indexOf("    fn underlay("), staged.indexOf("    /// 🔤️ The lines of a view text"));
const aci = staged.slice(staged.indexOf("fn aci("), staged.indexOf("/// 🗂️ The DXF document"));
const clipPath = resolve(row.path.replace(/🦀️\.rs$/u, "✂️clip/🦀️.rs"));
const clip = readFileSync(clipPath, "utf8");
assert.equal(Bun.SHA256.hash(clip, "hex"), "527e6b1a83d683551e1693aaa3bf0d35c9d0bebde88577c0a2c954303a733613");
const clipModule = clip.replace(/use semio_s_artifact_bim_model_plan_linework[^;]+;/u, "use super::{PlanBounds, PlanVertex};");
const vector = JSON.parse(readFileSync(join(here, "bim-sheet-dxf-underlays-vector.json"), "utf8"));
const [x, y, width, height] = vector.rect;
const bounds = new Box3(new Vector3(x,y,-1),new Vector3(x+width,y+height,1));
const point = (p) => new Vector3(p[0],p[1],0);
const onDxf = (p) => [p.x, vector.paperHeight - p.y];
const oracle = vector.paths.map(({points, closed, expected}) => {
  const shape = points.map(point);
  if (closed) {
    assert.ok(shape.every(p => bounds.containsPoint(p)));
    return shape.map(onDxf);
  }
  const [a,b] = shape;
  const direction = b.clone().sub(a).normalize();
  const entry = bounds.containsPoint(a) ? a : new Ray(a, direction).intersectBox(bounds,new Vector3());
  const exit = bounds.containsPoint(b) ? b : new Ray(b, direction.clone().negate()).intersectBox(bounds,new Vector3());
  const projected = entry && exit ? [onDxf(entry),onDxf(exit)] : [];
  assert.deepEqual(projected, expected);
  return projected;
}).filter(vertices => vertices.length);
const decimal = n => Number.isInteger(n) ? n+".0" : String(n);
const cases = vector.paths.map(path =>
  "page.underlay(&window, &VectorStroke { points: vec![" +
  path.points.map(pair => "["+pair.map(decimal).join(",")+"]").join(",") +
  "], closed: "+path.closed+", colour: Some([1.0,0.0,0.0]), dashed: true });"
).join("\n");
const main = `
#[derive(Clone, Copy, Debug, PartialEq)] struct PlanVertex {x:f64,y:f64,bulge:f64}
struct PlanBounds {min_x:f64,min_y:f64,max_x:f64,max_y:f64}
struct PaperRect {x:f64,y:f64,w:f64,h:f64}
impl PaperRect { fn right(&self)->f64{self.x+self.w} fn bottom(&self)->f64{self.y+self.h} }
struct VectorStroke {points:Vec<[f64;2]>,closed:bool,colour:Option<[f64;3]>,dashed:bool}
#[derive(PartialEq)] enum DxfValue { Str { value: String }, Int(i64) }
struct DxfVertex {x:f64,y:f64,z:f64,bulge:f64,unknown_group_codes:Vec<(i32,DxfValue)>}
struct DxfPolyline {vertices:Vec<DxfVertex>,closed:bool,layer:String,unknown_group_codes:Vec<(i32,DxfValue)>}
enum DxfEntity {Polyline(DxfPolyline)}
struct Page {height:f64,layers:Vec<String>,entities:Vec<DxfEntity>}
const UNDERLAY_LAYER:&str="sheet-underlay";
const DASHED:&str="DASHED";
fn int(value:i64)->DxfValue{DxfValue::Int(value)}
fn snap(n:f64)->f64{(n*1000000.0).round()/1000000.0}
mod clip { ${clipModule} }
impl Page { ${handler} ${under} }
${aci}
fn main() {
    let window = PaperRect { x:${decimal(x)}, y:${decimal(y)}, w:${decimal(width)}, h:${decimal(height)} };
    let mut page=Page { height:${decimal(vector.paperHeight)}, layers: vec![], entities: vec![] };
    ${cases}
    assert_eq!(page.layers, ["sheet-underlay"]);
    for (i,DxfEntity::Polyline(line)) in page.entities.into_iter().enumerate() {
        assert_eq!(line.layer,"sheet-underlay");
        assert_eq!(line.closed,i!=0);
        assert!(line.unknown_group_codes.contains(&(6,DxfValue::Str{value:"DASHED".into()})));
        assert!(line.unknown_group_codes.contains(&(62,DxfValue::Int(1))));
        println!("{:?}",line.vertices.into_iter().map(|vertex|[vertex.x,vertex.y]).collect::<Vec<_>>());
    }
}
`;
const work = mkdtempSync(join(generated,"sheet-dxf-vectors-"));
try {
  const source = join(work,"check.rs"), executable = join(work,process.platform==="win32" ? "check.exe" : "check");
  writeFileSync(source,main);
  const compiled = Bun.spawnSync(["rustc","--edition=2024","-Awarnings",source,"-o",executable]);
  assert.equal(compiled.exitCode,0,compiled.stderr.toString());
  const result=Bun.spawnSync([executable]);
  assert.equal(result.exitCode,0,result.stderr.toString());
  assert.deepEqual(result.stdout.toString().trim().split("\n").map(line=>JSON.parse(line)),oracle);
  console.log("Exact Rust underlay clipping and entity geometry agree with Three.js on all three cases.");
} finally { rmSync(work,{recursive:true,force:true}); }
