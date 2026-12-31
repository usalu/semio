/** 🪢 Certifies paired source surface boundaries without admitting face trims. */
import {parseIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import type {IfcEntity,IfcValue} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import {admitIfcCubicLinearSurface} from "./ifc-cubic-linear-surface.ts";
import cases from "./ifc-shared-cubic-rails-cases.json";
type Point=readonly [number,number,number];
type Exact=readonly [bigint,bigint,bigint];
const unit=10n**16n;
const same=(a:Exact,b:Exact)=>a.every((value,i)=>value===b[i]);
const subtract=(a:Exact,b:Exact):Exact=>[a[0]-b[0],a[1]-b[1],a[2]-b[2]];
const cross=(a:Exact,b:Exact):Exact=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
const list=(value:IfcValue|undefined,length:number)=>{if(value?.kind!=="aggregate"||value.value.length!==length)throw Error("rails.topology");return value.value};
const ref=(value:IfcValue|undefined,id:number)=>value?.kind==="reference"&&value.value===BigInt(id);
function integer(s:string):bigint{const m=/^(-?)([0-9]+)(?:\.([0-9]{1,16}))?$/.exec(s);if(!m)throw Error("rails.decimal");const value=BigInt(m[2]!)*unit+BigInt((m[3]??"").padEnd(16,"0"));return m[1]?-value:value}
function point(source:string,id:number):Exact{const m=new RegExp("(?:^|\\n)#"+id+"= IFCCARTESIANPOINT\\(\\(([^()]+)\\)\\);").exec(source);if(!m)throw Error("rails.point");const parts=m[1]!.split(",");if(parts.length!==3)throw Error("rails.dimension");return [integer(parts[0]!),integer(parts[1]!),integer(parts[2]!)]}
const numeric=(p:Exact):Point=>[Number(p[0])/Number(unit),Number(p[1])/Number(unit),Number(p[2])/Number(unit)];
const mix=(a:Point,b:Point,t:number):Point=>[(1-t)*a[0]+t*b[0],(1-t)*a[1]+t*b[1],(1-t)*a[2]+t*b[2]];
/** 🔒 Pins original bytes and verifies the four coincident domain boundaries only. */
export async function readSharedCubicRails(source:string,options:{maxBytes?:number;signal?:AbortSignal;progress?:(done:number,total:number)=>void}={}){
 const {signal,progress}=options;signal?.throwIfAborted();const limit=options.maxBytes??250000;
 if(typeof source!=="string"||!Number.isSafeInteger(limit)||limit<1||limit>250000||source.length>limit)throw RangeError("rails.source-limit");
 const bytes=new TextEncoder().encode(source);if(bytes.length>limit)throw RangeError("rails.source-limit");
 const digest=Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",bytes)),n=>n.toString(16).padStart(2,"0")).join("");signal?.throwIfAborted();if(digest!==cases.source)throw Error("rails.source-digest");
 for(const row of ["#15= IFCGEOMETRICREPRESENTATIONCONTEXT('Body','Model',3,0.00001,#14,#16);","#183= IFCSHAPEREPRESENTATION(#15,'Body','AdvancedBrep',(#180));","#17= IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);","#26= IFCUNITASSIGNMENT((#17,#18,#19,#27));","#25= IFCPROJECT('2oT9YYbSrBUghtexcAcblU',#6,'Grasshopper Project',$,$,'Grasshopper Project',$,(#15),#26);"])if(!source.includes(row))throw Error("rails.context");
 const precision=integer(cases.precision);if(precision<=0n)throw Error("rails.context");
 const snapshot=await parseIfc4x3Step(source,{signal,batchSize:128}),graph=new Map<bigint,IfcEntity>(snapshot.entities.map(entity=>[entity.id,entity])),get=(id:number)=>graph.get(BigInt(id));
 const result=[];
 for(const item of cases.rails){
  signal?.throwIfAborted();
  const edge=get(item.edge),curve=get(item.curve);
  if(edge?.name!=="IFCEDGECURVE"||!ref(edge.args[0],item.vertices[0]!)||!ref(edge.args[1],item.vertices[1]!)||!ref(edge.args[2],item.curve)||edge.args[3]?.kind!=="enum"||edge.args[3].value!=="T"||curve?.name!=="IFCPOLYLINE")throw Error("rails.topology");
  const points=list(curve.args[0],2);if(points.some((value,j)=>!ref(value,item.curvePoints[j]!)))throw Error("rails.topology");
  const params=[];const exact:Exact[][]=[];
  for(let side=0;side<2;side++){
   const face=get(item.faces[side]!),surface=get(item.surfaces[side]!),oriented=get(item.oriented[side]!);
   if(face?.name!=="IFCADVANCEDFACE"||!ref(face.args[1],item.surfaces[side]!)||oriented?.name!=="IFCORIENTEDEDGE"||!ref(oriented.args[2],item.edge)||oriented.args[3]?.kind!=="enum")throw Error("rails.topology");
   const bounds=list(face.args[0],1),bound=bounds[0]?.kind==="reference"?graph.get(bounds[0].value):undefined,loopId=bound?.args[0],loop=loopId?.kind==="reference"?graph.get(loopId.value):undefined;
   if(bound?.name!=="IFCFACEOUTERBOUND"||bound.args[1]?.kind!=="enum"||bound.args[1].value!=="F"||loop?.name!=="IFCEDGELOOP"||!list(loop.args[0],4).some(value=>ref(value,item.oriented[side]!)))throw Error("rails.topology");
   if(surface?.name!=="IFCBSPLINESURFACEWITHKNOTS")throw Error("rails.topology");
   const rows=list(surface.args[2],4),controls=item.controls[side]!,column=item.columns[side]!;
   if(rows.some((row,j)=>!ref(list(row,2)[column],controls[j]!)))throw Error("rails.topology");
   exact.push(controls.map(id=>point(source,id)));
   params.push(admitIfcCubicLinearSurface(id=>graph.get(id),BigInt(item.surfaces[side]!)).domain.u);
  }
  if(params[0]![0]!==params[1]![0]||params[0]![1]!==params[1]![1]||exact[0]!.some((p,j)=>!same(p,exact[1]![j]!)))throw Error("rails.boundary-mismatch");
  const orientation=item.oriented.map(id=>get(id)!.args[3]);if(orientation.some(x=>x?.kind!=="enum")||(orientation[0] as {value:string}).value===(orientation[1] as {value:string}).value)throw Error("rails.orientation");
  for(let j=0;j<2;j++){const vertex=get(item.vertices[j]!);if(vertex?.name!=="IFCVERTEXPOINT"||!ref(vertex.args[0],item.vertexPoints[j]!))throw Error("rails.topology");const endpoint=exact[0]![j?3:0]!;if(!same(endpoint,point(source,item.vertexPoints[j]!))||!same(endpoint,point(source,item.curvePoints[j]!)))throw Error("rails.endpoint")}
  const controls=exact[0]!.map(numeric),det=cross(subtract(exact[0]![1]!,exact[0]![0]!),subtract(exact[0]![3]!,exact[0]![0]!));if(det.every(n=>n===0n))throw Error("rails.not-curved");
  const p=exact[0]!,magnitude=(n:bigint)=>n<0n?-n:n,coordinateNumerators=[0,1,2].map(k=>{const e=3n*p[1]![k]!-2n*p[0]![k]!-p[3]![k]!,f=3n*p[2]![k]!-p[0]![k]!-2n*p[3]![k]!;return magnitude(e)>magnitude(f)?magnitude(e):magnitude(f)}),l1=coordinateNumerators.reduce((a,b)=>a+b,0n),bound=Object.freeze({coordinateNumerators:Object.freeze(coordinateNumerators.map(String)),denominator:String(4n*unit),l1Numerator:String(l1),context:cases.context,precision:cases.precision,unit:cases.unit,belowContextPrecision:l1<4n*precision});
  result.push(Object.freeze({status:"surface-boundary-only" as const,bound,edge:item.edge,faces:Object.freeze([...item.faces]),surfaces:Object.freeze([...item.surfaces]),controls:Object.freeze(controls.map(p=>Object.freeze(p))),cross:Object.freeze(det.map(String)),sample(t:number):Point{if(!Number.isFinite(t)||t<0||t>1)throw RangeError("rails.parameter");const [a,b,c,d]=controls as [Point,Point,Point,Point],ab=mix(a,b,t),bc=mix(b,c,t),cd=mix(c,d,t);return mix(mix(ab,bc,t),mix(bc,cd,t),t)}}));
  progress?.(result.length,cases.rails.length);signal?.throwIfAborted();await new Promise<void>(resolve=>setTimeout(resolve,0));
 }
 signal?.throwIfAborted();return Object.freeze(result);
}
