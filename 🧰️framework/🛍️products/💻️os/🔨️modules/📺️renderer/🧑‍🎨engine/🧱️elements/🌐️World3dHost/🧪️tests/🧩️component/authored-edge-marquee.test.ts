import { expect, test } from "bun:test";
import { OrthographicCamera } from "three";
import { resolveReferencedMarqueeComponents } from "../../🎯️marquee-and-bridges/🟦️.tsx";
import fixture from "./authored-edge.json";

test("edge marquee retains solid ownership without an active object", () => {
  const camera=new OrthographicCamera(-5,5,5,-5,0.1,100);camera.position.set(0,0,10);camera.lookAt(0,0,0);camera.updateMatrixWorld();camera.updateProjectionMatrix();
  const instances=[{id:"a",meshId:"a",position:[-2,0,0] as [number,number,number]},{id:"b",meshId:"b",position:[2,0,0] as [number,number,number]}];
  const meshes=instances.map(instance=>({id:instance.id,data:{positions:[],indices:[],normals:[],edgePositions:fixture.positions,edgeIds:fixture.edgeIds,componentReferences:{edge:fixture.references.map(label=>`${instance.id}:${label}`)}}}));
  const hits=resolveReferencedMarqueeComponents(instances,meshes,"edge",[{x:0,y:0},{x:100,y:100}],{width:100,height:100} as DOMRect,camera,"rectangle","full");
  expect(hits).toEqual([{objectId:"a",id:0,target:"a:edge-outline"},{objectId:"a",id:4,target:"a:edge-opening"},{objectId:"b",id:0,target:"b:edge-outline"},{objectId:"b",id:4,target:"b:edge-opening"}]);
});
