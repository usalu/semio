import { expect, test } from "bun:test";
import { Matrix4, Plane, Ray, Vector3 } from "three";
import vectors from "./🔣️.json";
import placed from "./🔢️matrix.json";
import { instancePlacer, rayTriangleDistance, raycastSurfaceHit, raycastSurfaces } from "../🟦️.ts";

test("ray distances agree with independent Three triangle intersection", () => {
 const [a,b,c] = [[0,0,0],[1,0,0],[0,1,0]].map(v => new Vector3(...v as [number,number,number]));
 for (const row of vectors) {
  const origin = new Vector3(...row.origin as [number,number,number]), direction = new Vector3(...row.direction as [number,number,number]);
  const hit = new Ray(origin,direction).intersectTriangle(a!,b!,c!,false,new Vector3());
  const actual = rayTriangleDistance(origin,direction,a!,b!,c!);
  expect(actual).toBe(row.distance);
  expect(hit ? hit.distanceTo(origin) : null).toBe(row.distance);
 }
});

test("nearest visible triangle respects transforms and clipping", () => {
 const meshes = [{id:"m",data:{positions:[0,0,0,1,0,0,0,1,0],indices:[]}}] as never;
 const instances = [{id:"near",meshId:"m",position:[0,0,1]}, {id:"far",meshId:"m",position:[0,0,0]}] as never;
 const ray = {origin:new Vector3(0.2,0.2,2),direction:new Vector3(0,0,-1)};
 expect(raycastSurfaceHit(ray,instances,meshes,null)?.id).toBe("near");
 expect(raycastSurfaces(ray,instances,meshes,null)).toEqual([0.2,0.2,1]);
 expect(raycastSurfaces(ray,instances,meshes,new Plane(new Vector3(0,0,-1),0.5))).toEqual([0.2,0.2,0]);
 expect(raycastSurfaces({origin:ray.origin,direction:new Vector3(0,0,1)},instances,meshes,null)).toBeNull();
 expect(raycastSurfaceHit(ray,instances,meshes,new Plane(new Vector3(0,0,-1),0.5))?.id).toBe("far");
 expect(instancePlacer({position:[1,2,3],scale:[2,3,4]} as never)([1,1,1]).toArray()).toEqual([3,5,7]);
});

test("an instance matrix places the triangles, shear and mirror included, as three.js does", () => {
 const instance = {id:"m",meshId:"m",matrix:placed.matrix,position:[99,99,99]} as never;
 const oracle = new Matrix4().fromArray(placed.matrix);
 const corners = [0,3,6].map(at => new Vector3(...placed.positions.slice(at,at+3) as [number,number,number]).applyMatrix4(oracle));
 expect(instancePlacer(instance)([1,0,0]).toArray()).toEqual(corners[1]!.toArray());
 const centre = corners[0]!.clone().add(corners[1]!).add(corners[2]!).divideScalar(3);
 const ray = {origin:centre.clone().add(new Vector3(0,0,5)),direction:new Vector3(0,0,-1)};
 const hit = new Ray(ray.origin,ray.direction).intersectTriangle(corners[0]!,corners[1]!,corners[2]!,false,new Vector3())!;
 expect(raycastSurfaceHit(ray,[instance],[{id:"m",data:{positions:placed.positions,indices:[]}}] as never,null)?.distance).toBeCloseTo(hit.distanceTo(ray.origin),9);
});
