import { expect, test } from "bun:test";
import { Box2, Plane, Vector2, Vector3 } from "three";
import law from "./match-zones-rehost.json" with { type: "json" };

const vector = (point: number[]) => new Vector3(point[0], point[1], point[2]);
const plane = new Plane().setFromCoplanarPoints(...law.child.slice(0, 3).map(vector) as [Vector3, Vector3, Vector3]);
const fits = (host: number[][], ring: number[][]) => {
  const bounds = new Box2().setFromPoints(host.map(point => new Vector2(point[1], point[2])));
  return ring.every(point => Math.abs(plane.distanceToPoint(vector(point))) < 1e-9 && bounds.containsPoint(new Vector2(point[1], point[2])));
};

test("a co-planar split rehosts once before shrinking and reverses in safe order", () => {
  expect([...law.beforeHost, ...law.afterHost, ...law.child, ...law.window].every(point => Math.abs(plane.distanceToPoint(vector(point))) < 1e-9)).toBe(true);
  expect(fits(law.beforeHost, law.window)).toBe(true);
  expect(fits(law.child, law.window)).toBe(true);
  expect(fits(law.afterHost, law.window)).toBe(false);
  expect(law.forward).toEqual(["create-child", "rehost-child", "reduce-host"]);
  expect(law.inverse).toEqual(["restore-host", "rehost-original", "delete-child"]);
  const faces = new Map<number, number[][]>([[law.hostId, structuredClone(law.beforeHost)]]);
  let host = law.hostId;
  faces.set(law.childId, structuredClone(law.child));
  host = law.childId;
  faces.set(law.hostId, structuredClone(law.afterHost));
  expect(fits(faces.get(host)!, law.window)).toBe(true);
  faces.set(law.hostId, structuredClone(law.beforeHost));
  host = law.hostId;
  faces.delete(law.childId);
  expect(fits(faces.get(host)!, law.window)).toBe(true);
  expect([...faces.entries()]).toEqual([[law.hostId, law.beforeHost]]);
});
