/** 📐 Proves stepped DXF clipping against recorded geometry vectors, Three.js and the exact prior Rust clipper. */
import assert from "node:assert/strict";
import { readFileSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Box3, Vector3 } from "three";
import Parser from "web-tree-sitter";
const here=import.meta.dir, generated=join(here,"🗑️generated");
const [row]=JSON.parse(readFileSync(join(here,"bim-dxf-clip-cursor-fragment-1633.json"),"utf8"));
const vector=JSON.parse(readFileSync(join(here,"bim-dxf-clip-cursor.json"),"utf8"));
const digest=value=>Bun.SHA256.hash(value,"hex");
const sourceAnchor=readFileSync(join(generated,"ame-source.json"));
assert.equal(digest(sourceAnchor),"f0a12f482f69f6aa4188ba8281b478581c5b6199e5b84883105b17b3da28055e");
const {snapshot}=JSON.parse(sourceAnchor);
const before=readFileSync(join(snapshot,row.path),"utf8"), after=readFileSync(join(generated,"sheet-objects",row.after),"utf8");
assert.equal(digest(before),row.before);
assert.equal(digest(after),row.after);
const dependency=join(process.cwd(),"node_modules");
await Parser.init({locateFile:()=>join(dependency,"web-tree-sitter/tree-sitter.wasm")});
const parser=new Parser();
parser.setLanguage(await Parser.Language.load(join(dependency,"tree-sitter-wasms/out/tree-sitter-rust.wasm")));
const tree=parser.parse(after);
assert.equal(tree.rootNode.hasError(),false);
tree.delete();
const [x0,y0,x1,y1]=vector.bounds;
const box=new Box3(new Vector3(x0,y0,0),new Vector3(x1,y1,0));
const linear=vector.cases.find(row=>row.id==="across");
assert.deepEqual(linear.vertices.map(([x,y,z])=>box.clampPoint(new Vector3(x,y,z),new Vector3()).toArray()),linear.rings[0]);
const include=(source, name)=>"mod "+name+" {\n"+source.split("\n").filter(line=>!line.startsWith("//!")).join("\n")
  .replace(/use semio_s_artifact_bim_model_plan_linework[^;]+;/u,"use super::{PlanBounds, PlanVertex};")
  .replaceAll(", semio_framework_value::RetireOwned","").replaceAll("#[derive(semio_framework_value::RetireOwned)]","")+"\n}\n";
const rv=value=>Number.isInteger(value)?value+".0":String(value);
const point=([x,y,b])=>"PlanVertex{x:"+rv(x)+",y:"+rv(y)+",bulge:"+rv(b)+"}";
const rvList=vertices=>"&["+vertices.map(point).join(",")+"]";
const cases=vector.cases.map(item=>{
  const id=JSON.stringify(item.id), closed=item.closed, vertices=rvList(item.vertices);
  const asserted=item.rings===undefined?"":`assert_eq!(actual.iter().map(|piece|piece.vertices.as_slice()).collect::<Vec<_>>(), vec![${item.rings.map(rvList).join(",")}]);`;
  return `{ let actual=compare(${id},${vertices},${closed},&bounds); ${asserted} }`;
});
const main=`
use std::cell::Cell;
#[derive(Clone, Copy, PartialEq, Debug)] struct PlanVertex {x:f64,y:f64,bulge:f64}
struct PlanBounds {min_x:f64,min_y:f64,max_x:f64,max_y:f64}
fn compare(id:&str,path:&[PlanVertex],closed:bool,bounds:&PlanBounds)->Vec<new::Piece>{
    let baseline=old::clip_path(path,closed,bounds);
    let actual=new::clip_path(path,closed,bounds);
    assert_eq!(actual.iter().map(|p|(p.closed,&p.vertices)).collect::<Vec<_>>(),
        baseline.iter().map(|p|(p.closed,&p.vertices)).collect::<Vec<_>>(),"{id}");
    let mut cursor=new::ClipCursor::default();
    let mut turns=0;
    for _ in 0..(2*path.len()+4) {
        let fetched=Cell::new(0);
        let event=cursor.step(path.len(),|i|{fetched.set(fetched.get()+1);path[i]},closed,bounds);
        assert!(fetched.get()<=2);
        turns+=1;
        if let new::ClipStep::Done{..}=event {break;}
    }
    assert!(turns < 2*path.len()+4);
    actual
}
fn main(){
    let bounds=PlanBounds{min_x:${rv(x0)},min_y:${rv(y0)},max_x:${rv(x1)},max_y:${rv(y1)}};
    ${cases.join("\n")}
    let mut bits=1604238723_u64;
    let mut random=||{bits=bits.wrapping_mul(6364136223846793005).wrapping_add(1);(bits>>32) as u32};
    for k in 0..2048 {
        let path:Vec<_>=(0..random()%31).map(|_|PlanVertex{
            x:f64::from(random()%37)-13.0,y:f64::from(random()%37)-13.0,
            bulge:[-2.0,-0.5,-0.125,0.0,0.0,0.125,0.5,2.0][(random()%8) as usize],
        }).collect();
        compare(&k.to_string(),&path,k%2==0,&bounds);
    }
    let long:Vec<_>=(0..100_000).map(|i|PlanVertex{x:f64::from(i%9)+0.5,y:1.0,bulge:0.0}).collect();
    compare("large visible path",&long,false,&bounds);
    println!("Exact DXF clipping matches legacy output and limits each turn to two input vertices");
}
`;
const scratch=mkdtempSync(join(generated,"clip-cursor-"));
try {
  const input=join(scratch,"main.rs"), executable=join(scratch,process.platform==="win32"?"check.exe":"check");
  writeFileSync(input,include(before,"old")+include(after,"new")+main);
  const compiled=Bun.spawnSync(["rustc","--edition=2024","-Awarnings",input,"-o",executable]);
  assert.equal(compiled.exitCode,0,compiled.stderr.toString());
  const run=Bun.spawnSync([executable]);
  assert.equal(run.exitCode,0,run.stderr.toString());
  console.log(run.stdout.toString().trim());
} finally {
  rmSync(scratch,{recursive:true,force:true});
}
