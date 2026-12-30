import {test,expect} from "bun:test";
import {Vector2} from "three";
import {resolve} from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),{parseIfc4x3Step,ifcNumber}=await import(resolve(root,"🚪️io/step.ts"));
test("ideal bilinear ruled envelope has analytic 5/6 cubic-metre volume",async()=>{
 const snapshot=await parseIfc4x3Step(await Bun.file(resolve(root,"🧪️fixtures/official/cube-advanced-brep.ifc")).text()),g=new Map(snapshot.entities.map((x:any)=>[x.id,x]));
 const xy=(id:bigint)=>{const a:any=g.get(id),v=a.args[0].value.map(ifcNumber);return new Vector2(v[0],v[1])};
 const base=[31n,33n,35n,37n].map(xy),top=[45n,43n,41n,39n].map(xy),angle=Math.PI/3;
 for(let i=0;i<4;i++){const expected=base[i]!.clone().rotateAround(new Vector2(0,0),angle);expect(expected.distanceTo(top[i]!)).toBeLessThan(1e-14)}
 const area=(t:number)=>{const points=base.map((p,i)=>p.clone().lerp(top[i]!,t));let sum=0;for(let i=0;i<4;i++){const a=points[i]!,b=points[(i+1)%4]!;sum+=a.x*b.y-a.y*b.x}return Math.abs(sum)/2};
 expect(area(0)).toBeCloseTo(1,14);expect(area(.5)).toBeCloseTo(.75,14);expect(area(1)).toBeCloseTo(1,14);
 const u=Math.sqrt(3/5)/2,volume=(5*area(.5-u)+8*area(.5)+5*area(.5+u))/18;
 expect(volume).toBeCloseTo(5/6,14);
});
