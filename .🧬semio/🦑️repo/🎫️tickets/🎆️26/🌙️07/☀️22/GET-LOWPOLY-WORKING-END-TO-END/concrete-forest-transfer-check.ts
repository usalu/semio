import assert from "node:assert/strict";
import {Vector2,Vector3,ShapeUtils} from "three";
import {resolve} from "node:path";
const entry=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️22/GET-LOWPOLY-WORKING-END-TO-END/journeys/concrete-forest.ts";
const {assertForestTransfer}=await import(resolve(entry));
const example=(await Bun.file(entry).text()).match(/const source = "([^"]+)"/)[1];
const mesh=await Bun.file(example+"/🖼️assets/🧊️.mesh.json").json();
const transfer={positions:[],uvs:[],indices:[],vertexIds:[],faceIds:[]};
for(const [id,face] of mesh.faces.entries()){
  const base=transfer.vertexIds.length,outline=[];
  for(let index=face.halfedge;;){
    const edge=mesh.halfedges[index],vertex=mesh.vertices[edge.vertex];
    assert.equal(edge.face,id);
    outline.push(new Vector3(...vertex.position));transfer.positions.push(...vertex.position.map(Math.fround));transfer.uvs.push(...edge.uv.map(Math.fround));transfer.vertexIds.push(edge.vertex);
    index=edge.next;if(index===face.halfedge)break;
    assert(outline.length<=mesh.halfedges.length);
  }
  const normal=outline.reduce((sum,point,i)=>sum.add(point.clone().cross(outline[(i+1)%outline.length])),new Vector3());
  const drop=normal.toArray().map(Math.abs).indexOf(Math.max(...normal.toArray().map(Math.abs)));
  const triangles=ShapeUtils.triangulateShape(outline.map(p=>new Vector2(...p.toArray().filter((_,at)=>at!==drop))),[]);
  assert(triangles.length>0,`forest face ${id} is degenerate`);
  for(const triangle of triangles){transfer.faceIds.push(id);transfer.indices.push(...triangle.map(corner=>base+corner));}
}
assertForestTransfer(mesh,transfer);
const moved=structuredClone(transfer);moved.positions[0]+=0.01;assert.throws(()=>assertForestTransfer(mesh,moved),/moved on axis/);
const badUv=structuredClone(transfer);badUv.uvs[badUv.indices[0]*2]+=0.1;assert.throws(()=>assertForestTransfer(mesh,badUv),/authored vertex or UV/);
console.log({vertices:new Set(transfer.vertexIds).size,faces:new Set(transfer.faceIds).size,triangles:transfer.faceIds.length,rejectsMovedVertex:true,rejectsWrongUv:true});