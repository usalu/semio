import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join,resolve } from "node:path";
import { Matrix4,Vector3 } from "three";
import Parser from "web-tree-sitter";
const dir=join(import.meta.dirname,"🗑️generated","bim-ifc-slab-placement-stage"),sha=(b:Uint8Array)=>Bun.SHA256.hash(b,"hex");
const bytes=await readFile(join(dir,"review.json"));assert.equal(sha(bytes),"05377a97f1ae3ca344395e8ad32383fb5e02136bf336f110202b82355632db2c");
const review=JSON.parse(bytes.toString());assert.equal(review.baseReviewSha256,"59ed9ce01a54e7e982a076a67d96b89719b98ba13cae56797bf2920a7f257e33");
const files=await Promise.all(review.changes.map(async (r:any)=>{const b=await readFile(join(dir,r.after));assert.equal(sha(b),r.after);return b.toString()}));
assert.equal(review.changes[0].before,"1ee73146b126bd9b60f5884488a08b4209e0a71bbcc2ae8a47cf420b24358ee2");
assert.equal(review.changes[1].before,"8b593141e9d5c2b9f4708284352c88830d97c8e9edc88532ca92d21e8ffe54b2");
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules","tree-sitter-wasms","out","tree-sitter-rust.wasm")));
for(const file of files){const tree=parser.parse(file);assert.ok(tree&&!tree.rootNode.hasError(),"Rust syntax");}
const [source,notes]=files;const slab=source.split("fn slab(i:")[1]!.split("fn column_frame(")[0]!;
for(const token of ["from_json_str::<Slab>","slab_body_frame(&to_building, &body)","frame.point([point[0], point[1], 0.0])","Section::Rectangle { width, depth, .. }","unsupported-slab-frame"])assert.ok(slab.includes(token),token);
assert.ok(notes.includes("unsupported-slab-frame"));assert.ok(source.includes("body.profile_frame.transformed_by(&solid)"));assert.ok(source.includes("if vector[2] > 0.0 { body.depth } else { 0.0 }"));
const vectors=JSON.parse(await readFile(join(import.meta.dirname,"bim-ifc-slab-placement-vectors.json"),"utf8"));
const matrix=(v:any)=>new Matrix4().makeRotationZ(v.yaw*Math.PI/180).setPosition(...v.origin),near=(a:number,b:number)=>assert.ok(Math.abs(a-b)<1e-8,JSON.stringify({a,b}));
for(const c of vectors.cases){
 const solid=matrix(c.product).multiply(matrix(c.solid)), frame=solid.clone().multiply(matrix(c.profile));
 const d=new Vector3(...c.direction).transformDirection(solid);
 const allowed=Math.abs(d.x)<1e-9&&Math.abs(d.y)<1e-9&&Math.abs(d.z)>1-1e-9;
 assert.equal(allowed,c.expected!==null,c.name);if(!allowed)continue;
 const p=new Vector3().setFromMatrixPosition(frame),z2=p.z+d.z*c.depth;
 near(Math.max(p.z,z2),c.expected.top);near(Math.min(p.z,z2),c.expected.bottom);
 near(p.x,c.expected.centre[0]);near(p.y,c.expected.centre[1]);
 const x=new Vector3(1,0,0).transformDirection(frame);near(Math.atan2(x.y,x.x)*180/Math.PI,c.expected.yaw);
 if(c.corners){const [w,h]=c.size;for(const [i,[x,y]] of [[-w/2,-h/2],[w/2,-h/2],[w/2,h/2],[-w/2,h/2]].entries()){const point=new Vector3(x,y,0).applyMatrix4(frame);near(point.x,c.corners[i][0]);near(point.y,c.corners[i][1]);}}
}
console.log("Pinned slab sources, tree-sitter and "+vectors.cases.length+" three.js frame vectors passed");
