/** 🛡️ Exact bounded convex outward certificate for an authored binary64 mesh. */
import {IfcStepReader} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step-reader.ts";
import {prepareIfcStepSource} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step-source.ts";
import {parseIfc4x3Step,ifcNumber} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";

import {previewIfc4x3Type,type IfcTypePreviewMesh} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/type-preview.ts";

type P=[bigint,bigint,bigint];
type Q=[bigint,bigint];
type T=[number,number,number];
type Control={signal?:AbortSignal;progress?:(event:{phase:string;completed:number})=>void};
type Result={admitted:true;vertices:number;triangles:number;facets:number}|{admitted:false;reason:string};
const fail=(reason:string):{admitted:false;reason:string}=>({admitted:false,reason});
const abs=(n:bigint)=>n<0n?-n:n;
const gcd=(a:bigint,b:bigint):bigint=>{a=abs(a);b=abs(b);while(b)[a,b]=[b,a%b];return a;};
const sub=(a:P,b:P):P=>[a[0]-b[0],a[1]-b[1],a[2]-b[2]];
const cross=(a:P,b:P):P=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
const dot=(a:P,b:P)=>a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
const area=(a:Q,b:Q,c:Q)=>(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]);
const between=(a:Q,b:Q,p:Q)=>area(a,b,p)===0n&&p[0]>= (a[0]<b[0]?a[0]:b[0])&&p[0]<= (a[0]>b[0]?a[0]:b[0])&&p[1]>= (a[1]<b[1]?a[1]:b[1])&&p[1]<= (a[1]>b[1]?a[1]:b[1]);
const same=(a:Q,b:Q)=>a[0]===b[0]&&a[1]===b[1];
const opposite=(a:bigint,b:bigint)=>a<0n&&b>0n||a>0n&&b<0n;
const bits=new DataView(new ArrayBuffer(8));
function parts(n:number):[bigint,number]|undefined{
 if(!Number.isFinite(n)||Math.abs(n)>2**30)return;
 if(n===0)return [0n,0];
 bits.setFloat64(0,n,false);const word=bits.getBigUint64(0,false),exp=Number(word>>52n&2047n),fraction=word&((1n<<52n)-1n);
 const mantissa=exp?fraction+(1n<<52n):fraction;
 return [word>>63n?-mantissa:mantissa,exp?exp-1075:-1074];
}
function hull(points:Q[]):Q[]{
 const sorted=[...points].sort((a,b)=>a[0]<b[0]?-1:a[0]>b[0]?1:a[1]<b[1]?-1:a[1]>b[1]?1:0);
 const chain=(rows:Q[])=>{const out:Q[]=[];for(const p of rows){while(out.length>=2&&area(out[out.length-2]!,out[out.length-1]!,p)<=0n)out.pop();out.push(p);}return out;};
 const lo=chain(sorted),hi=chain([...sorted].reverse());return [...lo.slice(0,-1),...hi.slice(0,-1)];
}
function badIntersection(a:Q,b:Q,c:Q,d:Q):boolean{
 if((same(a,c)&&same(b,d))||(same(a,d)&&same(b,c)))return false;
 if(opposite(area(a,b,c),area(a,b,d))&&opposite(area(c,d,a),area(c,d,b)))return true;
 return between(a,b,c)&&!same(c,a)&&!same(c,b)||between(a,b,d)&&!same(d,a)&&!same(d,b)||
  between(c,d,a)&&!same(a,c)&&!same(a,d)||between(c,d,b)&&!same(b,c)&&!same(b,d);
}
/** 🔬 Validates supporting planes, edge and fan topology, and exact planar facet coverage. */
export async function certifyConvexOutward(input:readonly (readonly number[])[],faces:readonly (readonly number[])[],control:Control={}):Promise<Result>{
 control.signal?.throwIfAborted();
 if(!Array.isArray(input)||input.length<4||input.length>128||!Array.isArray(faces)||faces.length<4||faces.length>256)return fail("size");
 const coords=exactBinaryCoordinates(input);
 return coords?certifyExact(coords,faces,control):fail("numeric");
}

function exactBinaryCoordinates(input:readonly (readonly number[])[]):P[]|undefined{
 const raw=input.map(row=>Array.isArray(row)&&row.length===3?row.map(parts):[]);
 if(raw.some(row=>row.length!==3||row.some(v=>!v)))return;
 const pieces=raw.flat() as [bigint,number][],powers=pieces.filter(v=>v[0]!==0n).map(v=>v[1]);
 const low=Math.min(...powers),high=Math.max(...powers);if(!powers.length||high-low>256)return;
 return raw.map(row=>row.map(v=>v![0]===0n?0n:v![0]<<BigInt(v![1]-low)) as P);
}

async function certifyExact(coords:P[],faces:readonly (readonly number[])[],control:Control):Promise<Result>{
 const triangles:T[]=[];for(const row of faces){if(!Array.isArray(row)||row.length!==3||row.some(n=>!Number.isSafeInteger(n)||n<0||n>=coords.length)||new Set(row).size!==3)return fail("index");triangles.push([row[0]!,row[1]!,row[2]!]);}
 const used=[...new Set(triangles.flat())],keys=new Set<string>();
 for(const i of used){const key=coords[i]!.join(",");if(keys.has(key))return fail("duplicate-vertex");keys.add(key);}
 let work=0;const tick=async(phase:string)=>{if(++work%64===0){control.signal?.throwIfAborted();control.progress?.({phase,completed:work});await new Promise<void>(resolve=>setTimeout(resolve,0));control.signal?.throwIfAborted();}};
 const edges=new Map<string,{a:number;b:number;faces:number[]}>();
 for(let i=0;i<triangles.length;i++){const t=triangles[i]!;for(let j=0;j<3;j++){const a=t[j]!,b=t[(j+1)%3]!,key=a<b?a+":"+b:b+":"+a,prior=edges.get(key);if(!prior)edges.set(key,{a,b,faces:[i]});else{if(prior.a!==b||prior.b!==a||prior.faces.length!==1)return fail("edge");prior.faces.push(i);}}await tick("edges");}
 if([...edges.values()].some(e=>e.faces.length!==2))return fail("edge");
 const adjacent=triangles.map(()=>new Set<number>());
 for(const edge of edges.values()){const [a,b]=edge.faces;adjacent[a!]!.add(b!);adjacent[b!]!.add(a!);}
 const connected=(ids:number[])=>{const allowed=new Set(ids),seen=new Set<number>(),stack=[ids[0]!];while(stack.length){const n=stack.pop()!;if(seen.has(n))continue;seen.add(n);for(const q of adjacent[n]!)if(allowed.has(q))stack.push(q);}return seen.size===ids.length;};
 if(!connected(triangles.map((_,i)=>i)))return fail("disconnected");
 for(const v of used){const incident=triangles.flatMap((t,i)=>t.includes(v)?[i]:[]);if(!connected(incident))return fail("vertex-fan");await tick("fans");}
 const facets=new Map<string,{normal:P;offset:bigint;members:number[]}>();
 for(let i=0;i<triangles.length;i++){
  const [a,b,c]=triangles[i]!,origin=coords[a]!,n=cross(sub(coords[b]!,origin),sub(coords[c]!,origin));
  if(n.every(v=>v===0n))return fail("degenerate");
  let negative=false;for(const vertex of used){const side=dot(n,sub(coords[vertex]!,origin));if(side>0n)return fail("not-outward-supporting");if(side<0n)negative=true;await tick("planes");}
  if(!negative)return fail("dimension");
  let d=-dot(n,origin),div=gcd(gcd(gcd(n[0],n[1]),n[2]),d);const reduced:P=[n[0]/div,n[1]/div,n[2]/div];d/=div;
  const key=[...reduced,d].join(","),facet=facets.get(key);if(facet)facet.members.push(i);else facets.set(key,{normal:reduced,offset:d,members:[i]});
 }
 for(const facet of facets.values()){
  const drop=facet.normal.findIndex(n=>n!==0n),project=(p:P):Q=>drop===0?[p[1],p[2]]:drop===1?[p[0],p[2]]:[p[0],p[1]];
  const ids=used.filter(i=>dot(facet.normal,coords[i]!)+facet.offset===0n),points=ids.map(i=>project(coords[i]!)),polygon=hull(points);
  if(polygon.length<3)return fail("facet");
  const hullArea=abs(polygon.reduce((s,p,i)=>{const q=polygon[(i+1)%polygon.length]!;return s+p[0]*q[1]-p[1]*q[0];},0n));
  let sum=0n;const segments=new Map<string,[Q,Q]>();
  for(const i of facet.members){const t=triangles[i]!,p=t.map(id=>project(coords[id]!));sum+=abs(area(p[0]!,p[1]!,p[2]!));for(let j=0;j<3;j++){const a=t[j]!,b=t[(j+1)%3]!,key=a<b?a+":"+b:b+":"+a;segments.set(key,[p[j]!,p[(j+1)%3]!]);}}
  if(sum!==hullArea)return fail("facet-coverage");
  const lines=[...segments.values()];for(let i=0;i<lines.length;i++)for(let j=i+1;j<lines.length;j++){if(badIntersection(...lines[i]!,...lines[j]!))return fail("facet-intersection");await tick("facets");}
 }
 control.signal?.throwIfAborted();return{admitted:true,vertices:used.length,triangles:triangles.length,facets:facets.size};
}

/** 📄 Certifies only a directly authored, explicitly closed IFC4.3 triangulated face set. */
export async function certifyIfcConvexOutward(source:string,id:bigint,control:Control={}):Promise<Result&{sourceHash?:string}>{
 const shape=await readExactFaces(source,id,"T",control);
 if("reason" in shape)return shape;
 const result=await certifyExact(shape.lexical,shape.triangles,control);
 const bytes=new TextEncoder().encode(source);try{const hash=new Uint8Array(await crypto.subtle.digest("SHA-256",bytes));control.signal?.throwIfAborted();return {...result,sourceHash:Array.from(hash,b=>b.toString(16).padStart(2,"0")).join("")};}finally{bytes.fill(0);}
}

type ExactFaces={lexical:P[];triangles:number[][];snapshot:Awaited<ReturnType<typeof parseIfc4x3Step>>};
async function readExactFaces(source:string,id:bigint,closed:"T"|"F",control:Control):Promise<ExactFaces|ReturnType<typeof fail>>{
 control.signal?.throwIfAborted();
 if(typeof source!=="string"||source.length>4*1024*1024||new TextEncoder().encode(source).length>4*1024*1024)return fail("size");
 let points:number[][],triangles:number[][],listId:bigint,snapshot:Awaited<ReturnType<typeof parseIfc4x3Step>>,callerFailure:unknown,callerFailed=false;
 const report=(event:{phase:string;completed:number})=>{try{control.progress?.(event);}catch(error){callerFailure=error;callerFailed=true;throw error;}};
 try{
  snapshot=await parseIfc4x3Step(source,{signal:control.signal,progress:report});
  const item=snapshot.entities.find(row=>row.id===id);
  if(!item||item.name!=="IFCTRIANGULATEDFACESET"||item.complex?.length||item.args.length!==5||item.args[2]?.kind!=="enum"||item.args[2].value!==closed||
     closed==="F"&&item.args[1]?.kind!=="unset")return fail("source");
  const ref=item.args[0];if(ref?.kind!=="reference")return fail("source");
  listId=ref.value;const list=snapshot.entities.find(row=>row.id===ref.value);if(!list||list.name!=="IFCCARTESIANPOINTLIST3D"||list.complex?.length||list.args.length!==2)return fail("source");
  const aggregate=(value:any):any[]=>{if(value?.kind!=="aggregate")throw Error("aggregate");return value.value;};
  const pointRows=aggregate(list.args[0]);if(pointRows.length<(closed==="T"?4:3)||pointRows.length>128)return fail("size");
  points=pointRows.map(row=>aggregate(row).map(value=>{if(value?.kind!=="real")throw Error("real");return ifcNumber(value);}));
  const pnValues=item.args[4]?.kind==="unset"?undefined:aggregate(item.args[4]);if(pnValues&&pnValues.length>256)return fail("size");
  const pn=pnValues?.map(value=>{if(value?.kind!=="integer"||value.value<1n||value.value>BigInt(points.length))throw Error("pn");return Number(value.value-1n);});
  if(pn&&!pn.length)return fail("source");
  const faceRows=aggregate(item.args[3]);if(faceRows.length<(closed==="T"?4:1)||faceRows.length>256)return fail("size");
  triangles=faceRows.map(row=>aggregate(row).map(value=>{if(value?.kind!=="integer"||value.value<1n||value.value>BigInt(pn?.length??points.length))throw Error("index");const raw=Number(value.value-1n);return pn?pn[raw]!:raw;}));
 }catch(error){if(callerFailed)throw callerFailure;control.signal?.throwIfAborted();return fail("source");}
 const lexical=await exactSourceCoordinates(source,listId,points,control);if(!lexical)return fail("source-exact");
 return {lexical,triangles,snapshot};
}

async function exactSourceCoordinates(source:string,id:bigint,points:number[][],control:Control):Promise<P[]|undefined>{
 let callerFailure:unknown,callerFailed=false;const progress=(event:{phase:string;completed:number})=>{try{control.progress?.(event);}catch(error){callerFailure=error;callerFailed=true;throw error;}};
 try{
  const io={signal:control.signal,batchSize:256,progress},reader=new IfcStepReader(await prepareIfcStepSource(source,io),io);
  reader.enableOwnedCoordinateCapture();
  await reader.take("ISO-10303-21");await reader.take(";");await reader.take("HEADER");await reader.take(";");
  for(const name of ["FILE_DESCRIPTION","FILE_NAME","FILE_SCHEMA"]){if(await reader.word()!==name)return;await reader.args();await reader.take(";");}
  await reader.take("ENDSEC");await reader.take(";");await reader.take("DATA");await reader.take(";");
  while(!await reader.is("ENDSEC"))await reader.entity();
  const rows=reader.takeOwnedCoordinateCapture().get(id);
  if(!rows||rows.length!==points.length)return;
  const values:{n:bigint;e:number}[]=[];
  for(let i=0;i<rows.length;i++)for(let j=0;j<3;j++){
   const token=rows[i]?.[j],match=token&&/^([+-]?)([0-9]+)\.([0-9]*)(?:[Ee]([+-]?[0-9]+))?$/u.exec(token);
   if(!match||token.length>64||!Number.isFinite(points[i]?.[j])||Math.abs(points[i]![j]!)>2**30||Number(token)!==points[i]![j])return;
   const e=Number(match[4]??0)-match[3]!.length;if(!Number.isSafeInteger(e)||Math.abs(e)>64)return;
   values.push({n:(match[1]==="-"?-1n:1n)*BigInt(match[2]!+match[3]!),e});
  }
  const low=Math.min(...values.map(v=>v.e)),high=Math.max(...values.map(v=>v.e));if(high-low>64)return;
  const numbers=values.map(v=>v.n*10n**BigInt(v.e-low));
  return rows.map((_,i)=>numbers.slice(i*3,i*3+3) as P);
 }catch(error){if(callerFailed)throw callerFailure;control.signal?.throwIfAborted();return;}
}

type OpenWinding={admitted:true;triangles:number;boundaryEdges:number}|{admitted:false;reason:string};
const sameRow=(a:readonly number[],b:readonly number[])=>a.length===b.length&&a.every((value,i)=>value===b[i]);

/** 🪟 Verifies positive face winding on explicitly open authored tessellation. */
export async function certifyIfcOpenWinding(source:string,id:bigint,mesh:IfcTypePreviewMesh,control:Control={}):Promise<OpenWinding>{
 const shape=await readExactFaces(source,id,"F",control);
 if("reason" in shape)return shape;
 if(mesh.entityId!==id||mesh.positions.length!==shape.lexical.length||mesh.indices.length!==shape.triangles.length*3||
    !sameRow(mesh.indices,shape.triangles.flat()))return fail("represented");
 const replay=(await previewIfc4x3Type(shape.snapshot,mesh.typeId,{signal:control.signal,batchSize:32})).artifact?.filter(row=>row.entityId===id&&row.mapId===mesh.mapId);
 const expected=replay?.length===1?replay[0]:undefined;
 if(!expected||!sameRow(expected.mappingOrigin,mesh.mappingOrigin)||!sameRow(expected.indices,mesh.indices)||
    expected.positions.length!==mesh.positions.length||!expected.positions.every((row,index)=>sameRow(row,mesh.positions[index]!)))return fail("represented");
 const represented=exactBinaryCoordinates(mesh.positions);
 if(!represented)return fail("represented");
 const positions=shape.lexical.map(row=>row.join(",")),uniqueFaces=new Set<string>(),edges=new Map<string,number>();
 for(const [index,row] of shape.triangles.entries()){
  control.signal?.throwIfAborted();
  const [a,b,c]=row as T,pa=shape.lexical[a]!,pb=shape.lexical[b]!,pc=shape.lexical[c]!;
  if(row.length!==3||!pa||!pb||!pc)return fail("index");
  const sourceNormal=cross(sub(pb,pa),sub(pc,pa)),ra=represented[a]!,rb=represented[b]!,rc=represented[c]!;
  const renderedNormal=cross(sub(rb,ra),sub(rc,ra));
  if(dot(sourceNormal,renderedNormal)<=0n)return fail("winding");
  const ordinal=[positions[a]!,positions[b]!,positions[c]!],key=[...ordinal].sort().join(";");
  if(uniqueFaces.has(key))return fail("duplicate-face");
  uniqueFaces.add(key);
  for(let i=0;i<3;i++){
   const start=ordinal[i]!,end=ordinal[(i+1)%3]!,reverse=start>end;
   const pair=reverse?end+";"+start:start+";"+end,current=edges.get(pair);
   const direction=reverse?-1:1;
   if(current!==undefined&&current!==-direction)return fail("edge");
   edges.set(pair,current===undefined?direction:0);
  }
  if((index+1)%32===0){
   control.progress?.({phase:"open-winding",completed:index+1});
   await new Promise<void>(resolve=>setTimeout(resolve,0));
  }
 }
 control.signal?.throwIfAborted();
 const boundaryEdges=[...edges.values()].filter(edge=>edge!==0).length;
 return boundaryEdges?{admitted:true,triangles:shape.triangles.length,boundaryEdges}:fail("closed-topology");
}
