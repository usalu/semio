import {resolve} from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const {IfcGeometryGraph,ifcAggregate,ifcMultiply,ifcTransform}=await import(resolve(root,"🚪️io/geometry.ts"));
const {captureIfcIoControlScope,ifcCheckpoint,runIfcIoSteps}=await import(resolve(root,"🚪️io/control.ts"));
const {ifcGeometryVectorSteps}=await import(resolve(root,"🚪️io/geometry/vector.ts"));
const {ifcIsSubtype}=await import(resolve(root,"🧬️schema/📚️catalog/🟦️.ts"));
type Point=[number,number,number];
export type AxisLine={productId:bigint;representationId:bigint;itemId:bigint;points:[Point,Point]};

/** 📏 Extracts direct authored 3D axis lines without changing the triangle preview or its diagnostics. */
export async function inspectAxisLines(snapshot:any,source:any={}):Promise<{lines:AxisLine[];unsupported:bigint[]}>{
 const scope=captureIfcIoControlScope(source),control=scope.control;
 return scope.run(async()=>{
  const admitted=await IfcGeometryGraph.capture(snapshot,control);if(!admitted.artifact)throw Error("Axis graph unavailable");
  const graph=admitted.artifact,scale=await graph.lengthScaleAsync(control),lines:AxisLine[]=[],unsupported:bigint[]=[];
  if(!(scale>0)||!Number.isFinite(scale))throw Error("Invalid axis unit");
  for(const [i,p] of graph.snapshot.entities.entries()){
   if(i% (control.batchSize!) ===0)await ifcCheckpoint(control,"axis-products",i,graph.snapshot.entities.length);
   if(!ifcIsSubtype(p.name,"IFCPRODUCT")||p.args[6]?.kind!=="reference")continue;
   const shape=graph.lookup(p.args[6].value);if(!shape||shape.name!=="IFCPRODUCTDEFINITIONSHAPE")continue;
   const reps=ifcAggregate(shape.args[2]);
   for(const [ri,rv] of reps.entries()){
    if(ri% (control.batchSize!) ===0)await ifcCheckpoint(control,"axis-representations",ri,reps.length);
    const rep=graph.ref(rv);if(rep.name!=="IFCSHAPEREPRESENTATION"||rep.args[1]?.kind!=="string"||rep.args[1].value!=="Axis"||rep.args[2]?.kind!=="string"||rep.args[2].value!=="Curve3D")continue;
    const context=graph.ref(rep.args[0]),parent=context.name==="IFCGEOMETRICREPRESENTATIONSUBCONTEXT"?graph.ref(context.args[6]):context;
    if(parent.name!=="IFCGEOMETRICREPRESENTATIONCONTEXT")throw Error("Unsupported axis context");
    const world=await graph.placementAsync(p.args[5],control),frame=ifcMultiply(graph.axis(parent.args[4]),world),items=ifcAggregate(rep.args[3]);
    for(const [ii,iv] of items.entries()){
     if(ii% (control.batchSize!) ===0)await ifcCheckpoint(control,"axis-items",ii,items.length);
     const item=graph.ref(iv);if(item.name!=="IFCPOLYLINE"||item.complex?.length||item.args.length!==1){unsupported.push(item.id);continue}
     const refs=ifcAggregate(item.args[0]);if(refs.length!==2){unsupported.push(item.id);continue}
     if((lines.length+1)*6>control.maxValues!)throw Error("Axis value grant exhausted");
     const points:Point[]=[];
     for(const v of refs){const local=await runIfcIoSteps(ifcGeometryVectorSteps(graph,v,"IFCCARTESIANPOINT",3),control,"axis-points");const point=ifcTransform(frame,local).map((n:number)=>n*scale) as Point;if(point.some(n=>!Number.isFinite(n)))throw Error("Nonfinite axis point");points.push(point)}
     if(points[0]!.every((n,i)=>n===points[1]![i]))throw Error("Collapsed axis line");
     lines.push({productId:p.id,representationId:rep.id,itemId:item.id,points:points as [Point,Point]});
    }
   }
  }
  await ifcCheckpoint(control,"axis-complete",lines.length,lines.length);
  return {lines,unsupported};
 });
}
