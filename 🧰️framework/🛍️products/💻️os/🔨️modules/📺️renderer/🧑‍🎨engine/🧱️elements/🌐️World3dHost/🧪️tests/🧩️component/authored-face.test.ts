import { expect, test } from "bun:test";
import { BufferGeometry, Float32BufferAttribute, Mesh, MeshBasicMaterial, OrthographicCamera, Raycaster, Vector3 } from "three";
import { mergeWorldSelectionWithLeftoverV1, world3dComponentInteractionTarget, world3dSelectionForDeclaredGranularity } from "../../🔗️instance-selection/🟦️.ts";
import { mergeReferencedMarqueeComponents, resolveMarqueeComponentIds, resolveReferencedMarqueeComponents } from "../../🎯️marquee-and-bridges/🟦️.tsx";
import multi from "./referenced-marquee.json";

test("a raycast maps the authored face and projects its selection", () => {
  const geometry = new BufferGeometry();
  const material = new MeshBasicMaterial();
  try {
    geometry.setAttribute("position", new Float32BufferAttribute([0,0,0, 1,0,0, 0,1,0, 2,0,0, 3,0,0, 2,1,0], 3));
    const hit = new Raycaster(new Vector3(2.2,0.2,1),new Vector3(0,0,-1)).intersectObject(new Mesh(geometry,material))[0];
    expect(hit?.faceIndex).toBe(1);
    const target = "scope:1:4:face5:solid1:2";
    const instances = [{ id:"solid-object", meshId:"mesh", interactionId:"solid-target" }];
    const meshes = [{ id:"mesh", data:{ positions:[], indices:[], normals:[], faceIds:[0,2], componentReferences:{ face:["base","top",target] } } }];
    const face = meshes[0]!.data.faceIds[hit!.faceIndex!]!;
    expect(world3dComponentInteractionTarget(instances,meshes,"solid-object","face",face)).toEqual({granularity:"face",id:target});
    const selection = world3dSelectionForDeclaredGranularity({ ids:[target] },"face",instances,meshes);
    expect(selection.activeObjectId).toBe("solid-object");
    expect(selection.componentIds).toEqual([2]);
    expect(world3dComponentInteractionTarget(instances,meshes,"solid-object","face",3)).toBeUndefined();
    const overlay={ids:[target],hoveredId:target,gumballActive:false,gumballAnchorId:target};
    const pending=mergeWorldSelectionWithLeftoverV1({ids:[],targets:{face:true}},overlay,instances,meshes);
    expect(pending.ids).toEqual([target]);
    const projected=world3dSelectionForDeclaredGranularity(pending,"face",instances,meshes);
    expect(projected.componentIds).toEqual([2]);
    expect(projected.hoveredComponent).toEqual({objectId:"solid-object",mode:"face",id:2});
    expect(projected.targets).toEqual({face:true});
    expect([0,2].flatMap(id=>world3dComponentInteractionTarget(instances,meshes,"solid-object","face",id) ?? [])).toEqual([{granularity:"face",id:"base"},{granularity:"face",id:target}]);
  } finally { geometry.dispose(); material.dispose(); }
});

test("marquee finds faces of two solids without an active object", () => {
  const camera = new OrthographicCamera(-5,5,5,-5,0.1,100);
  camera.position.set(0,0,10);camera.lookAt(0,0,0);camera.updateMatrixWorld();camera.updateProjectionMatrix();
  const instances=multi.solids.map(row=>({id:row.object,meshId:row.object,position:row.position as [number,number,number]}));
  const meshes=multi.solids.map(row=>({id:row.object,data:{positions:multi.positions,indices:[0,1,2],normals:[],faceIds:[0],componentReferences:{face:[row.target]}}}));
  const hits=resolveReferencedMarqueeComponents(instances,meshes,"face",[{x:0,y:0},{x:100,y:100}],{width:100,height:100} as DOMRect,camera,"rectangle","full")!;
  expect(hits).toEqual(multi.expected);
  expect(mergeReferencedMarqueeComponents(instances,meshes,"face","replace",[],hits)).toEqual(multi.expected);
  expect(mergeReferencedMarqueeComponents(instances,meshes,"face","subtractive",["face-a","face-b"],[hits[0]!])).toEqual([multi.expected[1]]);
  const ambiguous=meshes.map(mesh=>({...mesh,data:{...mesh.data,componentReferences:{face:["duplicate"]}}}));
  expect(mergeReferencedMarqueeComponents(instances,ambiguous,"face","replace",[],[{objectId:"solid-a",id:0,target:"duplicate"}])).toEqual([]);
  const mixed=[meshes[0]!,{...meshes[1]!,data:{...meshes[1]!.data,componentReferences:undefined}}];
  expect(resolveReferencedMarqueeComponents(instances,mixed,"face",[{x:0,y:0},{x:100,y:100}],{width:100,height:100} as DOMRect,camera,"rectangle","full")).toBeNull();
  const merged=mergeWorldSelectionWithLeftoverV1({ids:[]},{ids:hits.map(hit=>hit.target),hoveredId:null,gumballActive:false,gumballAnchorId:null},instances,meshes);
  expect(merged.ids).toEqual(["face-a","face-b"]);
});

test("marquee uses the transformed face and resolves the same authored target", () => {
  const camera = new OrthographicCamera(-5,5,5,-5,0.1,100);
  camera.position.set(0,0,10); camera.lookAt(0,0,0); camera.updateMatrixWorld(); camera.updateProjectionMatrix();
  const half = Math.SQRT1_2;
  const instances = [{id:"solid-object",meshId:"mesh",position:[2,0,0] as [number,number,number],scale:[2,2,1] as [number,number,number],rotation:[0,0,half,half] as [number,number,number,number]}];
  const meshes = [{id:"mesh",data:{positions:[0,0,0,1,0,0,0,1,0],indices:[0,1,2],normals:[],faceIds:[2],componentReferences:{face:["base","top","face-target"]}}}];
  const hits=resolveMarqueeComponentIds(instances,meshes,"face","solid-object",[{x:49,y:29},{x:71,y:51}],{width:100,height:100} as DOMRect,camera,"rectangle","full");
  expect(hits).toEqual([2]);
  expect(hits.map(id=>world3dComponentInteractionTarget(instances,meshes,"solid-object","face",id))).toEqual([{granularity:"face",id:"face-target"}]);
  const grouped=[{id:"mesh",data:{...meshes[0]!.data,positions:[0,0,0,1,0,0,0,1,0,4,0,0,5,0,0,4,1,0],indices:[0,1,2,3,4,5],faceIds:[2,2]}}];
  const rectangle=[{x:49,y:29},{x:71,y:51}];
  expect(resolveMarqueeComponentIds(instances,grouped,"face","solid-object",rectangle,{width:100,height:100} as DOMRect,camera,"rectangle","full")).toEqual([]);
  expect(resolveMarqueeComponentIds(instances,grouped,"face","solid-object",rectangle,{width:100,height:100} as DOMRect,camera,"rectangle","partial")).toEqual([2]);
});
