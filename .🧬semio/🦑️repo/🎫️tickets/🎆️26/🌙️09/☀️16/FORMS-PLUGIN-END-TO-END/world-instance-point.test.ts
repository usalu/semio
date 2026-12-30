import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Matrix4, Quaternion, Vector3} from "three";
import fixture from "./world-instance-point.json";

const source = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🔭️scene-schema/🟦️.ts", "utf8");
test("instance points agree with Three.js for matrix and pose", () => {
  const start = source.indexOf("export function worldInstancePoint(");
  expect(start).toBeGreaterThanOrEqual(0);
  const end = source.indexOf("\n}\n", start);
  expect(end).toBeGreaterThan(start);
  const code = new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end+2)).replace(/\bexport\s+(?=function\s+worldInstancePoint)/u, "");
  const point = new Function(`${code};return worldInstancePoint;`)() as (instance: object,x:number,y:number,z:number)=>number[];
  for (const row of fixture) {
    const instance = row.instance as {matrix?:number[];position?:number[];rotation?:number[];scale?:number[];x?:number;y?:number;z?:number};
    const matrix = instance.matrix ? new Matrix4().fromArray(instance.matrix) : new Matrix4().compose(new Vector3(...(instance.position ?? [instance.x ?? 0,instance.y ?? 0,instance.z ?? 0]) as [number,number,number]),new Quaternion(...(instance.rotation ?? [0,0,0,1]) as [number,number,number,number]),new Vector3(...(instance.scale ?? [1,1,1]) as [number,number,number]));
    const expected = new Vector3(...row.point as [number,number,number]).applyMatrix4(matrix).toArray();
    for (const [index, actual] of point(instance,...row.point as [number,number,number]).entries()) expect(actual).toBeCloseTo(expected[index]!, 10);
  }
});
