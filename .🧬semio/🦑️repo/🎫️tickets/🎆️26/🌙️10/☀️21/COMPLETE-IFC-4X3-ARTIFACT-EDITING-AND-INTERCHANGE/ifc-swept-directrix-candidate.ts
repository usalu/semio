import {ifcAggregate,type IfcGeometryGraph,type IfcMatrix} from '../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry.ts';
import {ifcGeometryEntity as exact,ifcGeometryFieldSteps as field} from '../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry/source.ts';
import {ifcNumber} from '../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts';
import type {IfcEntity} from '../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts';
import {CurveBudget,sampleOpenIndexedCurve,type Point3,type CurveSegment,type CurveControl,type CurveLine} from './ifc-open-indexed-curve.ts';

/** 🧭 Read one exact untrimmed swept-disk directrix from an already captured owner graph. */
export async function inspectSweptDirectrix(graph:IfcGeometryGraph,item:IfcEntity,world:IfcMatrix,scale:number,toleranceMetres:number,control:CurveControl):Promise<{itemId:bigint;curveId:bigint;lines:CurveLine[]}>{
 const reject=():never=>{throw Error('ifc.centerline.unsupported')};
 control={...control};if(!Number.isSafeInteger(control.maxWork)||control.maxWork<1||control.maxWork>4000000||!Number.isSafeInteger(control.batch)||control.batch<1||control.batch>1024||!(control.budget instanceof CurveBudget)||typeof control.checkCurrent!=='function'||typeof control.yieldControl!=='function'||graph.lookup(item.id)!==item)return reject();
 function* decode(){
  yield;exact(item,['IFCSWEPTDISKSOLID']);const read=(name:string)=>field(graph,item,'IFCSWEPTDISKSOLID',name),curve=graph.ref(yield* read('Directrix')),radius=ifcNumber(yield* read('Radius'));
  if(!(radius>0)||!Number.isFinite(radius))return reject();
  for(const name of ['InnerRadius','StartParam','EndParam'])if((yield* read(name)).kind!=='unset')return reject();
  exact(curve,['IFCINDEXEDPOLYCURVE']);const pointsEntity=graph.ref(yield* field(graph,curve,'IFCINDEXEDPOLYCURVE','Points'));exact(pointsEntity,['IFCCARTESIANPOINTLIST3D']);
  const rows=ifcAggregate(yield* field(graph,pointsEntity,'IFCCARTESIANPOINTLIST3D','CoordList')),rawSegments=yield* field(graph,curve,'IFCINDEXEDPOLYCURVE','Segments'),self=yield* field(graph,curve,'IFCINDEXEDPOLYCURVE','SelfIntersect');
  if(rawSegments.kind!=='aggregate'||!rawSegments.value.length||rawSegments.value.length>control.maxWork||rows.length<2||rows.length>control.maxWork||self.kind!=='unset'&&(self.kind!=='enum'||self.value!=='F'))return reject();
  const points:Point3[]=[];for(const row of rows){yield;const components=ifcAggregate(row);if(components.length!==3)return reject();const point=components.map(ifcNumber) as Point3;if(point.some(x=>!Number.isFinite(x)))return reject();points.push(point);}
  const segments:CurveSegment[]=[];for(const raw of rawSegments.value){
   yield;if(raw.kind!=='typedValue'||raw.value.items.length!==1||!['IFCLINEINDEX','IFCARCINDEX'].includes(raw.value.name))return reject();const list=ifcAggregate(raw.value.items[0]);if(list.length>control.maxWork)return reject();const indices:number[]=[];
   for(const v of list){yield;if(v.kind!=='integer'||v.value<1n||v.value>BigInt(points.length))return reject();indices.push(Number(v.value));}
   segments.push({kind:raw.value.name==='IFCARCINDEX'?'arc':'line',indices});
  }
  return {curveId:curve.id,points,segments};
 }
 const iterator=decode();let work=0;
 for(;;){control.signal.throwIfAborted();control.checkCurrent();control.budget.takeWork();if(++work>control.maxWork)return reject();const result=iterator.next();if(result.done){const lines=await sampleOpenIndexedCurve(result.value.points,result.value.segments,world,scale,toleranceMetres,control);control.signal.throwIfAborted();control.checkCurrent();return {itemId:item.id,curveId:result.value.curveId,lines};}if(work%control.batch===0){control.progress?.(work,control.maxWork);await control.yieldControl();}}
}
