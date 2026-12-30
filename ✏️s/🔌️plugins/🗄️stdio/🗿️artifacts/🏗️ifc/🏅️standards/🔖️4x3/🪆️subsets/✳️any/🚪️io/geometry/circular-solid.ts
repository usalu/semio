/** 🛢️ Finite circular solids share ideal world-chord admission, ordered vertices and cooperative publication. */
import{IfcStepError,type IfcIoSteps}from'../control.ts';
import{ifcMultiply,ifcTransform,type IfcMatrix,type IfcTriangleMesh}from'../geometry.ts';
import{ifcCircleSegments,type IfcCurveSampling}from'./control.ts';
import{circleBasisRadius}from'../../../../../../📐️geometry/⭕️circle/🟦️.ts';
import{ifcArrayMeshWriterFactory,type IfcMeshWriterFactory}from'./mesh-writer.ts';
import{ifcConvexSolidWriteSteps}from'./convex-solid.ts';
export interface IfcCircularSolid{shape:'cylinder'|'cone';radius:number;displacement:[number,number,number];profile:IfcMatrix;frame:IfcMatrix;scale:number}
/** ⭕️ Profile placement affects each base point; displacement remains in the enclosing solid coordinate system. */
export function* ifcCircularSolidSteps(source:IfcCircularSolid,policy:IfcCurveSampling,maxValues:number):IfcIoSteps<Pick<IfcTriangleMesh,'positions'|'indices'>>{
 return yield* ifcCircularSolidWriteSteps(source,policy,ifcArrayMeshWriterFactory(maxValues));
}
/** ⭕️ Delegate the admitted circle boundary directly to its original endpoint. */
export function* ifcCircularSolidWriteSteps<T>(source:IfcCircularSolid,policy:IfcCurveSampling,make:IfcMeshWriterFactory<T>):IfcIoSteps<T>{
 const{shape,radius,displacement,profile,frame,scale}=source;
 if(shape!=='cylinder'&&shape!=='cone')throw new IfcStepError('geometry.csg','An explicit circular solid shape is required');
 const basis=ifcMultiply(frame,profile),worldRadius=circleBasisRadius(radius*scale,[basis[0],basis[1],basis[2]],[basis[4],basis[5],basis[6]]);
 if(worldRadius===undefined)throw new IfcStepError('geometry.range','Circle world radius requires a finite normal represented basis bound');
 const chords=ifcCircleSegments(worldRadius,policy);
 return yield* ifcConvexSolidWriteSteps({shape,boundary:{kind:'circle',radius,chords},displacement,profile,frame,scale},make);
}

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
