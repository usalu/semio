import { expect, test } from "bun:test";
import { BufferGeometry, Float32BufferAttribute, LineBasicMaterial, LineSegments, Raycaster, Vector3 } from "three";
import { world3dComponentInteractionTarget, world3dLinePick, world3dSelectionForDeclaredGranularity } from "../../🔗️instance-selection/🟦️.ts";
import fixture from "./authored-edge.json";

test("outline and opening cap segments pick the same authored edge on both caps", () => {
  const geometry=new BufferGeometry(), material=new LineBasicMaterial();
  try {
    geometry.setAttribute("position",new Float32BufferAttribute(fixture.positions,3));
    const lines=new LineSegments(geometry,material);
    const instances=[{id:"solid",meshId:"mesh"}];
    const meshes=[{id:"mesh",data:{positions:[],indices:[],normals:[],edgePositions:fixture.positions,edgeIds:fixture.edgeIds,componentReferences:{edge:fixture.references}}}];
    for (const row of fixture.cases) {
      const ray=new Raycaster(new Vector3(row.point[0]!,row.point[1]!,row.point[2]!+0.2),new Vector3(0,0,-1),0,0.3);
      ray.params.Line={threshold:0.02};
      const hit=ray.intersectObject(lines)[0];
      expect(hit?.index).toBe(row.expectedIndex);
      const picked=world3dLinePick(fixture.edgeIds,hit?.index,true,false);
      expect(picked).toEqual({mode:"edge",id:row.edge});
      const target=world3dComponentInteractionTarget(instances,meshes,"solid","edge",row.edge);
      expect(target).toEqual({granularity:"edge",id:row.target});
      const selection=world3dSelectionForDeclaredGranularity({ids:[row.target]},"edge",instances,meshes);
      expect(selection.componentIds).toEqual([row.edge]);
    }
  } finally {geometry.dispose();material.dispose()}
});

