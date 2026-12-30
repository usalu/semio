import { expect, test } from "bun:test";
import { Plane, Ray, Vector3 } from "three";
import data from "./surface-ray.json";
import { raycastSurfaceHit, raycastSurfaces, rayTriangleDistance } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/📐️working-plane/🧱️surface/🟦️.ts";

test("nearest surface matches Three.js and respects clipping and disabled objects", () => {
  const [a,b,c] = data.triangle.map(point => new Vector3(...point as [number,number,number]));
  const ray = new Ray(new Vector3(...data.origin as [number,number,number]), new Vector3(...data.direction as [number,number,number]));
  const oracle = ray.intersectTriangle(a!, b!, c!, false, new Vector3());
  expect(rayTriangleDistance(ray.origin, ray.direction, a!, b!, c!)).toBeCloseTo(ray.origin.distanceTo(oracle!));
  const meshes = [{id:"mesh", data:{positions:data.triangle.flat(),indices:[0,1,2]}}];
  const instances = [{id:"far",meshId:"mesh",position:[0,0,0] as const}, {id:"near",meshId:"mesh",position:[0,0,2] as const}];
  expect(raycastSurfaceHit(ray, instances, meshes, null)?.id).toBe("near");
  expect(raycastSurfaces(ray, instances, meshes, null)).toEqual([0,0,2]);
  expect(raycastSurfaceHit(ray, instances, meshes, new Plane(new Vector3(0,0,-1), 1))?.id).toBe("far");
  expect(raycastSurfaceHit(ray, [{...instances[1]!,disabled:true},instances[0]!], meshes, null)?.id).toBe("far");
});


test("unindexed transformed meshes and fallback positions follow the drawn triangles", () => {
  const ray = new Ray(new Vector3(3, 0, 5), new Vector3(0, 0, -1));
  const mesh = {id:"mesh", data:{positions:data.triangle.flat(),indices:[]}};
  const instance = {id:"part", meshId:"mesh", x:3, scale:[2,2,1] as const, rotation:[0,0,Math.SQRT1_2,Math.SQRT1_2] as const};
  const a = new Vector3(5, -2, 0), b = new Vector3(5, 2, 0), c = new Vector3(1, 0, 0);
  const oracle = ray.intersectTriangle(a,b,c,false,new Vector3());
  const hit = raycastSurfaces(ray, [instance], [mesh], null)!;
  for (const [index, value] of oracle!.toArray().entries()) expect(hit[index]!).toBeCloseTo(value, 12);
  expect(raycastSurfaceHit(new Ray(new Vector3(30,0,5),ray.direction), [instance], [mesh], null)).toBeNull();
});
