import { expect, test } from "bun:test";
import { BufferAttribute, BufferGeometry, DoubleSide, Matrix4, Mesh, MeshBasicMaterial, OrthographicCamera, PerspectiveCamera, Quaternion, Raycaster, Vector3, Plane, Ray } from "three";
import { instancePlacer, rayTriangleDistance, raycastSurfaceHit, raycastSurfaces } from "../../📐️working-plane/🧱️surface/🟦️.ts";
import { SECTION_CUT_TOLERANCE } from "../../📐️working-plane/🧱️surface/✂️cut-tolerance.ts";
import type { WorldInstanceRecord, WorldMeshRecord } from "../../🔭️scene-schema/🟦️.ts";
import fixture from "../../🧫️fixtures/🧱️surface-pick.json";
import shared from "../../🧫️fixtures/🧱️surface-shared.json";
import affine from "../🍰️sliced-index/affine-rays.json";
import { worldSurfaceIndexV1 } from "../../🎨️mesh-render/🌲️surface-raycast/🍰️sliced-index/🟦️.ts";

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

test("working-plane cold and indexed hits agree at a large translation and section", async () => {
  const row = affine.cases[0]!;
  const indices = new Uint32Array(100_002 * 3);
  for (let triangle = 0; triangle < 100_002; triangle++) indices.set(triangle % 2 ? [3, 4, 5] : [0, 1, 2], triangle * 3);
  const data = { positions: affine.positions, indices, normals: [] };
  const instances = [{ id: "placed", meshId: "mesh", matrix: row.matrix }] as unknown as WorldInstanceRecord[];
  const meshes = [{ id: "mesh", data }] as unknown as WorldMeshRecord[];
  const ray = new Ray(new Vector3(...row.origin as [number, number, number]), new Vector3(...row.direction as [number, number, number]));
  const cut = new Plane(new Vector3(0, 0, -1), 1e16);
  const oldOrigin = new Vector3().applyMatrix4(new Matrix4().fromArray(row.matrix));
  const oldAxis = new Vector3(0, 0, 1).applyMatrix4(new Matrix4().fromArray(row.matrix)).sub(oldOrigin);
  expect(oldAxis.z).toBe(0);
  expect(ray.origin.clone().add(ray.direction).z).toBe(ray.origin.z);
  const cold = raycastSurfaceHit(ray, instances, meshes, cut);
  expect(cold?.id).toBe("placed"); expect(cold?.distance).toBe(8); expect(cold?.normal).toEqual([0, 0, 1]);
  const triangles = { positions: data.positions, indices: data.indices };
  await worldSurfaceIndexV1(data, 0, () => triangles).ready();
  expect(raycastSurfaceHit(ray, instances, meshes, cut)).toEqual(cold);
});

test("singular flat placement retains its world-triangle fallback", () => {
  const data = { positions: affine.positions.slice(9), indices: [0, 1, 2], normals: [] };
  const hit = raycastSurfaceHit(new Ray(new Vector3(0, 0, 5), new Vector3(0, 0, -1)), [{ id: "flat", meshId: "mesh", scale: [1, 1, 0] }], [{ id: "mesh", data }], null);
  expect(hit?.id).toBe("flat"); expect(hit?.distance).toBe(5); expect(hit?.normal).toEqual([0, 0, 1]);
});

test("TRS rotation, nonuniform scale and mirror match Three", () => {
  const rotation = new Quaternion().setFromAxisAngle(new Vector3(0, 0, 1), Math.PI / 2);
  const position: [number, number, number] = [5, -3, 1], scale: [number, number, number] = [-2, 3, 2];
  const data = { positions: affine.positions, indices: [0, 1, 2, 3, 4, 5], normals: [] };
  const instance = { id: "trs", meshId: "mesh", position, scale, rotation: rotation.toArray() as [number, number, number, number] };
  const ray = new Ray(new Vector3(5, -3, 9), new Vector3(0, 0, -1));
  const hit = raycastSurfaceHit(ray, [instance], [{ id: "mesh", data }], null);
  const geometry = new BufferGeometry().setAttribute("position", new BufferAttribute(new Float32Array(data.positions), 3));
  geometry.setIndex(data.indices);
  const oracle = new Mesh(geometry, new MeshBasicMaterial({ side: DoubleSide }));
  oracle.matrixAutoUpdate = false; oracle.matrix.compose(new Vector3(...position), rotation, new Vector3(...scale)); oracle.updateMatrixWorld(true);
  const reference = new Raycaster(ray.origin, ray.direction).intersectObject(oracle)[0]!;
  expect(hit?.id).toBe("trs"); expect(hit?.distance).toBeCloseTo(reference.distance, 9); expect(hit?.normal[0]).toBeCloseTo(0, 9); expect(hit?.normal[1]).toBeCloseTo(0, 9); expect(hit?.normal[2]).toBeCloseTo(1, 9);
  geometry.dispose(); (oracle.material as MeshBasicMaterial).dispose();
});
