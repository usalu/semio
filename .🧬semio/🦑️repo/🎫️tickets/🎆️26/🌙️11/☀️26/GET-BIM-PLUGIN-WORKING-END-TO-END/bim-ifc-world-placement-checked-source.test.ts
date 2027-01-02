import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join,resolve } from "node:path";
import { Matrix4,Vector3 } from "three";
import Parser from "web-tree-sitter";
const dir=join(import.meta.dirname,"🗑️generated","bim-ifc-world-placement-stage"),sha=(b:Uint8Array)=>Bun.SHA256.hash(b,"hex");
const bytes=await readFile(join(dir,"review.json"));assert.equal(sha(bytes),"579740b2191d8674ccc8b45629d3f68b0f0687b33ffb3621f5a9646b02b07953");
const review=JSON.parse(bytes.toString());assert.equal(review.baseReviewSha256,"c6dd86697b6dae9e3cf235c06451c5561811d19a86b82d6df8688eb0a0c364bd");assert.equal(review.readerParentReviewSha256,"59ed9ce01a54e7e982a076a67d96b89719b98ba13cae56797bf2920a7f257e33");
const befores=["91bc351c49db7877c7e3c7a12e2c69855ec220efa52aaa306ff67ba6a7e6a0b1","97086abc0d4acb83bfadff0aaa7ab06bf153b07cfb45b06b7444f4d9dfb1d8f2","091ed14eb45444578850e1d41659bcfef456232e187c1b52ae0595b0b6be2c3d","385f0e41cb0ee03e9767dcb5b0270e536d4f3adc1e2bf5885cc838f0a193a6a6","a13a864b26b2b2d1043a98ca5eb4a5e89103c240bf2b615cc7e17e84b443a5bc"];
assert.equal(review.changes.length,5);const files=await Promise.all(review.changes.map(async (row:any,n:number)=>{assert.equal(row.before,befores[n]);const b=await readFile(join(dir,row.after));assert.equal(sha(b),row.after);return b.toString()}));
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules","tree-sitter-wasms","out","tree-sitter-rust.wasm")));for(const source of files){const tree=parser.parse(source);assert.ok(tree&&!tree.rootNode.hasError(),"Rust syntax");}
const [reader,elements,notes,importer,spatial]=files;
const world=reader.split("pub fn world_status(&self")[1]!.split("fn plane_points(")[0]!;
for(const token of ["self.document.instances.len()","checkpoint == Some(next)","power.saturating_mul(2)","self.checked_axis_placement(placement)","if value.is_unset()","pub fn checked_world","self.world_status(value).0"])assert.ok(world.includes(token),token);
assert.ok(!world.includes("self.world("));assert.ok(!world.includes("Vec<"));
const slab=elements.split("fn slab(i:")[1]!.split("fn column_frame(")[0]!,column=elements.split("fn column(i:")[1]!.split("fn beam(i:")[0]!;
for(const part of [slab,column]){assert.ok(part.includes("i.checked_in_building("));assert.ok(part.includes("invalid-ifc-placement"));assert.ok(part.indexOf("from_json_str::<")<part.indexOf("i.checked_in_building("));}
assert.ok(notes.includes("invalid-ifc-placement"));assert.ok(importer.includes("invalid_building_world.contains(id)"));assert.equal((spatial.match(/i.doc.world_status\(&args\[5\]\)/g)??[]).length,2);assert.ok(spatial.includes("invalid_site_world.contains(&site)"));assert.ok(spatial.includes('invalid_building_world.insert("bldg-1".into())'));
const data=JSON.parse(await readFile(join(import.meta.dirname,"bim-ifc-world-placement-vectors.json"),"utf8"));
const matrix=(node:any)=>new Matrix4().makeRotationZ(node.yaw*Math.PI/180).setPosition(...node.origin);
for(const c of data.cases){
 const nodes=c.generateLinear?Array.from({length:c.generateLinear},(_,n)=>({id:n+1,parent:n+1===c.generateLinear?null:n+2,origin:[.01,0,0],yaw:0})):c.nodes;
 const start=c.start===null?null:(c.start??1),map=new Map(nodes.map((n:any)=>[n.id,n])),seen=new Set<number>(),ordered:any[]=[];let current=start,cycle=false,referenceValid=true;
 while(current!==null){if(!map.has(current)){referenceValid=false;break}if(seen.has(current)){cycle=true;referenceValid=false;break}seen.add(current);const n:any=map.get(current);if(n.axisValid===false)referenceValid=false;ordered.push(n);current=n.parent}
 assert.equal(referenceValid,c.expectedValid,c.name);assert.equal(cycle,c.expected==="cycle",c.name);
 let expected=new Matrix4();if(!cycle)for(const n of ordered.reverse())expected.multiply(matrix(n));
 let id=start,checkpoint=id,power=1,span=0,remaining=c.documentCount??nodes.length,steps=0,actual=new Matrix4(),valid=true;
 while(id!==null){const n:any=map.get(id);if(!n){valid=false;break}if(remaining===0){actual.identity();valid=false;break}remaining--;steps++;if(n.axisValid===false)valid=false;actual.premultiply(matrix(n));if(n.parent===null)break;span++;if(checkpoint===n.parent){actual.identity();valid=false;break}if(span===power){checkpoint=n.parent;power*=2;span=0}id=n.parent}
 assert.equal(valid,c.expectedValid,c.name);if(c.expectedOccurrence!==undefined)assert.equal(valid&&!c.invalidBuilding,c.expectedOccurrence,c.name);if(c.maxSteps)assert.ok(steps<=c.maxSteps,c.name);
 const a=new Vector3().setFromMatrixPosition(actual),b=new Vector3().setFromMatrixPosition(expected);assert.ok(a.distanceTo(b)<1e-8,c.name);
 const av=new Vector3(1,0,0).transformDirection(actual),bv=new Vector3(1,0,0).transformDirection(expected);assert.ok(av.distanceTo(bv)<1e-8,c.name);
}
console.log("Pinned checked placement sources, five Rust parses and "+data.cases.length+" three.js/model vectors passed");
