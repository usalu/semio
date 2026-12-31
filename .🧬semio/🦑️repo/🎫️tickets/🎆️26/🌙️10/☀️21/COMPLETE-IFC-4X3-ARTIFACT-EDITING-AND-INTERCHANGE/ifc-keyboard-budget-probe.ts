/** ⏱️ Benchmarks full keyboard enumeration against the same authored mesh frame. */
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {createRequire} from 'node:module';
import {resolve} from 'node:path';
import {previewOriginalVertex,drawPreview,previewProjection,type Point,type PreviewFace} from '../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts';
import {visibleVertexCandidates} from '../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/keyboard-vertices.ts';
import {OcclusionIndex,indexedSnapSteps} from './ifc-keyboard-occlusion-index.ts';
import {candidateIndexed} from './ifc-keyboard-occlusion-enumeration.ts';
import {budgetVertices} from './ifc-keyboard-budget-vertices.ts';

const pkg=resolve(import.meta.dirname,'🗑️generated/web-ifc-proof');assert.equal((await Bun.file(resolve(pkg,'package.json')).json()).version,'0.0.81');const web=createRequire(resolve(pkg,'package.json'))(resolve(pkg,'web-ifc-api-node.js'));
const file=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official',process.argv[2]??'beam-curved-i-shape-tessellated.ifc'),bytes=new Uint8Array(await Bun.file(file).arrayBuffer()),sha=createHash('sha256').update(bytes).digest('hex');
const api=new web.IfcAPI();await api.Init();const model=api.OpenModel(bytes);const meshes:any[]=[];let totalTriangles=0,availableTriangles=0;
try{const geometries=api.LoadAllGeometry(model);for(let n=0;n<geometries.size();n++){const flat=geometries.get(n);for(let k=0;k<flat.geometries.size();k++){const item=flat.geometries.get(k),g=api.GetGeometry(model,item.geometryExpressID);try{const data=api.GetVertexArray(g.GetVertexData(),g.GetVertexDataSize()),indices=api.GetIndexArray(g.GetIndexData(),g.GetIndexDataSize()),m=item.flatTransformation,positions:number[][]=[];for(let i=0;i<data.length;i+=6)positions.push([0,1,2].map(j=>m[j]*data[i]+m[j+4]*data[i+1]+m[j+8]*data[i+2]+m[j+12]));availableTriangles+=indices.length/3;const count=Math.min(indices.length,Math.max(0,6144-3*totalTriangles));if(count){meshes.push({entityId:BigInt(flat.expressID),positions,indices:Array.from(indices.slice(0,count))});totalTriangles+=count/3}}finally{g.delete()}}}}finally{api.CloseModel(model);api.Dispose()}
assert.ok(totalTriangles>0);const points=meshes.flatMap(m=>m.positions),min=[0,1,2].map(k=>Math.min(...points.map((p:any)=>p[k]))),max=[0,1,2].map(k=>Math.max(...points.map((p:any)=>p[k]))),center=min.map((x,k)=>(x+max[k]!)/2),radius=Math.max(...max.map((x,k)=>(x-min[k]!)/2));
const context=new Proxy({miterLimit:10},{get:(target,key)=>Reflect.get(target,key)??(()=>{}),set:(target,key,value)=>Reflect.set(target,key,value)}),settings={view:{meshes,center,radius},camera:{yaw:.7,pitch:.4,zoom:1,panX:0,panY:0},width:1024,height:768,pixelRatio:1,selected:'',surfaceEdges:false,retainSourceVertices:true,identify:()=>undefined};
const drain=(g:any)=>{let r=g.next(),work=0;while(!r.done){work++;r=g.next()}return {value:r.value,work}},project=previewProjection(settings as any).project,faces=drain(drawPreview(context as any,settings as any,false,project)).value,frame={...settings,faces};
for(const mesh of meshes){for(const v of mesh.positions)Object.freeze(v);Object.freeze(mesh.positions);Object.freeze(mesh.indices);Object.freeze(mesh)}for(const face of faces){for(const point of face.points)Object.freeze(point);Object.freeze(face.points);Object.freeze(face.paint);Object.freeze(face)}Object.freeze(faces);Object.freeze(frame);
const base=drain(visibleVertexCandidates(frame)),budget=drain(budgetVertices(frame,()=>true));console.log(JSON.stringify({fixture:file.split('/').pop(),sha,availableTriangles,sourceTriangles:totalTriangles,faceCount:faces.length,baseline:base.value.kind,baselineYields:base.work,budget:budget.value.kind,budgetYields:budget.work,vertices:budget.value.vertices.length}));
