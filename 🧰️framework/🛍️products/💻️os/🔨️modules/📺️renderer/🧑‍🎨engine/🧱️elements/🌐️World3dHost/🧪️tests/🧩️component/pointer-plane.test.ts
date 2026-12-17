import { expect, test } from "bun:test";
import { PerspectiveCamera, Plane, Raycaster, Vector2, Vector3 } from "three";
import { raycastWorldPlanePoint } from "../../🎯️marquee-and-bridges/🟦️.tsx";
import fixture from "../🧫️fixtures/pointer-plane.json";

test("declared coordinate planes match Three.js ray intersections", () => {
  const camera = new PerspectiveCamera(50,1,0.1,100); camera.position.set(6,7,8); camera.lookAt(0,0,0); camera.updateMatrixWorld(); camera.updateProjectionMatrix();
  const rect={left:0,top:0,width:400,height:400} as DOMRect;
  for (const row of fixture.cases) {
    const axis = ({x:0,y:1,z:2} as const)[row.axis as "x"|"y"|"z"];
    const normal=new Vector3().setComponent(axis,1);const ray=new Raycaster();ray.setFromCamera(new Vector2(0,0),camera);
    const expected=ray.ray.intersectPlane(new Plane(normal,-row.coordinate),new Vector3());
    const actual=raycastWorldPlanePoint(200,200,rect,camera,axis,row.coordinate);
    expect(actual).not.toBeNull();expect(expected).not.toBeNull();
    for(let i=0;i<3;i++) expect(actual![i]).toBeCloseTo(expected!.getComponent(i),6);
  }
});
