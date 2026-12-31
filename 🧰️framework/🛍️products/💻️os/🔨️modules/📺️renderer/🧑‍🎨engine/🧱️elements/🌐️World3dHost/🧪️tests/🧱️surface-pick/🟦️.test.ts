import { expect, test } from "bun:test";
import { OrthographicCamera, PerspectiveCamera, Vector3, Plane, Ray } from "three";
import { SECTION_CUT_TOLERANCE, instancePlacer, rayTriangleDistance, raycastSurfaceHit, raycastSurfaces } from "../../📐️working-plane/🧱️surface/🟦️.ts";
import type { WorldInstanceRecord, WorldMeshRecord } from "../../🔭️scene-schema/🟦️.ts";
import fixture from "../../🧫️fixtures/🧱️surface-pick.json";
import shared from "../../🧫️fixtures/🧱️surface-shared.json";

const { width, height } = fixture.viewport;
const rect = { left: 0, top: 0, width, height } as DOMRect;
const { position, target, up, fov, halfHeight } = fixture.camera;

const meshes = [{ id: fixture.mesh.id, data: { positions: fixture.mesh.positions, normals: [], indices: fixture.mesh.indices } }] as WorldMeshRecord[];
const instances = [fixture.instance] as unknown as WorldInstanceRecord[];

for (const row of fixture.cases)
  test(`${row.id}: the pointer ray meets the surface and the floor where plain vector algebra does`, () => {
    const camera = row.projection === "orthographic" ? new OrthographicCamera((-halfHeight * width) / height, (halfHeight * width) / height, halfHeight, -halfHeight, 0.1, 1000) : new PerspectiveCamera(fov, width / height, 0.1, 1000);
    camera.position.fromArray(position);
    camera.up.fromArray(up);
    camera.lookAt(new Vector3().fromArray(target));
    camera.updateMatrixWorld();
    camera.updateProjectionMatrix();
    const [x, y] = row.pointer as [number, number];
    const ndcX=(x/width)*2-1, ndcY=1-(y/height)*2;
    const origin=row.projection === "orthographic" ? new Vector3(ndcX,ndcY,-1).unproject(camera) : camera.position.clone();
    const direction=new Vector3(ndcX,ndcY,row.projection === "orthographic" ? 1 : 0.5).unproject(camera).sub(origin).normalize();
    const ray=new Ray(origin,direction), cut=row.section ? new Plane(new Vector3(...row.section.normal as [number,number,number]).negate(),new Vector3(...row.section.normal as [number,number,number]).dot(new Vector3(...row.section.origin as [number,number,number]))) : null;
    const surface = raycastSurfaces(ray,instances,meshes,cut);
    if (row.surface) row.surface.forEach((value, axis) => expect(surface![axis]!).toBeCloseTo(value, 6));
    else expect(surface).toBeNull();
    const ground=ray.intersectPlane(new Plane(new Vector3(0,0,1),-fixture.floor),new Vector3())!;
    row.floor.forEach((value, axis) => expect(ground.toArray()[axis]!).toBeCloseTo(value, 6));
  });


test("shared triangle distance agrees with Three on both faces and rejects origin hits",()=>{
 const [a,b,c]=shared.triangle.vertices.map(value=>new Vector3().fromArray(value));
 for(const row of shared.triangle.cases){
  const origin=new Vector3().fromArray(row.origin),direction=new Vector3().fromArray(row.direction),distance=rayTriangleDistance(origin,direction,a!,b!,c!);
  expect(distance).toBe(row.distance);
  const point=new Ray(origin,direction).intersectTriangle(a!,b!,c!,false,new Vector3());
  expect(point===null||point.distanceTo(origin)===0?null:point.distanceTo(origin)).toBe(row.distance);
 }
 expect(SECTION_CUT_TOLERANCE).toBe(1e-6);
});

test("surface hits and the click target share drawn placement and visibility",()=>{
 const data={positions:shared.triangle.vertices.flat(),normals:[],indices:[0,1,2]},mesh=[{id:"triangle",data}];
 const placements=[{id:"disabled",meshId:"triangle",disabled:true},{id:"target",meshId:"triangle"}];
 const ray=new Ray(new Vector3(1.2,0.2,2),new Vector3(0,0,-1));
 const hit=raycastSurfaceHit(ray,placements,mesh,null);
 const [a, b, c] = shared.triangle.vertices.map(value => new Vector3().fromArray(value).add(new Vector3(1, 0, 0)));
 const point = ray.intersectTriangle(a!, b!, c!, false, new Vector3())!;
 expect(hit?.id).toBe("target");
 expect(hit?.distance).toBe(ray.origin.distanceTo(point));
 expect(raycastSurfaces(ray, placements, mesh, null)).toEqual(point.toArray());
 expect(raycastSurfaceHit(ray,placements,mesh,new Plane(new Vector3(0,0,1),-1))).toBeNull();
 const originRay=new Ray(new Vector3(1.2,0.2,0),new Vector3(0,0,-1));
 expect(raycastSurfaceHit(originRay,placements,mesh,null)).toBeNull();
 expect(raycastSurfaces(originRay, placements, mesh, null)).toBeNull();
 const place=instancePlacer({id:"place",scale:shared.placement.scale as [number,number,number]},shared.placement.fallback as [number,number,number]);
 expect(place(shared.placement.point as [number,number,number]).toArray()).toEqual(shared.placement.expected);
});
