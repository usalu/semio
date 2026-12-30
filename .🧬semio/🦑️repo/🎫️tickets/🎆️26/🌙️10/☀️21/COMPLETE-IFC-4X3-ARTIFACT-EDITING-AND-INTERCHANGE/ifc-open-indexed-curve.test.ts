import {expect,test} from 'bun:test';
import Ajv from 'ajv/dist/2020';
import {createRequire} from 'node:module';
import {resolve} from 'node:path';
import cases from './ifc-open-indexed-curve-cases.json';
import schema from './ifc-open-indexed-curve.schema.json';
import {CurveBudget,sampleOpenIndexedCurve} from './ifc-open-indexed-curve.ts';
const {Vector3,Matrix4}=createRequire(resolve(import.meta.dirname,'🗑️generated/browser-deps/package.json'))('three');
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any'),{ifcCircleSegments}=await import(resolve(root,'🚪️io/geometry/control.ts'));
const control=()=>({signal:new AbortController().signal,maxWork:10000,maxSegments:10000,budget:new CurveBudget(10000,10000),batch:32,yieldControl:async()=>{},checkCurrent:()=>{},fullCircleSegments:(radius:number,tolerance:number,maxSegments:number)=>ifcCircleSegments(radius,{absoluteChordErrorMetres:tolerance,relativeChordError:0,maxSegments})});
test('neutral 3D open source indices, reflection, nonuniform scaling and exact witnesses',async()=>{
 expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true);
 const lines=await sampleOpenIndexedCurve(cases.points as [number,number,number][],cases.segments as any,cases.matrix as any,cases.metresPerUnit,cases.toleranceMetres,control());
 const matrix=new Matrix4().fromArray(cases.matrix),world=(p:number[])=>new Vector3(...p).applyMatrix4(matrix).multiplyScalar(cases.metresPerUnit).toArray();
 expect(lines[0]![0]).toEqual(world(cases.points[0]!));expect(lines.at(-1)![1]).toEqual(world(cases.points[3]!));expect(lines.some(([a,b])=>a.every((n,i)=>n===world(cases.points[1]!)[i])||b.every((n,i)=>n===world(cases.points[1]!)[i]))).toBe(true);
 for(const [a,b] of lines.slice(0,-1)){const mid=a.map((n,i)=>(n+b[i]!)/2),local=new Vector3(...mid).multiplyScalar(1/cases.metresPerUnit).applyMatrix4(matrix.clone().invert());const radius=Math.hypot(local.x,local.y);expect(Math.abs(1-radius)*.003).toBeLessThanOrEqual(cases.toleranceMetres);}
});
test('reject disconnected, out-of-range, collapsed, singular and exhausted requests',async()=>{
 const good=cases.segments as any,points=cases.points as [number,number,number][],m=cases.matrix as any,call=(p:any,s:any,mat:any,c=control())=>sampleOpenIndexedCurve(p,s,mat,.001,.00001,c);
 for(const segments of [[good[0],{kind:'line',indices:[2,4]}],[{kind:'arc',indices:[1,2,9]}],[{kind:'arc',indices:[1,1,3]}],[{kind:'line',indices:[1,1]}]])await expect(call(points,segments,m)).rejects.toThrow();
 const singular=[...m];singular[0]=0;await expect(call(points,good,singular)).rejects.toThrow();const limited={...control(),maxWork:2,budget:new CurveBudget(2,10000)};await expect(call(points,good,m,limited)).rejects.toThrow();
 const huge=[...m];huge[12]=1e18;await expect(call(points,good,huge)).rejects.toThrow();await expect(call(points,good,m,{...control(),fullCircleSegments:()=>4})).rejects.toThrow();
});
test('cancel after actual cooperative progress',async()=>{const abort=new AbortController();let yielded=false;await expect(sampleOpenIndexedCurve(cases.points as any,cases.segments as any,cases.matrix as any,.001,.000001,{...control(),batch:1,signal:abort.signal,yieldControl:async()=>{yielded=true;abort.abort()}})).rejects.toThrow();expect(yielded).toBe(true)});
test('one nonreplenishable grant is shared and stale sources refuse publication',async()=>{
 const c=control(),one=await sampleOpenIndexedCurve(cases.points as any,cases.segments as any,cases.matrix as any,.001,.00001,c),shared=new CurveBudget(10000,one.length);await sampleOpenIndexedCurve(cases.points as any,cases.segments as any,cases.matrix as any,.001,.00001,{...control(),budget:shared});await expect(sampleOpenIndexedCurve(cases.points as any,cases.segments as any,cases.matrix as any,.001,.00001,{...control(),budget:shared})).rejects.toThrow();
 let current=true;await expect(sampleOpenIndexedCurve(cases.points as any,cases.segments as any,cases.matrix as any,.001,.00001,{...control(),batch:1,checkCurrent:()=>{if(!current)throw Error('stale')},yieldControl:async()=>{current=false}})).rejects.toThrow('stale');
});
test('major arc follows the authored midpoint and collinear points refuse',async()=>{
 const points:[[number,number,number],[number,number,number],[number,number,number]]=[[1,0,0],[-1,0,0],[0,-1,0]],segments=[{kind:'arc' as const,indices:[1,2,3]}],identity=[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1];
 const lines=await sampleOpenIndexedCurve(points,segments,identity,1,.001,control());expect(lines[0]![0]).toEqual(points[0]);expect(lines.at(-1)![1]).toEqual(points[2]);expect(lines.some(([a,b])=>[a,b].some(p=>p.every((v,i)=>v===points[1][i])))).toBe(true);
 await expect(sampleOpenIndexedCurve([[0,0,0],[1,0,0],[2,0,0]],segments,identity,1,.001,control())).rejects.toThrow();
 await expect(sampleOpenIndexedCurve([[0,0,0],[1,0,0],[2,1e-10,0]],segments,identity,1,.001,control())).rejects.toThrow();
});
