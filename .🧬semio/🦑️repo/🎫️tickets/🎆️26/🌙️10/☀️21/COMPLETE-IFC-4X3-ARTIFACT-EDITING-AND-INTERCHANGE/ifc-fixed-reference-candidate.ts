/** 🧭 Sweeps a certified gradient using its authored vertical fixed-reference frame. */
export function* ifcFixedReferenceSteps(graph:IfcGeometryGraph,item:IfcEntity,world:IfcMatrix,scale:number,policy:IfcCurveSampling,limit:number,representation?:IfcEntity):IfcIoSteps<Pick<IfcTriangleMesh,"positions"|"indices">> {
  exact(item,["IFCFIXEDREFERENCESWEPTAREASOLID"]);
  if(!representation) return refuse("A fixed-reference sweep requires its directly represented precision");
  const represented=graph.ref(representation.args[0]);
  const context=represented.name==="IFCGEOMETRICREPRESENTATIONSUBCONTEXT"?graph.ref(represented.args[6]):represented;
  exact(context,["IFCGEOMETRICREPRESENTATIONCONTEXT"]);
  const precision=ifcNumber(yield* field(graph,context,"IFCGEOMETRICREPRESENTATIONCONTEXT","Precision"));
  const fixed=graph.ref(item.args[5]);exact(fixed,["IFCDIRECTION"]);
  const reference=ifcAggregate(fixed.args[0]);
  if(reference.length!==3||ifcNumber(reference[0])!==0||ifcNumber(reference[1])!==0||!(ifcNumber(reference[2])>0))return refuse("Fixed reference must be the positive vertical direction");
  const derived=graph.ref(item.args[0]);exact(derived,["IFCDERIVEDPROFILEDEF"]);
  if(derived.args[0]?.kind!=="enum"||derived.args[0].value!=="AREA")return refuse("A derived closed area profile is required");
  const op=graph.ref(derived.args[3]);exact(op,["IFCCARTESIANTRANSFORMATIONOPERATOR2D"]);
  const axis=graph.ref(op.args[0]);exact(axis,["IFCDIRECTION"]);
  const direction=ifcAggregate(axis.args[0]);
  const origin=cartesian(graph,op.args[2]!,2);
  if(direction.length!==2||ifcNumber(direction[0])!==0||!(ifcNumber(direction[1])<0)||op.args[1]?.kind!=="unset"||op.args[3]?.kind!=="unset"||origin[0]!==0||origin[1]!==0)return refuse("Unsupported derived profile transformation");
  const profile=graph.ref(derived.args[2]);exact(profile,["IFCARBITRARYCLOSEDPROFILEDEF"]);
  const curve=graph.ref(profile.args[2]);
  if(curve.name==="IFCINDEXEDPOLYCURVE"&&curve.args[1]?.kind!=="unset")for(const segment of ifcAggregate(curve.args[1])){yield;if(segment.kind!=="typedValue"||segment.value.name!=="IFCLINEINDEX")return refuse("Fixed-reference profiles require straight edges");}
  const points=yield* profilePoints(graph,profile,world,scale,policy,limit);
  const transformed:RingPoint[]=[];let radius=0;
  for(const [x,y] of points){yield;transformed.push([y,-x,0]);radius=Math.max(radius,Math.hypot(x,y));}
  const directrix=graph.ref(item.args[2]);exact(directrix,["IFCGRADIENTCURVE"]);
  const norm=Math.hypot(world[0],world[1],world[2],world[4],world[5],world[6],world[8],world[9],world[10]),metres=norm*scale;
  if(!(metres>0)||!Number.isFinite(metres))return refuse("A finite represented scale is required");
  const tolerance=Math.max(policy.absoluteChordErrorMetres/metres,policy.relativeChordError*radius);
  if(!(tolerance>0)||!Number.isFinite(tolerance))return refuse("A finite positive sampling tolerance is required");
  const path=yield* gradientPathSteps(graph,directrix,Math.min(precision,tolerance),policy.maxSegments,radius);
  if(!(path.minimumHorizontal>=0.5))return refuse("Fixed reference is insufficiently separated from a tangent");
  const measure=(value:IfcValue|undefined)=>{if(value?.kind!=="typedValue"||value.value.name!=="IFCLENGTHMEASURE"||value.value.items.length!==1)return refuse("Explicit length-valued sweep endpoints are required");return ifcNumber(value.value.items[0]);};
  const first=measure(item.args[3]),last=measure(item.args[4]),span=last-first;
  if(!Number.isFinite(first)||!Number.isFinite(last)||first<0||last>path.length||!(span>0))return refuse("Sweep endpoints must increase within the native gradient");
  const curvature=path.curvatureBound;
  if(!Number.isFinite(radius)||radius*curvature>0.25||span*curvature>Math.PI/3)return refuse("The gradient sweep exceeds its bounded envelope");
  const spacing=curvature===0?span:Math.min(Math.sqrt(4*tolerance/curvature),0.05/curvature);
  const sections:{depth:number;points:RingPoint[]}[]=[{depth:first,points:transformed}];let previous=first;
  for(const endpoint of [...path.knots,last]){
    yield;if(endpoint<=first||endpoint>last)continue;
    const count=Math.ceil((endpoint-previous)/spacing),remaining=sections.length-1+count;
    if(!Number.isSafeInteger(count)||count<=0||remaining>policy.maxSegments||3*points.length*(3*remaining+3)>limit)return refuse("The fixed-reference sweep exceeds its sampling grant");
    for(let i=1;i<=count;i++){yield;sections.push({depth:i===count?endpoint:previous+i/count*(endpoint-previous),points:transformed});}
    previous=endpoint;if(endpoint===last)break;
  }
  const frame=item.args[1]?.kind==="unset"?world:ifcMultiply(world,graph.axis(item.args[1]));
  try{return yield* sectionMesh(sections,limit,depth=>{
    const {origin,left,up}=path.at(depth);
    return ([x,y])=>ifcTransform(frame,[origin[0]+left[0]*(-y)+up[0]*x,origin[1]+left[1]*(-y)+up[1]*x,origin[2]+left[2]*(-y)+up[2]*x]).map(n=>n*scale) as RingPoint;
  });}catch(error){if(error instanceof Error&&error.message==="self-intersecting-polygon")return refuse("The fixed-reference profile must be simple");throw error;}
}
