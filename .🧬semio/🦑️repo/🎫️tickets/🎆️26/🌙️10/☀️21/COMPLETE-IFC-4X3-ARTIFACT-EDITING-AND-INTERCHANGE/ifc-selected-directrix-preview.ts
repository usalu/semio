import {IfcGeometryGraph,ifcAggregate,ifcMultiply} from '../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry.ts';
import {IfcRepresentationCursor} from '../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry/mapping.ts';
import {ifcGeometryEntity as exact,ifcGeometryFieldSteps as field} from '../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry/source.ts';
import {captureIfcGeometryControl,ifcCircleSegments,type IfcGeometryControl} from '../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry/control.ts';
import {ifcCheckpoint,runIfcIoSteps} from '../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/control.ts';
import type {IfcSnapshot} from '../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts';
import {CurveBudget,type CurveLine} from './ifc-open-indexed-curve.ts';
import {inspectSweptDirectrix} from './ifc-swept-directrix-candidate.ts';

/** 🧭 Inspect one selected reinforcing bar's mapped swept directrix without publishing body geometry. */
export async function inspectSelectedDirectrix(snapshot:IfcSnapshot,id:bigint,source:IfcGeometryControl,checkCurrent:()=>void):Promise<{productId:bigint;itemId:bigint;curveId:bigint;lines:CurveLine[];bounds:{min:[number,number,number];max:[number,number,number]}}>{
 const original=captureIfcGeometryControl(source),signal=original.signal;if(!signal||typeof checkCurrent!=='function')throw Error('directrix.unsupported');
 const batch=256,maxWork=Math.min(original.maxValues!,4000000),maxSegments=4096,budget=new CurveBudget(maxWork,maxSegments),guard=()=>{signal.throwIfAborted();checkCurrent();};
 let progress=0;const counted={...original,batchSize:batch,maxValues:maxWork,progress:(event:{phase:string;completed:number;total:number})=>{guard();const capture=event.phase.startsWith('capture-');budget.takeWork(capture?1:batch);if(!capture||++progress%batch===0)original.progress?.(event);}};
 guard();const admission=await IfcGeometryGraph.capture(snapshot,counted);guard();const graph=admission.artifact;if(!graph)throw Error('directrix.unsupported');
 const product=graph.lookup(id);if(!product)throw Error('directrix.unsupported');exact(product,['IFCREINFORCINGBAR']);
 const read=async(entity:typeof product,owner:string,name:string)=>runIfcIoSteps(field(graph,entity,owner,name),counted,'directrix-declaration');
 const shape=graph.ref(await read(product,'IFCPRODUCT','Representation'));exact(shape,['IFCPRODUCTDEFINITIONSHAPE']);
 const scale=await graph.lengthScaleAsync(counted),placement=await graph.placementAsync(await read(product,'IFCPRODUCT','ObjectPlacement'),counted);guard();const representations=ifcAggregate(await read(shape,'IFCPRODUCTREPRESENTATION','Representations'));if(!representations.length||representations.length>maxWork)throw Error('directrix.unsupported');
 let result:{productId:bigint;itemId:bigint;curveId:bigint;lines:CurveLine[]}|undefined;
 for(const ref of representations){
  budget.takeWork();guard();const rep=graph.ref(ref);if(rep.name!=='IFCSHAPEREPRESENTATION')continue;exact(rep,['IFCSHAPEREPRESENTATION']);const identifier=await read(rep,'IFCREPRESENTATION','RepresentationIdentifier');if(identifier.kind!=='string'||identifier.value!=='Body')continue;
  const context=graph.ref(await read(rep,'IFCREPRESENTATION','ContextOfItems')),parent=context.name==='IFCGEOMETRICREPRESENTATIONSUBCONTEXT'?graph.ref(await read(context,'IFCGEOMETRICREPRESENTATIONSUBCONTEXT','ParentContext')):context;exact(parent,['IFCGEOMETRICREPRESENTATIONCONTEXT']);
  const frame=ifcMultiply(graph.axis(await read(parent,'IFCGEOMETRICREPRESENTATIONCONTEXT','WorldCoordinateSystem')),placement),cursor=new IfcRepresentationCursor(graph,ifcAggregate(await read(rep,'IFCREPRESENTATION','Items')),frame,original.maxDepth!,maxWork);
  for(;;){const leaf=await runIfcIoSteps(cursor.nextSteps(),counted,'directrix-mapping');guard();if(!leaf)break;if(result||leaf.item.name!=='IFCSWEPTDISKSOLID')throw Error('directrix.unsupported');
   const out=await inspectSweptDirectrix(graph,leaf.item,leaf.world,scale,.00001,{signal,maxWork,maxSegments,budget,batch:256,checkCurrent,yieldControl:()=>ifcCheckpoint(counted,'directrix-sampling',0,0),fullCircleSegments:(radius,tolerance,limit)=>ifcCircleSegments(radius,{absoluteChordErrorMetres:tolerance,relativeChordError:0,maxSegments:limit})});guard();result={productId:id,...out};
  }
 }
 if(!result||!result.lines.length)throw Error('directrix.unsupported');
 const min:[number,number,number]=[Infinity,Infinity,Infinity],max:[number,number,number]=[-Infinity,-Infinity,-Infinity];
 for(let i=0;i<result.lines.length;i++){budget.takeWork();for(const point of result.lines[i]!)for(let k=0;k<3;k++){min[k]=Math.min(min[k]!,point[k]!);max[k]=Math.max(max[k]!,point[k]!);}if(i%batch===0)await ifcCheckpoint(counted,'directrix-bounds',i,result.lines.length);}
 guard();return {...result,bounds:{min,max}};
}
