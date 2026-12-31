/** 🧪 Demonstrates an unsafe indexed vertex snap at a tile boundary. */
import {expect,test} from 'bun:test';
import {resolve} from 'node:path';
import {Line3,Vector3} from 'three';
import fixture from './ifc-keyboard-index-boundary.json';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype');
const {PreviewPickIndex}=await import(root+'/pick-index.ts'),{drawPreview,snapVisibleVertexSteps}=await import(root+'/render.ts');
const drain=(g:any)=>{let r=g.next();while(!r.done)r=g.next();return r.value};
test('current point index omits an occluder inside the one-pixel snap guard',()=>{
 const {width,height,pixelRatio,back,front,query}=fixture,index=new PreviewPickIndex(width,height,pixelRatio);
 const context=new Proxy({miterLimit:10},{get:(target,key)=>Reflect.get(target,key)??(()=>{}),set:(target,key,value)=>Reflect.set(target,key,value)});
 const meshes=[back,front].map((positions,entityId)=>({entityId:BigInt(entityId),positions,indices:[0,1,2]}));
 const frame={view:{meshes,center:[0,0,0],radius:1},camera:{yaw:0,pitch:0,zoom:1,panX:0,panY:0},width,height,pixelRatio,selected:'',surfaceEdges:false,retainSourceVertices:true,identify:()=>undefined,pickIndex:index};
 const faces=drain(drawPreview(context as any,frame as any,false,(point:any)=>point));
 expect(faces.length).toBe(2);expect([...index.candidates(query[0],query[1])]).toEqual([0]);
 const q=new Vector3(query[0],query[1],0),a=new Vector3(front[0]![0],front[0]![1],0),b=new Vector3(front[1]![0],front[1]![1],0),closest=new Line3(a,b).closestPointToPoint(q,true,new Vector3());
 expect(q.distanceTo(closest)).toBeCloseTo(fixture.edgeDistance,12);expect(q.distanceTo(closest)).toBeLessThan(1);
 expect(drain(snapVisibleVertexSteps({...frame,faces},0,query[0],query[1]))).toBeUndefined();
 const filtered=[faces[0]];expect(drain(snapVisibleVertexSteps({...frame,faces:filtered},0,query[0],query[1]))).toEqual(query);
});
