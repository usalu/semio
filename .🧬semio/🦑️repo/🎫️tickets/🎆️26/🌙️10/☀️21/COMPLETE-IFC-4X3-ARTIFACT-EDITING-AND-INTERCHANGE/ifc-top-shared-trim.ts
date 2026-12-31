/** 🧷 Proves four top shared trims of the pinned original IFC cube only. */
import {parseIfc4x3Step} from '../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts';
import {readIfcStraightAdvancedBoundary} from './ifc-straight-advanced-boundary.ts';
import {admitIfcCubicLinearSurface} from './ifc-cubic-linear-surface.ts';
import cases from './ifc-top-shared-trim-cases.json';
type Point=[number,number,number];
function exactDecimal(s:string):string{const m=/^([+-]?)(\d+)(?:\.(\d*))?$/.exec(s);if(!m)throw Error('trim.decimal');let digits=(m[2]!+(m[3]??'')).replace(/^0+/,'')||'0',scale=(m[3]??'').length;while(scale&&digits.endsWith('0')){digits=digits.slice(0,-1);scale--;}return (digits==='0'?'':m[1]==='-'?'-':'')+digits+':'+scale;}
function sourcePoint(source:string,id:number):string[]{const match=new RegExp('(?:^|\\n)#'+id+'= IFCCARTESIANPOINT\\(\\(([^()]+)\\)\\);\\r?(?:\\n|$)').exec(source);if(!match)throw Error('trim.source-point');const parts=match[1]!.split(',');if(parts.length!==3)throw Error('trim.dimension');return parts.map(exactDecimal);}
/** 🎯 Admits only the original bytes and checks exact decimal equality of cap and patch edge controls. */
export async function readSharedTopTrim(source:string,options:{maxBytes?:number;signal?:AbortSignal;progress?:(done:number,total:number)=>void}){
 const {signal,progress}=options;signal?.throwIfAborted();const limit=options.maxBytes??250000;if(!Number.isSafeInteger(limit)||limit<1||limit>250000||typeof source!=='string'||new TextEncoder().encode(source).length>limit)throw RangeError('trim.source-limit');
 const digest=Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',new TextEncoder().encode(source))),n=>n.toString(16).padStart(2,'0')).join('');signal?.throwIfAborted();if(digest!==cases.sourceSha256)throw Error('trim.source-digest');
 const snapshot=await parseIfc4x3Step(source),graph=new Map(snapshot.entities.map(e=>[e.id,e])),lookup=(id:bigint)=>graph.get(id),cap=readIfcStraightAdvancedBoundary(lookup,BigInt(cases.capFace));
 const result=[];for(let i=0;i<cases.edges.length;i++){signal?.throwIfAborted();const item=cases.edges[i]!,edge=cap.edges[i]!;if(Number(edge.id)!==item.edge||Number(edge.curveId)!==item.curve)throw Error('trim.topology');
  const face=lookup(BigInt(item.face)),surface=lookup(BigInt(item.surface)),oriented=lookup(BigInt(item.orientedEdge));
  if(face?.name!=='IFCADVANCEDFACE'||face.args[1]?.kind!=='reference'||face.args[1].value!==BigInt(item.surface)||surface?.name!=='IFCBSPLINESURFACEWITHKNOTS'||oriented?.name!=='IFCORIENTEDEDGE'||oriented.args[2]?.kind!=='reference'||oriented.args[2].value!==BigInt(item.edge)||oriented.args[3]?.kind!=='enum'||oriented.args[3].value!=='T')throw Error('trim.topology');
  const net=surface.args[2], row=net?.kind==='aggregate'?net.value[3]:undefined;
  if(row?.kind!=='aggregate'||row.value.length!==2||row.value.some((v,j)=>v.kind!=='reference'||v.value!==BigInt(item.controls[j]!)))throw Error('trim.control-topology');
  const curve=lookup(BigInt(item.curve)),points=curve?.args[0];if(curve?.name!=='IFCPOLYLINE'||points?.kind!=='aggregate'||points.value.length!==2||points.value.some((v,j)=>v.kind!=='reference'||v.value!==BigInt(item.points[j]!)))throw Error('trim.curve-topology');
  const bounds=face.args[0],boundRef=bounds?.kind==='aggregate'&&bounds.value.length===1?bounds.value[0]:undefined,bound=boundRef?.kind==='reference'?lookup(boundRef.value):undefined,loopRef=bound?.args[0],loop=loopRef?.kind==='reference'?lookup(loopRef.value):undefined,members=loop?.args[0];
  if(bound?.name!=='IFCFACEOUTERBOUND'||bound.args[1]?.kind!=='enum'||bound.args[1].value!=='F'||loop?.name!=='IFCEDGELOOP'||members?.kind!=='aggregate'||members.value.length!==4||!members.value.some(v=>v.kind==='reference'&&v.value===BigInt(item.orientedEdge)))throw Error('trim.side-bound');
  const patch=admitIfcCubicLinearSurface(lookup,BigInt(item.surface));
  for(let j=0;j<2;j++){const v=lookup(j===0?edge.startId:edge.endId),point=v?.args[0];if(v?.name!=='IFCVERTEXPOINT'||point?.kind!=='reference'||point.value!==BigInt(item.vertexPoints[j]!))throw Error('trim.vertex-topology');const exact=sourcePoint(source,item.controls[j]!).join('|');if(exact!==sourcePoint(source,item.points[j]!).join('|')||exact!==sourcePoint(source,item.vertexPoints[j]!).join('|'))throw Error('trim.exact-controls');}
  const start=[...edge.start] as Point,end=[...edge.end] as Point;
  result.push({face:item.face,surface:item.surface,edge:item.edge,curve:item.curve,capDirection:1,sideDirection:-1,start,end,sample(t:number):Point{if(!Number.isFinite(t)||t<0||t>1)throw RangeError('trim.parameter');return patch.sample(patch.domain.u[1],patch.domain.v[0]+t*(patch.domain.v[1]-patch.domain.v[0])) as Point;}});progress?.(i+1,cases.edges.length);await Promise.resolve();
 }signal?.throwIfAborted();return result;
}
