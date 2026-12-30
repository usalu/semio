import {test,expect} from "bun:test";
import {Vector3,Line3} from "three";
import {resolve} from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const {parseIfc4x3Step,ifcNumber}=await import(resolve(root,"🚪️io/step.ts"));
test("original indexed directrix has shared joins but its swept tube overlaps",async()=>{
 const snapshot=await parseIfc4x3Step(await Bun.file(resolve(root,"🧪️fixtures/official/reinforcing-assembly.ifc")).text()),byId=new Map(snapshot.entities.map((e:any)=>[e.id,e]));
 const list:any=byId.get(204n),curve:any=byId.get(205n),solid:any=byId.get(206n),radius=ifcNumber(solid.args[1]);
 const points=list.args[0].value.map((p:any)=>new Vector3(...p.value.map((x:any)=>ifcNumber(x))));
 const indices=curve.args[1].value.map((entry:any)=>entry.value.items[0].value.map((x:any)=>Number(x.value)));
 expect(indices).toHaveLength(13);
 for(let i=1;i<indices.length;i++)expect(indices[i-1].at(-1)).toBe(indices[i][0]);
 const interpolate=(a:Vector3,b:Vector3,z:number)=>a.clone().lerp(b,(z-a.z)/(b.z-a.z));
 const first=interpolate(points[0],points[1],-100),other=interpolate(points[12],points[13],-100),mid=first.clone().add(other).multiplyScalar(.5);
 const segmentA=new Line3(points[0],points[1]),segmentB=new Line3(points[12],points[13]);
 expect(radius).toBe(6);expect(first.distanceTo(other)).toBeLessThan(2*radius);
 for(const line of [segmentA,segmentB]){
  const t=line.closestPointToPointParameter(mid,false);expect(t).toBeGreaterThan(0);expect(t).toBeLessThan(1);
  expect(line.closestPointToPoint(mid,false,new Vector3()).distanceTo(mid)).toBeLessThan(radius);
 }
});
