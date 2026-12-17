import { expect, test } from "bun:test";
import { OrthographicCamera } from "three";
import { resolveReferencedMarqueeComponents } from "../../🎯️marquee-and-bridges/🟦️.tsx";
import fixture from "./authored-vertex-marquee.json";

test("vertex marquee retains two solid owners and excludes refined points", () => {
  const camera=new OrthographicCamera(-5,5,5,-5,0.1,100);camera.position.set(0,0,10);camera.lookAt(0,0,0);camera.updateMatrixWorld();camera.updateProjectionMatrix();
  const instances=[{id:"a",meshId:"a",position:[-2,0,0] as [number,number,number]},{id:"b",meshId:"b",position:[2,0,0] as [number,number,number]}];
  const meshes=instances.map(instance=>({id:instance.id,data:{positions:fixture.positions,indices:[],normals:[],vertexIds:fixture.vertexIds,componentReferences:{vertex:fixture.references.map(label=>`${instance.id}:${label}`)}}}));
  const hits=resolveReferencedMarqueeComponents(instances,meshes,"vertex",[{x:0,y:0},{x:100,y:100}],{width:100,height:100} as DOMRect,camera,"rectangle","full");
  expect(hits).toEqual([{objectId:"a",id:0,target:"a:base-outline"},{objectId:"a",id:3,target:"a:top-opening"},{objectId:"b",id:0,target:"b:base-outline"},{objectId:"b",id:3,target:"b:top-opening"}]);
});
