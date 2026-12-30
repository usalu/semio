import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io");
export const geometryFile=resolve(root,"geometry.ts"),typeFile=resolve(root,"type-preview.ts"),csgFile=resolve(root,"geometry/csg.ts");
function replace(input:string,a:string,b:string):string{if(input.split(a).length!==2)throw Error("Swept disk anchor: "+a.slice(0,100));return input.replace(a,b);}
export function sweptDiskCsgSource(input:string):string{
 input=replace(input,"import {ifcGeometryEntity as exact,ifcGeometryFieldSteps} from './source.ts';","import {ifcGeometryEntity as exact,ifcGeometryFieldSteps} from './source.ts';\nimport {ifcGeometryVectorSteps} from './vector.ts';\nimport {ifcAggregate,ifcNormalizeDirection} from '../geometry.ts';\nimport {ifcCircleSegments} from './control.ts';\nimport {circleBasisRadius} from '../../../../../../📐️geometry/⭕️circle/🟦️.ts';");
 return input+`
/** 🧵️ Bounded straight swept disks share the represented frame and one mesh grant. */
export function* ifcStraightSweptDiskSteps(graph:IfcGeometryGraph,solid:IfcEntity,world:IfcMatrix,scale:number,policy:IfcCurveSampling,maxValues:number):IfcIoSteps<Pick<IfcTriangleMesh,'positions'|'indices'>>{
 yield;exact(solid,['IFCSWEPTDISKSOLID']);const field=(name:string)=>ifcGeometryFieldSteps(graph,solid,'IFCSWEPTDISKSOLID',name);
 const path=graph.ref(yield* field('Directrix'));if(path.name!=='IFCPOLYLINE')throw new IfcStepError('geometry.swept-path','Only a straight two-point 3D polyline directrix is supported');exact(path,['IFCPOLYLINE']);
 const points=ifcAggregate(yield* ifcGeometryFieldSteps(graph,path,'IFCPOLYLINE','Points'));if(points.length!==2)throw new IfcStepError('geometry.swept-path','Only a straight two-point 3D polyline directrix is supported');
 const start=yield* ifcGeometryVectorSteps(graph,points[0],'IFCCARTESIANPOINT',3),end=yield* ifcGeometryVectorSteps(graph,points[1],'IFCCARTESIANPOINT',3);
 const radius=ifcNumber(yield* field('Radius')),innerValue=yield* field('InnerRadius'),startParam=yield* field('StartParam'),endParam=yield* field('EndParam');
 if(startParam.kind!=='unset'||endParam.kind!=='unset')throw new IfcStepError('geometry.swept-parameters','Explicit swept disk parameters are not supported');
 const inner=innerValue.kind==='unset'?undefined:ifcNumber(innerValue),delta=end.map((n,i)=>n-start[i]!) as [number,number,number],length=Math.hypot(...delta);
 if(!(scale>0)||!Number.isFinite(scale)||!(radius>0)||!Number.isFinite(radius*scale)||radius*scale<2**-1022||!(length>0)||!Number.isFinite(length*scale)||length*scale<2**-1022||inner!==undefined&&(!(inner>0)||!(inner<radius)||!Number.isFinite(inner*scale)||inner*scale<2**-1022))throw new IfcStepError('geometry.swept-disk','Finite positive normal dimensions and a smaller positive bore are required');
 const z=ifcNormalizeDirection(delta),ref:[number,number,number]=Math.abs(z[2])<0.9?[0,0,1]:[0,1,0],cross=(a:readonly number[],b:readonly number[]):[number,number,number]=>[a[1]!*b[2]!-a[2]!*b[1]!,a[2]!*b[0]!-a[0]!*b[2]!,a[0]!*b[1]!-a[1]!*b[0]!],x=ifcNormalizeDirection(cross(ref,z)),y=cross(z,x);
 const local:IfcMatrix=[...x,0,...y,0,...z,0,...start,1],frame=ifcMultiply(world,local);
 if(!ifcMatrixOrientation(frame))throw new IfcStepError('geometry.placement','Finite nonsingular geometry frame required');
 if(inner===undefined)return yield* ifcCircularSolidWriteSteps({shape:'cylinder',radius,displacement:[0,0,length],profile:ifcIdentity(),frame,scale},policy,ifcArrayMeshWriterFactory(maxValues));
 const worldRadius=circleBasisRadius(radius*scale,[frame[0],frame[1],frame[2]],[frame[4],frame[5],frame[6]]);if(worldRadius===undefined)throw new IfcStepError('geometry.range','Circle world radius requires a finite normal represented basis bound');
 const n=ifcCircleSegments(worldRadius,policy),point=(index:number):[number,number,number]=>{const ring=Math.floor(index/n),i=index%n,r=ring<2?radius:inner,angle=2*Math.PI*i/n,p=ifcTransform(frame,[r*Math.cos(angle),r*Math.sin(angle),(ring%2)*length]).map(v=>v*scale) as [number,number,number];if(p.some(v=>!Number.isFinite(v)))throw new IfcStepError('geometry.range','Swept disk coordinates exceed finite SI range');return p;};
 const writer=ifcArrayMeshWriterFactory(maxValues)(4*n,8*n);let failed=false,face=0;
 try{
  for(let i=0;i<4*n;i++){yield;const p=point(i);writer.point(i,p[0],p[1],p[2]);}
  const triangle=(a:number,b:number,c:number)=>{const origin=point(a),edges=[b,c].map(index=>point(index).map((v,k)=>v-origin[k]!)),sizes=edges.map(edge=>Math.max(...edge.map(Math.abs)));if(sizes.some(v=>!Number.isFinite(v)||v===0))throw new IfcStepError('geometry.precision','Swept disk vertices collapse at represented precision');const u=edges[0]!.map(v=>v/sizes[0]!),v=edges[1]!.map(v=>v/sizes[1]!);if(cross(u,v).every(v=>v===0))throw new IfcStepError('geometry.precision','Swept disk triangles collapse at represented precision');writer.triangle(face++,a,b,c);};
  for(let i=0;i<n;i++){const j=(i+1)%n;for(const t of [[i,j,n+j],[i,n+j,n+i],[2*n+i,3*n+j,2*n+j],[2*n+i,3*n+i,3*n+j],[i,2*n+i,2*n+j],[i,2*n+j,j],[n+i,n+j,3*n+j],[n+i,3*n+j,3*n+i]]){yield;triangle(t[0]!,t[1]!,t[2]!);}}
  return writer.finish();
 }catch(error){failed=true;throw error;}finally{try{writer.close();}catch(error){if(!failed)throw error;}}
}
`;
}
export function sweptDiskGeometrySource(input:string):string{
 input=replace(input,'import {ifcCsgSolidSteps} from "./geometry/csg.ts";','import {ifcCsgSolidSteps,ifcStraightSweptDiskSteps} from "./geometry/csg.ts";');
 input=replace(input,"'IFCEXTRUDEDAREASOLID','IFCREVOLVEDAREASOLID'","'IFCEXTRUDEDAREASOLID','IFCREVOLVEDAREASOLID','IFCSWEPTDISKSOLID'");
 return replace(input,"          if(item.name==='IFCCSGSOLID'){",`          if(item.name==='IFCSWEPTDISKSOLID'){const mesh=await runIfcIoSteps(ifcStraightSweptDiskSteps(graph,item,frame,scale,captured.curveSampling,remainingValues),control,'swept-disk');await publish({...mesh,entityId:item.id,productId:product.id,name:ifcText(product.args[2])},frame,'represented');continue;}
          if(item.name==='IFCCSGSOLID'){`);
}
export function sweptDiskTypeSource(input:string):string{
 input=replace(input,'import {ifcCsgSolidSteps} from "./geometry/csg.ts";','import {ifcCsgSolidSteps,ifcStraightSweptDiskSteps} from "./geometry/csg.ts";');
 input=replace(input,'    }else if(item.name==="IFCCSGSOLID") {',`    }else if(item.name==="IFCSWEPTDISKSOLID") {
     const orientation=ifcMatrixOrientation(world);if(!orientation)throw new IfcStepError("geometry.placement","Finite nonsingular geometry frame required");
     mesh=await runIfcIoSteps(ifcStraightSweptDiskSteps(graph,item,world,scale,captured.curveSampling,remaining),control,"type-swept-disk");
     if(orientation<0)await runIfcIoSteps(reverseTypeWinding(mesh),control,"type-swept-disk-orientation");
    }else if(item.name==="IFCCSGSOLID") {`);
 return input;
}
export function register(){const pins=new Map([[geometryFile,'0dd47f8f725f515c3356bbbea2e594afac2f1a0561e3480f0d5ea849b984f5d9'],[typeFile,'509ce158035b27025ff30c9a4aa30a9967592d50563e28f565fc819ddcae5e4c'],[csgFile,'a75eabdbdcd3bc5c507fc0eadf590a02cf557a0c41e3369150f6bd8782c068ef']]);const read=(path:string)=>{const source=readFileSync(path,'utf8');if(createHash('sha256').update(source).digest('hex')!==pins.get(path))throw Error('Swept disk preimage changed: '+path);return source;};const sources=new Map([[geometryFile,sweptDiskGeometrySource(read(geometryFile))],[typeFile,sweptDiskTypeSource(read(typeFile))],[csgFile,sweptDiskCsgSource(read(csgFile))]]);plugin({name:'swept-disk',setup(build){for(const [path,content] of sources){const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents:content,loader:'ts',resolveDir:dirname(path)}));}}});}
