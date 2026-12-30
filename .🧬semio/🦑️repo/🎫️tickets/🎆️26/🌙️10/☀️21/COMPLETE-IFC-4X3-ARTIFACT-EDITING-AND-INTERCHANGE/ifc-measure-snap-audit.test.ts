import {expect,test} from 'bun:test';
import Ajv from 'ajv/dist/2020';
import {Vector3} from 'three';
import {resolve} from 'node:path';
import cases from './ifc-measure-snap-cases.json';
import schema from './ifc-measure-snap.schema.json';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype'),{drawPreview}=await import(root+'/render.ts');
test('clipped rendered corners can be intersections rather than mesh vertices',()=>{const mesh={entityId:1n,positions:cases.triangle,indices:[0,1,2]},context=new Proxy({miterLimit:10},{get:(target,key)=>Reflect.get(target,key)??(()=>{}),set:(target,key,value)=>Reflect.set(target,key,value)}) as unknown as CanvasRenderingContext2D,frame={view:{meshes:[mesh],center:[0,0,0],radius:1},camera:{yaw:0,pitch:0,zoom:1,panX:0,panY:0},section:cases.section,width:100,height:100,pixelRatio:1,selected:'',identify:()=>undefined},steps=drawPreview(context,frame as any,false,p=>p);let result=steps.next();while(!result.done)result=steps.next();const corners=result.value.flatMap(face=>face.points),cut=new Vector3(...cases.cutPoint),kept=new Vector3(...cases.keptPoint),distance=(p:number[])=>new Vector3(...p).distanceTo(cut);expect(corners.some(p=>distance(p)<1e-12)).toBe(true);expect(mesh.positions.every(p=>distance(p)>1e-12)).toBe(true);expect(corners.some(p=>new Vector3(...p).distanceTo(kept)<1e-12)).toBe(true);expect(result.value.every(face=>!('mesh' in face)&&!('sourceVertices' in face))).toBe(true);});
test('neutral schema',()=>{const valid=new Ajv({strict:true}).compile(schema);expect(valid(cases)).toBe(true);expect(valid({...cases,unknown:1})).toBe(false);});
