import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io');
export const geometryFile=resolve(root,'geometry.ts'),circleFile=resolve(root,'geometry/circle.ts'),csgFile=resolve(root,'geometry/csg.ts'),circularFile=resolve(root,'geometry/circular-solid.ts');
function replace(input:string,a:string,b:string){if(input.split(a).length!==2)throw Error('Hollow circle anchor: '+a.slice(0,100));return input.replace(a,b);}
export function hollowCircleGeometrySource(input:string){return replace(input,'    case "IFCCIRCLEPROFILEDEF":\n    case "IFCELLIPSEPROFILEDEF":','    case "IFCCIRCLEPROFILEDEF":\n    case "IFCCIRCLEHOLLOWPROFILEDEF":\n    case "IFCELLIPSEPROFILEDEF":');}
export function hollowCircleExtrusionSource(input:string){
 input=replace(input,"import {ifcCircularSolidWriteSteps} from './circular-solid.ts';","import {ifcCircularSolidWriteSteps,ifcHollowCircularSolidWriteSteps} from './circular-solid.ts';");
 input=replace(input,"['IFCCIRCLEPROFILEDEF','IFCELLIPSEPROFILEDEF']","['IFCCIRCLEPROFILEDEF','IFCCIRCLEHOLLOWPROFILEDEF','IFCELLIPSEPROFILEDEF']");
 input=replace(input,"profile.name,profile.name==='IFCELLIPSEPROFILEDEF'?'SemiAxis1':'Radius'","profile.name==='IFCELLIPSEPROFILEDEF'?'IFCELLIPSEPROFILEDEF':'IFCCIRCLEPROFILEDEF',profile.name==='IFCELLIPSEPROFILEDEF'?'SemiAxis1':'Radius'");
 input=replace(input," return yield* ifcCircularSolidWriteSteps({shape:'cylinder',radius,displacement:vector.map(value=>depth*value) as [number,number,number],profile:profileFrame,frame,scale},policy,make);",` const displacement=vector.map(value=>depth*value) as [number,number,number];
 if(profile.name==='IFCCIRCLEHOLLOWPROFILEDEF'){
  const thickness=ifcNumber(yield* ifcGeometryFieldSteps(graph,profile,'IFCCIRCLEHOLLOWPROFILEDEF','WallThickness')),inner=radius-thickness;
  if(!(thickness>0)||!Number.isFinite(thickness*scale)||thickness*scale<2**-1022||!(inner>0)||!(inner<radius)||!Number.isFinite(inner*scale)||inner*scale<2**-1022)throw new IfcStepError('geometry.profile','Positive finite normal wall thickness and smaller representable bore required');
  return yield* ifcHollowCircularSolidWriteSteps({radius,inner,displacement,profile:profileFrame,frame,scale},policy,make);
 }
 return yield* ifcCircularSolidWriteSteps({shape:'cylinder',radius,displacement,profile:profileFrame,frame,scale},policy,make);`);
 return input;
}
export function hollowCircleCircularSource(input:string){
 input=replace(input,"import{ifcMultiply,type IfcMatrix,type IfcTriangleMesh}from'../geometry.ts';","import{ifcMultiply,ifcTransform,type IfcMatrix,type IfcTriangleMesh}from'../geometry.ts';");
 return input+`
export interface IfcHollowCircularSolid{radius:number;inner:number;displacement:[number,number,number];profile:IfcMatrix;frame:IfcMatrix;scale:number}
/** 🟠 Build an annular shell with the same chord certificate and cooperative mesh writer as circular solids. */
export function* ifcHollowCircularSolidWriteSteps<T>(source:IfcHollowCircularSolid,policy:IfcCurveSampling,make:IfcMeshWriterFactory<T>):IfcIoSteps<T>{
 const{radius,inner,displacement,profile,frame,scale}=source,basis=ifcMultiply(frame,profile),worldRadius=circleBasisRadius(radius*scale,[basis[0],basis[1],basis[2]],[basis[4],basis[5],basis[6]]);
 if(worldRadius===undefined)throw new IfcStepError('geometry.range','Circle world radius requires a finite normal represented basis bound');
 const n=ifcCircleSegments(worldRadius,policy),point=(index:number):[number,number,number]=>{const ring=Math.floor(index/n),i=index%n,r=ring<2?radius:inner,angle=2*Math.PI*i/n,base=ifcTransform(profile,[r*Math.cos(angle),r*Math.sin(angle),0]),layer=ring%2,p=ifcTransform(frame,[base[0]+layer*displacement[0],base[1]+layer*displacement[1],base[2]+layer*displacement[2]]).map(v=>v*scale) as [number,number,number];if(p.some(v=>!Number.isFinite(v)))throw new IfcStepError('geometry.range','Circular shell coordinates exceed finite SI range');return p;};
 const writer=make(4*n,8*n);let failed=false,face=0;
 try{
  for(let i=0;i<4*n;i++){yield;const p=point(i);writer.point(i,p[0],p[1],p[2]);}
  const triangle=(a:number,b:number,c:number)=>{if(displacement[2]<0)[b,c]=[c,b];const origin=point(a),edges=[b,c].map(index=>point(index).map((v,k)=>v-origin[k]!)),sizes=edges.map(edge=>Math.max(...edge.map(Math.abs)));if(sizes.some(v=>!Number.isFinite(v)||v===0))throw new IfcStepError('geometry.precision','Circular shell vertices collapse at represented precision');const u=edges[0]!.map(v=>v/sizes[0]!),v=edges[1]!.map(v=>v/sizes[1]!),cross=[u[1]!*v[2]!-u[2]!*v[1]!,u[2]!*v[0]!-u[0]!*v[2]!,u[0]!*v[1]!-u[1]!*v[0]!];if(cross.every(v=>v===0))throw new IfcStepError('geometry.precision','Circular shell triangles collapse at represented precision');writer.triangle(face++,a,b,c);};
  for(let i=0;i<n;i++){const j=(i+1)%n;for(const t of [[i,j,n+j],[i,n+j,n+i],[2*n+i,3*n+j,2*n+j],[2*n+i,3*n+i,3*n+j],[i,2*n+i,2*n+j],[i,2*n+j,j],[n+i,n+j,3*n+j],[n+i,3*n+j,3*n+i]]){yield;triangle(t[0]!,t[1]!,t[2]!);}}
  return writer.finish();
 }catch(error){failed=true;throw error;}finally{try{writer.close();}catch(error){if(!failed)throw error;}}
}
`;
}
export function hollowCircleCsgSource(input:string){
 input=replace(input,"import {ifcCircleSegments} from './control.ts';\n",'');
 input=replace(input,"import {circleBasisRadius} from '../../../../../../📐️geometry/⭕️circle/🟦️.ts';\n",'');
 input=replace(input,"import {ifcCircularSolidWriteSteps} from './circular-solid.ts';","import {ifcCircularSolidWriteSteps,ifcHollowCircularSolidWriteSteps} from './circular-solid.ts';");
 const start=" const worldRadius=circleBasisRadius(radius*scale,[frame[0],frame[1],frame[2]],[frame[4],frame[5],frame[6]]);",i=input.indexOf(start);if(i<0||input.indexOf(start,i+1)>=0||!input.endsWith('}\n'))throw Error('Hollow circle swept-disk anchor');
 return input.slice(0,i)+" return yield* ifcHollowCircularSolidWriteSteps({radius,inner,displacement:[0,0,length],profile:ifcIdentity(),frame,scale},policy,ifcArrayMeshWriterFactory(maxValues));\n}\n";
}
export function register(){const pins=new Map([[geometryFile,'bc79398ca14c6405ae204ad1b3242a780ba8dc74f573625e5dd95c4a52b36f44'],[circleFile,'175900dafde83d693b9ae66eb9e1b96098ec481cd2082aa88a46c4b1721a18fd'],[csgFile,'efac1b0a23624c60e51b047a2c8296204cc94f4b6fd29616fbf8f9a1fe72b8bd'],[circularFile,'0b81e5db9134756bd9103d57d26ae3df6060667e7324c9050ef86431127092f5']]);const read=(path:string)=>{const source=readFileSync(path,'utf8');if(createHash('sha256').update(source).digest('hex')!==pins.get(path))throw Error('Hollow circle preimage changed: '+path);return source;};const sources=new Map([[geometryFile,hollowCircleGeometrySource(read(geometryFile))],[circleFile,hollowCircleExtrusionSource(read(circleFile))],[csgFile,hollowCircleCsgSource(read(csgFile))],[circularFile,hollowCircleCircularSource(read(circularFile))]]);plugin({name:'hollow-circle',setup(build){for(const [path,contents] of sources){const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(path)}));}}});}
