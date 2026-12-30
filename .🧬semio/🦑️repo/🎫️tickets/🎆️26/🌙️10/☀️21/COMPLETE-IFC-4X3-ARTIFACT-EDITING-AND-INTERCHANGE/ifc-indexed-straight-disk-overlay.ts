import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {resolve,dirname} from 'node:path';
import {plugin} from 'bun';
export const file=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry/csg.ts');
export const preimage='63010a84a6cc4baa3c36819bfc4164304d9e2d4f51ac9974754e4f5f90bd7e22';
export function source(s:string):string{
 const before=` const path=graph.ref(yield* field('Directrix'));if(path.name!=='IFCPOLYLINE')throw new IfcStepError('geometry.swept-path','Only a straight two-point 3D polyline directrix is supported');exact(path,['IFCPOLYLINE']);
 const points=ifcAggregate(yield* ifcGeometryFieldSteps(graph,path,'IFCPOLYLINE','Points'));if(points.length!==2)throw new IfcStepError('geometry.swept-path','Only a straight two-point 3D polyline directrix is supported');
 const start=yield* ifcGeometryVectorSteps(graph,points[0],'IFCCARTESIANPOINT',3),end=yield* ifcGeometryVectorSteps(graph,points[1],'IFCCARTESIANPOINT',3);`;
 const after=` const path=graph.ref(yield* field('Directrix'));
 const unsupported=():never=>{throw new IfcStepError('geometry.swept-path','Only a straight two-point 3D polyline or indexed line directrix is supported');};
 let start:[number,number,number],end:[number,number,number];
 if(path.name==='IFCPOLYLINE'){
  exact(path,['IFCPOLYLINE']);const points=ifcAggregate(yield* ifcGeometryFieldSteps(graph,path,'IFCPOLYLINE','Points'));if(points.length!==2)return unsupported();
  start=yield* ifcGeometryVectorSteps(graph,points[0],'IFCCARTESIANPOINT',3);end=yield* ifcGeometryVectorSteps(graph,points[1],'IFCCARTESIANPOINT',3);
 }else if(path.name==='IFCINDEXEDPOLYCURVE'){
  exact(path,['IFCINDEXEDPOLYCURVE']);const points=graph.ref(yield* ifcGeometryFieldSteps(graph,path,'IFCINDEXEDPOLYCURVE','Points'));exact(points,['IFCCARTESIANPOINTLIST3D']);
  const rows=ifcAggregate(yield* ifcGeometryFieldSteps(graph,points,'IFCCARTESIANPOINTLIST3D','CoordList'));if(rows.length!==2)return unsupported();
  const coordinates:[number,number,number][]=[];for(const row of rows){yield;const components=ifcAggregate(row);if(components.length!==3)return unsupported();coordinates.push(components.map(ifcNumber) as [number,number,number]);}
  const self=yield* ifcGeometryFieldSteps(graph,path,'IFCINDEXEDPOLYCURVE','SelfIntersect');if(self.kind!=='unset'&&(self.kind!=='enum'||self.value!=='F'))return unsupported();
  const segments=yield* ifcGeometryFieldSteps(graph,path,'IFCINDEXEDPOLYCURVE','Segments');let first=0,second=1;
  if(segments.kind!=='unset'){
   const list=ifcAggregate(segments);if(list.length!==1)return unsupported();const item=list[0]!;if(item.kind!=='typedValue'||item.value.name!=='IFCLINEINDEX'||item.value.items.length!==1)return unsupported();
   const indices=ifcAggregate(item.value.items[0]);if(indices.length!==2||indices.some(index=>index.kind!=='integer'||index.value<1n||index.value>2n))return unsupported();
   first=Number((indices[0] as {kind:'integer';value:bigint}).value)-1;second=Number((indices[1] as {kind:'integer';value:bigint}).value)-1;if(first===second)return unsupported();
  }
  start=coordinates[first]!;end=coordinates[second]!;
 }else return unsupported();`;
 if(s.split(before).length!==2)throw Error('indexed disk anchor');return s.replace(before,()=>after);
}
export function update():string{const s=readFileSync(file,'utf8');if(createHash('sha256').update(s).digest('hex')!==preimage)throw Error('indexed disk preimage');return source(s)}
export function register():void{const updated=update();plugin({name:'indexed-straight-disk',setup(builder){builder.onLoad({filter:/csg\.ts$/},args=>resolve(args.path)===file?{contents:updated,loader:'ts',resolveDir:dirname(file)}:undefined)}})}
