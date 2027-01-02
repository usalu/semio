import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join,resolve } from "node:path";
import { Matrix4,Vector3 } from "three";
import Parser from "web-tree-sitter";
const dir=join(import.meta.dirname,"🗑️generated","bim-ifc-world-placement-stage"),sha=(b:Uint8Array)=>Bun.SHA256.hash(b,"hex");
const bytes=await readFile(join(dir,"review.json"));assert.equal(sha(bytes),"4195752661aef47be847e2746e0bd1b47eb3ada042cfb745057c804fc5b3c7ad");
const review=JSON.parse(bytes.toString());assert.equal(review.baseReviewSha256,"59ed9ce01a54e7e982a076a67d96b89719b98ba13cae56797bf2920a7f257e33");
const row=review.changes[0],sourceBytes=await readFile(join(dir,row.after));assert.equal(sha(sourceBytes),row.after);assert.equal(row.before,"91bc351c49db7877c7e3c7a12e2c69855ec220efa52aaa306ff67ba6a7e6a0b1");
const source=sourceBytes.toString();await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules","tree-sitter-wasms","out","tree-sitter-rust.wasm")));const tree=parser.parse(source);assert.ok(tree&&!tree.rootNode.hasError(),"Rust syntax");
const world=source.split("pub fn world(&self")[1]!.split("fn plane_points(")[0]!;
for(const token of ["self.document.instances.len()","checkpoint == Some(next)","power.saturating_mul(2)","result.transformed_by(&self.axis_placement(placement))","return Rigid::IDENTITY"])assert.ok(world.includes(token),token);
assert.ok(!world.includes("self.world("));assert.ok(!world.includes("Vec<"));
const data=JSON.parse(await readFile(join(import.meta.dirname,"bim-ifc-world-placement-vectors.json"),"utf8"));
const matrix=(node:any)=>new Matrix4().makeRotationZ(node.yaw*Math.PI/180).setPosition(...node.origin);
for(const c of data.cases){
 const nodes=c.generateLinear?Array.from({length:c.generateLinear},(_,n)=>({id:n+1,parent:n+1===c.generateLinear?null:n+2,origin:[.01,0,0],yaw:0})):c.nodes;
 const map=new Map(nodes.map((n:any)=>[n.id,n])),seen=new Set<number>(),ordered:any[]=[];let current=c.start??1,cycle=false;
 while(map.has(current)){if(seen.has(current)){cycle=true;break}seen.add(current);const n:any=map.get(current);ordered.push(n);if(n.parent===null)break;current=n.parent}
 assert.equal(cycle,c.expected==="cycle",c.name);
 let expected=new Matrix4();if(!cycle)for(const n of ordered.reverse())expected.multiply(matrix(n));
 let id=c.start??1,checkpoint=id,power=1,span=0,remaining=c.documentCount??nodes.length,steps=0,actual=new Matrix4();
 for(;;){const n:any=map.get(id);if(!n)break;if(remaining===0){actual.identity();break}remaining--;steps++;actual.premultiply(matrix(n));if(n.parent===null)break;span++;if(checkpoint===n.parent){actual.identity();break}if(span===power){checkpoint=n.parent;power*=2;span=0}id=n.parent}
 if(c.maxSteps)assert.ok(steps<=c.maxSteps,c.name);
 const a=new Vector3().setFromMatrixPosition(actual),b=new Vector3().setFromMatrixPosition(expected);assert.ok(a.distanceTo(b)<1e-8,c.name);
 const av=new Vector3(1,0,0).transformDirection(actual),bv=new Vector3(1,0,0).transformDirection(expected);assert.ok(av.distanceTo(bv)<1e-8,c.name);
}
console.log("Pinned reader, tree-sitter and "+data.cases.length+" three.js chain vectors passed");
