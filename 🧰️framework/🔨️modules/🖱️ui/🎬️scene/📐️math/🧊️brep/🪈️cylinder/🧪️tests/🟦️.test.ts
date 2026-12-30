import { expect, test } from "bun:test";
import { Vector3 } from "three";
import { recognizeCylinder } from "../🟦️.ts";
import { readTopology } from "../../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/topology.cjs";
import cylinder from "../../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cylinder.json";
import cube from "../../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cube.json";

test("recognizes the complete native cylinder and its analytic boundary", () => {
 const band=recognizeCylinder(readTopology(cylinder));
 expect(band).toBeDefined();
 expect([band!.radius, band!.lower, band!.upper]).toEqual([1,0,2]);
 const {frame,radius,lower,upper}=band!;
 const origin=new Vector3(...frame.origin), x=new Vector3(...frame.x), y=new Vector3(...frame.y), z=new Vector3(...frame.z);
 for (const height of [lower,upper]) for (const angle of [0,Math.PI/2,Math.PI,3*Math.PI/2]) {
  const point=origin.clone().addScaledVector(x,radius*Math.cos(angle)).addScaledVector(y,radius*Math.sin(angle)).addScaledVector(z,height);
  expect(Math.abs(point.clone().sub(origin).dot(z)-height)).toBeLessThan(1e-12);
  expect(Math.abs(point.clone().sub(origin).addScaledVector(z,-height).length()-radius)).toBeLessThan(1e-12);
 }
});
test("recognizes a rotated and translated cylinder", () => {
 const moved=structuredClone(cylinder);
 const rotate=(a: number[]) => new Vector3(a[0],a[1],a[2]).applyAxisAngle(new Vector3(1,0,0),Math.PI/2).toArray();
 const translate=(a: number[]) => new Vector3(...rotate(a)).add(new Vector3(3,-4,5)).toArray();
 for (const vertex of moved.vertices) vertex.position=translate(vertex.position);
 for (const curve of moved.curves3) {
  if (curve.frame) { curve.frame.origin=translate(curve.frame.origin);curve.frame.x=rotate(curve.frame.x);curve.frame.y=rotate(curve.frame.y);curve.frame.z=rotate(curve.frame.z); }
  if (curve.origin) curve.origin=translate(curve.origin);
  if (curve.direction) curve.direction=rotate(curve.direction);
 }
 for (const surface of moved.surfaces) { const frame=surface.frame;frame.origin=translate(frame.origin);frame.x=rotate(frame.x);frame.y=rotate(frame.y);frame.z=rotate(frame.z); }
 const band=recognizeCylinder(readTopology(moved));
 expect(band).toBeDefined();
 expect(band!.frame.origin).toEqual([3,-4,5]);
 expect([band!.radius,band!.lower,band!.upper]).toEqual([1,0,2]);
});
test("refuses non-cylinder, partial ring, missing seam and contradictory caps", () => {
 expect(recognizeCylinder(readTopology(cube))).toBeUndefined();
 const partial=structuredClone(cylinder);partial.edges[0]!.range[1]=Math.PI;
 expect(recognizeCylinder(readTopology(partial))).toBeUndefined();
 const seam=structuredClone(cylinder);seam.curves2[2]!.direction=[0,0.5];
 expect(recognizeCylinder(readTopology(seam))).toBeUndefined();
 const cap=structuredClone(cylinder);cap.surfaces[1]!.frame.origin[2]=3;
 expect(recognizeCylinder(readTopology(cap))).toBeUndefined();
 const movedVertex=structuredClone(cylinder);movedVertex.vertices[0]!.position=[9,0,0];
 expect(recognizeCylinder(readTopology(movedVertex))).toBeUndefined();
 const reverse=structuredClone(cylinder);reverse.faces[2]!.flipped=true;
 expect(recognizeCylinder(readTopology(reverse))).toBeUndefined();
});
