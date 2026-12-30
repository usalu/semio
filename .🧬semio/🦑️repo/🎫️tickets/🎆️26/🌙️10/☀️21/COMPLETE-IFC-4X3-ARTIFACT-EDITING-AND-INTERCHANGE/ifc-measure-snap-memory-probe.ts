import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {sourceFile,preimage} from './ifc-measure-snap-occlusion-overlay.ts';
assert.equal(createHash('sha256').update(readFileSync(sourceFile)).digest('hex'),preimage);
const render=await import(sourceFile),count=100000,mesh={positions:[[0,0,1],[1,0,1],[0,1,1]],indices:Array.from({length:3*count},(_,i)=>i%3)},noop=()=>{},context={miterLimit:10,beginPath:noop,moveTo:noop,lineTo:noop,closePath:noop,fill:noop,stroke:noop},retain=process.env.IFC_SNAP_RETAIN==='1',frame={pixelRatio:1,width:1000,height:1000,wireframe:false,selected:'',retainSourceVertices:retain,identify:()=>undefined,view:{meshes:[mesh],center:[0,0,0],radius:1},camera:{yaw:.7,pitch:.5,zoom:1,panX:0,panY:0}};
Bun.gc(true);const before=process.memoryUsage(),steps=render.drawPreview(context as any,frame as any,true);let result=steps.next();while(!result.done)result=steps.next();const faces=result.value;Bun.gc(true);const after=process.memoryUsage(),withSource=faces.reduce((n,face)=>n+Number(!!render.previewOriginalMesh(face)),0);assert.equal(withSource,retain?count:0);console.log(JSON.stringify({triangles:count,retain,withSource,heapDelta:after.heapUsed-before.heapUsed,rssDelta:after.rss-before.rss}));
