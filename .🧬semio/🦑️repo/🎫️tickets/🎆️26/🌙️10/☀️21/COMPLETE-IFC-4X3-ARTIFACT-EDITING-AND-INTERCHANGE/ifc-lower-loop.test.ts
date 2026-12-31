/** 🧪 Checks the vertex-derived planar loop independently of any 2D curve embedding. */
import {expect,test} from 'bun:test';
import Ajv from 'ajv';
import {Vector2,Vector3,Vector4,ShapeUtils} from 'three';
import {NURBSSurface} from 'three/addons/curves/NURBSSurface.js';
import cases from './ifc-lower-loop-cases.json';
import schema from './ifc-lower-loop-cases.schema.json';
import {inspectOriginalLowerLoop} from './ifc-lower-loop.ts';
const file='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/cube-advanced-brep.ifc';
test('original lower vertices define a simple plane loop but not an authored pcurve',async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 const source=await Bun.file(file).text(),r=await inspectOriginalLowerLoop(source,{});
 expect(r.planeParameters.map(p=>Array.from(p))).toEqual(cases.expectedPlaneParameters);
 const points=r.planeParameters.map(p=>new Vector2(...p));expect(ShapeUtils.area(points)).toBe(1);
 expect(r.area2Numerator).toBe(2n*10n**32n);expect(r.minimumPcurveMismatchSquaredNumerator).toBe(5n*10n**31n);
 const assumed=new Vector3(-1,0,0),vertex=new Vector3(-0.5,-0.5,0);expect(assumed.distanceToSquared(vertex)).toBe(0.5);
 expect(r.status).toBe('missing-curve-embedding');
 const coords=(id:number)=>{const m=new RegExp('(?:^|\\n)#'+id+'= IFCCARTESIANPOINT\\(\\(([^()]+)\\)\\);').exec(source);if(!m)throw Error('point');return m[1]!.split(',').map(Number);};
 for(let k=0;k<4;k++){const base=[123,171,155,139][k]!,v0=[3,2,1,0][k]!,net=Array.from({length:4},(_,i)=>Array.from({length:2},(_,j)=>{const p=coords(base+2*i+j);return new Vector4(p[0],p[1],p[2],1);}));const patch=new NURBSSurface(3,1,[0,0,0,0,1224.74487139159,1224.74487139159,1224.74487139159,1224.74487139159],[v0,v0,v0+1,v0+1],net);const start=new Vector3(...coords(cases.vertexPoints[k]!) as [number,number,number]),end=new Vector3(...coords(cases.vertexPoints[(k+1)%4]!) as [number,number,number]);for(let i=0;i<=16;i++){const t=i/16,actual=new Vector3();patch.getPoint(0,t,actual);expect(actual.distanceTo(end.clone().lerp(start,t))).toBeLessThan(1e-14);}}
 await expect(inspectOriginalLowerLoop(source.replace('0.00001','0.00002'),{})).rejects.toThrow('lower.source-digest');
 await expect(inspectOriginalLowerLoop(source,{maxBytes:1})).rejects.toThrow('lower.source-limit');
 const controller=new AbortController();await expect(inspectOriginalLowerLoop(source,{signal:controller.signal,progress:()=>controller.abort()})).rejects.toThrow();
});
