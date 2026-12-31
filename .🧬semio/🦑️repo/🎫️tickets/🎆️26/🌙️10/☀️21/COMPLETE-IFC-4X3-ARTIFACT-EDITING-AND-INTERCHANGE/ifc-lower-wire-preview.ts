/** 🧵 Exposes source-proved side boundaries separately from unsupported solid geometry. */
import type {CurveLine,Point3} from './ifc-open-indexed-curve.ts';
import {inspectOriginalLowerLoop} from './ifc-lower-loop.ts';
import cases from './ifc-lower-loop-cases.json';
type Diagnostic={readonly code:string;readonly entityIds:readonly bigint[]};
type Options={signal:AbortSignal;checkCurrent:()=>void;maxBytes?:number;progress?:(done:number,total:number)=>void};
function point(source:string,id:number):Point3{const m=new RegExp('(?:^|\\n)#'+id+'= IFCCARTESIANPOINT\\(\\(([^()]+)\\)\\);').exec(source);if(!m)throw Error('wire.point');const p=m[1]!.split(',').map(Number);if(p.length!==3||p.some(n=>!Number.isFinite(n)))throw Error('wire.point');return p as Point3;}
/** 🪢 Returns the existing curve-line primitive and unchanged model diagnostics for the original selected product. */
export async function inspectLowerWirePreview<T extends Diagnostic>(source:string,productId:bigint,diagnostics:readonly T[],options:Options){
 const {signal,checkCurrent}=options;if(!signal||typeof checkCurrent!=='function')throw Error('wire.control');const guard=()=>{signal.throwIfAborted();checkCurrent();};guard();if(productId!==181n)throw Error('wire.owner');if(!diagnostics.some(d=>d.code==='geometry.unsupported-item'&&d.entityIds.includes(181n)&&d.entityIds.includes(180n)))throw Error('wire.diagnostic');
 await inspectOriginalLowerLoop(source,{signal,maxBytes:options.maxBytes,progress:(done,total)=>{guard();options.progress?.(done,total);guard();}});guard();
 for(const row of ["#181= IFCBUILDINGELEMENTPROXY('1hMBdOkWj7WhC2kvgZp44F',#6,'BuildingElementProxy',$,$,#184,#182,$,.NOTDEFINED.);","#182= IFCPRODUCTDEFINITIONSHAPE($,$,(#183));","#184= IFCLOCALPLACEMENT($,#11);","#11= IFCAXIS2PLACEMENT3D(#7,#10,#8);","#14= IFCAXIS2PLACEMENT3D(#7,#10,#8);","#7= IFCCARTESIANPOINT((0.0,0.0,0.0));","#10= IFCDIRECTION((0.0,0.0,1.0));"])if(!source.includes(row))throw Error('wire.frame');
 const vertices=[30n,36n,34n,32n],segments=cases.edges.map((edge,i)=>{const control=cases.incidentControls[i]!,line:CurveLine=[point(source,control[1]!),point(source,control[0]!)];return {edgeId:BigInt(edge),curveId:BigInt(cases.curves[i]!),faceId:BigInt(cases.incidentFaces[i]!),surfaceId:BigInt(cases.incidentSurfaces[i]!),startVertexId:vertices[i]!,endVertexId:vertices[(i+1)%4]!,line};});guard();
 return {productId,itemId:180n,status:'side-boundaries-only' as const,lines:segments.map(s=>s.line),segments,diagnostics,notice:{en:'Four verified side-surface boundaries; not a validated trim or solid. No cap fill. Not for measurement.',de:'Vier geprüfte Seitenflächenränder; Trimmung und Körper sind nicht geprüft. Keine gefüllte Abschlussfläche. Nicht zum Messen.'}};
}
