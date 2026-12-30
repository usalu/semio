/** 📍 Admits the two declared distance slots of an exclusively represented fixed-reference sweep. */
async function inspectFixedReferenceStation(snapshot:IfcSnapshot,product:IfcEntity,definition:IfcEntity,representation:IfcEntity,item:IfcEntity,entries:Map<bigint,IfcEntity>,control:IfcIoControl):Promise<IfcSectionStationEdit|undefined>{
 const directrixId=reference(field(item,"DIRECTRIX")),directrix=directrixId===undefined?undefined:entries.get(directrixId);
 if(!directrix||directrix.name!=="IFCGRADIENTCURVE"||directrix.complex?.length)return;
 const stations:Station[]=[];
 for(const name of ["STARTPARAM","ENDPARAM"]){const declared=declaredField(item,name),measure=declared.value;
  if(measure?.kind!=="typedValue"||measure.value.name!=="IFCLENGTHMEASURE"||measure.value.items.length!==1)return;
  const value=finiteNumber(measure.value.items[0]);if(value===undefined)return;
  stations.push({id:item.id,index:declared.index,value});
 }
 const owners=new Map<bigint,bigint>([[definition.id,product.id],[representation.id,definition.id],[item.id,representation.id]]),seen=new Set<bigint>();let visited=0;
 for(const entry of snapshot.entities)for(const value of entityValues(entry)){
  if(++visited%1024===0)await ifcCheckpoint(control,"section-station-owners",visited,0);
  if(value.kind!=="reference"||!owners.has(value.value))continue;
  if(owners.get(value.value)!==entry.id||seen.has(value.value))return;seen.add(value.value);
 }
 control.signal?.throwIfAborted();if(seen.size!==owners.size)return;
 const captured=captureIfcGeometryControl(control),scope=captureIfcIoControlScope(captured);
 return scope.run(async()=>{try{
  const graph=(await IfcGeometryGraph.capture(snapshot,scope.control)).artifact;if(!graph)return;
  const represented=graph.ref(representation.args[0]),context=represented.name==="IFCGEOMETRICREPRESENTATIONSUBCONTEXT"?graph.ref(represented.args[6]):represented;
  const placement=await graph.placementAsync(field(product,"OBJECTPLACEMENT"),scope.control),frame=ifcMultiply(graph.axis(context.args[4]),placement),scale=await graph.lengthScaleAsync(scope.control);
  await runIfcIoSteps(ifcFixedReferenceSteps(graph,item,frame,scale,captured.curveSampling,scope.control.maxValues!,representation),scope.control,"fixed-station-geometry");
  const precision=ifcNumber(field(context,"PRECISION"));
  const path=await runIfcIoSteps(gradientPathSteps(graph,directrix,precision,captured.curveSampling.maxSegments),scope.control,"section-station-curve");
  const proof:IfcSectionStationEdit={product:product.id,item:item.id,directrix:directrix.id,length:path.length,curvature:path.curvatureBound,stations:[stations[0]!,stations[1]!]};
  return sectionStationIssue(proof,stations.map(s=>s.value))?undefined:proof;
 }catch(error){scope.rethrowCallerFailure();if(!(error instanceof IfcStepError)||error.code==="io.cancelled")throw error;}});
}
