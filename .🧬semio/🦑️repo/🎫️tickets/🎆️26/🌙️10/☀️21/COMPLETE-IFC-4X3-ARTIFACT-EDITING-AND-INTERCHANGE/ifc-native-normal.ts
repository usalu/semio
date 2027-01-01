import {IfcNormalTransform,ifcMatrixOrientation} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/orientation.ts";
import {ifcNumber} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
/** 🧭 Bounded diagnostic agreement of transformed normals and represented triangles. */
export type NativeNormalMesh=Readonly<{positions:readonly (readonly number[])[];indices:readonly number[];normals?:readonly (readonly number[])[];normalIndices?:readonly number[]}>;
export interface NativeNormalFrame {readonly positions:readonly (readonly number[])[];readonly indices:readonly number[];readonly normals:readonly (readonly number[])[];readonly normalIndices:readonly number[];readonly minimumDot:number}
export const NATIVE_NORMAL_LIMIT=3072;
const rows=(v:readonly number[])=>v.length===3&&v.every(Number.isFinite);
const unit=(v:readonly number[])=>{const m=Math.max(...v.map(Math.abs));if(!(m>0)||!Number.isFinite(m))return;const x=v.map(n=>n/m),length=Math.hypot(...x);if(!(length>0)||!Number.isFinite(length))return;return x.map(n=>n/length)};
/** 🔬 Rejects nonfinite, opposed, orthogonal and numerically uncertain normal directions. */
export function* proveNormalFrameSteps(mesh:NativeNormalMesh):Generator<void,NativeNormalFrame|undefined,void>{
 yield;const {positions,indices,normals,normalIndices}=mesh;
 if(!normals||!normalIndices||!indices.length||indices.length%3||indices.length>NATIVE_NORMAL_LIMIT||positions.length>NATIVE_NORMAL_LIMIT||normals.length>NATIVE_NORMAL_LIMIT||normalIndices.length!==indices.length)return;
 const ps:number[][]=[],ns:number[][]=[],is:number[]=[],ni:number[]=[];
 for(const point of positions){yield;if(!rows(point))return;ps.push([...point])}
 for(const normal of normals){yield;if(!rows(normal)||!unit(normal))return;ns.push([...normal])}
 for(let i=0;i<indices.length;i++){yield;const a=indices[i]!,b=normalIndices[i]!;if(!Number.isSafeInteger(a)||a<0||a>=ps.length||!Number.isSafeInteger(b)||b<0||b>=ns.length)return;is.push(a);ni.push(b)}
 let minimumDot=Infinity;
 for(let i=0;i<is.length;i+=3){yield;const a=ps[is[i]!]!,b=ps[is[i+1]!]!,c=ps[is[i+2]!]!,u=unit(b.map((n,k)=>n-a[k]!)),v=unit(c.map((n,k)=>n-a[k]!));if(!u||!v)return;
  const raw=[u[1]!*v[2]!-u[2]!*v[1]!,u[2]!*v[0]!-u[0]!*v[2]!,u[0]!*v[1]!-u[1]!*v[0]!];if(!(Math.hypot(...raw)>1e-10))return;const cross=unit(raw);if(!cross)return;
  for(let j=0;j<3;j++){yield;const normal=unit(ns[ni[i+j]!]!)!,dot=cross[0]!*normal[0]!+cross[1]!*normal[1]!+cross[2]!*normal[2]!;if(!Number.isFinite(dot)||dot<=1e-10)return;minimumDot=Math.min(minimumDot,dot)}
 }
 return Object.freeze({positions:Object.freeze(ps.map(row=>Object.freeze(row))),indices:Object.freeze(is),normals:Object.freeze(ns.map(row=>Object.freeze(row))),normalIndices:Object.freeze(ni),minimumDot});
}
/** 🔍 Compares every live occurrence and vector against the immutable diagnostic capture. */
export function* normalFrameCurrentSteps(mesh:NativeNormalMesh,proof:NativeNormalFrame):Generator<void,boolean,void>{
 const arrays=[mesh.positions,mesh.indices,mesh.normals,mesh.normalIndices],captured=[proof.positions,proof.indices,proof.normals,proof.normalIndices];yield;
 for(let k=0;k<arrays.length;k++){const a=arrays[k],b=captured[k]!;if(!a||a.length!==b.length)return false;for(let i=0;i<a.length;i++){yield;const x=a[i],y=b[i];if(Array.isArray(y)){if(!Array.isArray(x)||x.length!==y.length||y.some((n,j)=>!Object.is(n,x[j])))return false}else if(!Object.is(x,y))return false}}
 return true;
}

/** 📍 Records a diagnostic against one owned graph snapshot and exact mesh object. */
export interface NativeOccurrence {readonly productId:bigint;readonly shapeId:bigint;readonly representationId:bigint;readonly representationIndex:number;readonly itemIndex:number;readonly path:readonly Readonly<{itemId:bigint;itemIndex:number;mapId?:bigint;representationId?:bigint}>[];readonly frame:readonly number[];readonly scale:number;readonly normal:NativeNormalFrame}
const occurrences=new WeakMap<object,{snapshot:object;proof:NativeOccurrence}>();
/** 🗂️ Stages a diagnostic only after mesh orientation and normal checks finish. */
export function recordNativeOccurrence(mesh:object,snapshot:object,owner:Omit<NativeOccurrence,"frame"|"path"|"normal"|"scale">,path:NativeOccurrence["path"]|undefined,frame:readonly number[],scale:number,normal:NativeNormalFrame|undefined):void{
 if(!normal||!path||!path.length||path.length>32||frame.length!==16||!frame.every(Number.isFinite)||!(scale>0)||!Number.isFinite(scale))return;
 const captured=Object.freeze(path.map(step=>Object.freeze({...step})));
 occurrences.set(mesh,{snapshot,proof:Object.freeze({...owner,path:captured,frame:Object.freeze([...frame]),scale,normal})});
}
/** 🔗 Inspects diagnostic evidence only; snapshot identity does not establish source currentness. */
export function inspectUnfencedNativeOccurrence(mesh:object,snapshot:object):NativeOccurrence|undefined{const x=occurrences.get(mesh);return x?.snapshot===snapshot?x.proof:undefined}

/** 🧬 Rechecks raw IFC corner indices and transformed authored normal directions. */
export function* authoredNormalCorrespondenceSteps(item:{name:string;args:any[]},frame:readonly number[],mesh:NativeNormalMesh):Generator<void,boolean,void>{
 yield;if(item.name!=="IFCTRIANGULATEDFACESET"||frame.length!==16||!mesh.normals||!mesh.normalIndices)return false;
 const sign=ifcMatrixOrientation(frame as any);if(!sign)return false;
 const aggregate=(v:any):any[]|undefined=>v?.kind==="aggregate"&&Array.isArray(v.value)?v.value:undefined;
 const normals=aggregate(item.args[1]),triangles=aggregate(item.args[3]),pn=item.args[4]?.kind==="unset"?undefined:aggregate(item.args[4]);
 if(!normals||!triangles||triangles.length*3!==mesh.indices.length||triangles.length*3>NATIVE_NORMAL_LIMIT)return false;
 const transform=IfcNormalTransform.capture(frame as any),number=(v:any)=>v?.kind==="integer"&&typeof v.value==="bigint"&&v.value>0n&&v.value<=BigInt(Number.MAX_SAFE_INTEGER)?Number(v.value)-1:-1;
 for(let t=0;t<triangles.length;t++){yield;const row=aggregate(triangles[t]);if(!row||row.length!==3)return false;
  for(let j=0;j<3;j++){yield;const source=sign<0?[0,2,1][j]!:j,raw=number(row[source]),pos=pn?number(pn[raw]):raw,offset=t*3+j;if(raw<0||pos<0||mesh.indices[offset]!==pos||mesh.normalIndices[offset]!==raw)return false;
   const sourceNormal=aggregate(normals[raw]);if(!sourceNormal||sourceNormal.length!==3)return false;
   let expected:number[];try{expected=transform.direction(sourceNormal.map(ifcNumber) as [number,number,number])}catch{return false}
   const actual=mesh.normals[raw];if(!actual||actual.length!==3||expected.some((v,i)=>!Number.isFinite(v)||v!==actual[i]))return false;
  }
 }
 return true;
}
