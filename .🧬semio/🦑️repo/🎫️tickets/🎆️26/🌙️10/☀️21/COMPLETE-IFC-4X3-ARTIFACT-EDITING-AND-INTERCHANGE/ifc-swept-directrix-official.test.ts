import {expect,test} from 'bun:test';
import {createHash} from 'node:crypto';
import {createRequire} from 'node:module';
import {resolve} from 'node:path';
import {CurveBudget} from './ifc-open-indexed-curve.ts';
import {inspectSweptDirectrix} from './ifc-swept-directrix-candidate.ts';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any'),{parseIfc4x3Step}=await import(resolve(root,'🚪️io/step.ts')),{IfcGeometryGraph,ifcAggregate,ifcMultiply,extractIfc4x3Triangles}=await import(resolve(root,'🚪️io/geometry.ts')),{IfcRepresentationCursor}=await import(resolve(root,'🚪️io/geometry/mapping.ts')),{ifcCircleSegments}=await import(resolve(root,'🚪️io/geometry/control.ts')),{runIfcIoSteps}=await import(resolve(root,'🚪️io/control.ts'));
const {Vector3,Matrix4}=createRequire(resolve(import.meta.dirname,'🗑️generated/browser-deps/package.json'))('three'),pkg=resolve(import.meta.dirname,'🗑️generated/web-ifc-proof'),web=createRequire(resolve(pkg,'package.json'))(resolve(pkg,'web-ifc-api-node.js'));
const source=await Bun.file(resolve(root,'🧪️fixtures/official/reinforcing-assembly.ifc')).text();
test('original mapped bars preserve source witnesses against WebIFC and Three.js',async()=>{
 expect(createHash('sha256').update(source).digest('hex')).toBe('4ae0a9b011cd7b56d811afb49ff6aa469466c577ddb52f7ca2693183fa1c645a');
 const snapshot=await parseIfc4x3Step(source),serialize=()=>JSON.stringify(snapshot,(_k,v)=>typeof v==='bigint'?v.toString():v),before=serialize(),captured=await IfcGeometryGraph.capture(snapshot),graph=captured.artifact!;expect(graph).toBeDefined();const scale=await graph.lengthScaleAsync();expect(scale).toBe(.001);
 const api=new web.IfcAPI();await api.Init();const model=api.OpenModel(Buffer.from(source));
 try{const sourcePoints=api.GetLine(model,204).CoordList.map((p:any)=>p.map((x:any)=>x.value)),sourceSegments=api.GetLine(model,205).Segments.map((x:any)=>x.value as number[]);const budget=new CurveBudget(100000,10000);
  for(const [id,offset] of [[248n,25],[261n,175]] as const){
   const product=graph.lookup(id)!,shape=graph.ref(product.args[6]),rep=graph.ref(ifcAggregate(shape.args[2])[0]),context=graph.ref(rep.args[0]),parent=graph.ref(context.args[6]),frame=ifcMultiply(graph.axis(parent.args[4]),await graph.placementAsync(product.args[5]));
   const cursor=new IfcRepresentationCursor(graph,ifcAggregate(rep.args[3]),frame,32,100000),leaf=await runIfcIoSteps(cursor.nextSteps(),{},'mappings');expect(leaf?.item.id).toBe(206n);
   const native=api.GetLine(model,Number(id)),placement=api.GetLine(model,native.ObjectPlacement.value),axis=api.GetLine(model,placement.RelativePlacement.value),target=api.GetLine(model,id===248n?243:256),origin=api.GetLine(model,target.LocalOrigin.value).Coordinates.map((x:any)=>x.value);expect(origin).toEqual([0,offset,0]);expect(placement.PlacementRelTo).toBeNull();expect(axis.Location.value).toBe(2);expect(axis.Axis).toBeNull();expect(axis.RefDirection).toBeNull();expect(target.Scale.value).toBe(1);for(const [field,expected] of [['Axis1',[1,0,0]],['Axis2',[0,1,0]],['Axis3',[0,0,1]]] as const)expect(api.GetLine(model,target[field].value).DirectionRatios.map((v:any)=>v.value)).toEqual(expected);
   const control={signal:new AbortController().signal,maxWork:100000,maxSegments:10000,budget,batch:32,yieldControl:async()=>{},checkCurrent:()=>{},fullCircleSegments:(r:number,t:number,n:number)=>ifcCircleSegments(r,{absoluteChordErrorMetres:t,relativeChordError:0,maxSegments:n})};
   const result=await inspectSweptDirectrix(graph,leaf!.item,leaf!.world,scale,.00001,control);expect(result.curveId).toBe(205n);expect(result.lines.length).toBeGreaterThan(13);
   const independent=new Matrix4().makeTranslation(0,offset,0),world=(p:number[])=>new Vector3(...p).applyMatrix4(independent).multiplyScalar(.001).toArray();
   for(const point of sourcePoints){const expected=world(point);expect(result.lines.some(([a,b])=>[a,b].some(q=>q.every((n,i)=>Math.abs(n-expected[i])<1e-12)))).toBe(true);}
   let at=0;for(const ids of sourceSegments){const end=world(sourcePoints[ids.at(-1)!-1]!),part:typeof result.lines=[];while(at<result.lines.length){const line=result.lines[at++]!;part.push(line);if(line[1].every((v,i)=>Math.abs(v-end[i])<1e-12))break;}expect(part.length).toBeGreaterThan(0);expect(part.at(-1)![1].every((v,i)=>Math.abs(v-end[i])<1e-12)).toBe(true);
    if(ids.length===3){const p=new Vector3(...sourcePoints[ids[0]!-1]),u=new Vector3(...sourcePoints[ids[1]!-1]).sub(p),v=new Vector3(...sourcePoints[ids[2]!-1]).sub(p),normal=u.clone().cross(v),center=p.clone().add(v.clone().cross(normal).multiplyScalar(u.lengthSq()).add(normal.clone().cross(u).multiplyScalar(v.lengthSq())).multiplyScalar(1/(2*normal.lengthSq()))),radius=p.distanceTo(center),inverse=independent.clone().invert();for(const [a,b] of part){const mid=new Vector3(...a).add(new Vector3(...b)).multiplyScalar(500).applyMatrix4(inverse);expect(Math.abs(mid.distanceTo(center)-radius)*.001).toBeLessThanOrEqual(.00001);}}
   }expect(at).toBe(result.lines.length);
  }
  expect(serialize()).toBe(before);const preview=await extractIfc4x3Triangles(snapshot);expect(preview.diagnostics.some((d:any)=>d.entityIds.includes(248n)&&d.message.includes('geometry.swept-path'))).toBe(true);
 }finally{api.CloseModel(model);api.Dispose()}
});
test('source decoder refuses changed trim, segment order and geometry',async()=>{
 const variants=[source.replace('#206= IFCSWEPTDISKSOLID(#205,6.0,$,$,$);','#206= IFCSWEPTDISKSOLID(#205,6.0,$,0.,$);'),source.replace('IFCARCINDEX((2,3,4))','IFCARCINDEX((3,2,4))'),source.replace('IFCARCINDEX((2,3,4))','IFCARCINDEX((2,3,9999))'),source.replace('#206= IFCSWEPTDISKSOLID(#205,6.0,$,$,$);','#206= IFCSWEPTDISKSOLID(#205,0.0,$,$,$);')];
 for(const text of variants){expect(text).not.toBe(source);const snapshot=await parseIfc4x3Step(text),graph=(await IfcGeometryGraph.capture(snapshot)).artifact!,item=graph.lookup(206n)!;const control={signal:new AbortController().signal,maxWork:100000,maxSegments:10000,budget:new CurveBudget(100000,10000),batch:32,yieldControl:async()=>{},checkCurrent:()=>{},fullCircleSegments:(r:number,t:number,n:number)=>ifcCircleSegments(r,{absoluteChordErrorMetres:t,relativeChordError:0,maxSegments:n})};await expect(inspectSweptDirectrix(graph,item,[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1],.001,.00001,control)).rejects.toThrow();}
});
