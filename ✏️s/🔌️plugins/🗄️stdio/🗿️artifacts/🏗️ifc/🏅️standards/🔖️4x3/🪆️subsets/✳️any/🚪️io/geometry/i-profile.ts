/** 🏗️ Bounded symmetric I-profile extrusion with explicit sampled internal fillets. */
import type {IfcEntity,IfcValue} from "../../🧬️schema/📸️snapshot/🟦️.ts";
import {ifcNumber} from "../step.ts";
import {IfcStepError,type IfcIoSteps} from "../control.ts";
import {ifcIdentity,ifcTransform,ifcMultiply,ifcAggregate,ifcNormalizeDirection,type IfcGeometryGraph,type IfcMatrix,type IfcTriangleMesh} from "../geometry.ts";
import {ifcGeometryEntity as exact,ifcGeometryFieldSteps as field} from "./source.ts";
import {ifcCircleSegments,type IfcCurveSampling} from "./control.ts";
import {circleBasisRadius} from "../../../../../../📐️geometry/⭕️circle/🟦️.ts";
import {triangulateRingsSteps,type RingPoint} from "../../../../../../📐️geometry/🕳️rings/🟦️.ts";
/** 📐️ Source dimensions and placements are resolved by their actual declaration owners. */
export function* ifcIProfileExtrusionSteps(graph:IfcGeometryGraph,solid:IfcEntity,world:IfcMatrix,scale:number,policy:IfcCurveSampling,maxValues:number):IfcIoSteps<Pick<IfcTriangleMesh,"positions"|"indices">>{
 exact(solid,["IFCEXTRUDEDAREASOLID"]);const profile=graph.ref(yield* field(graph,solid,"IFCSWEPTAREASOLID","SweptArea"));exact(profile,["IFCISHAPEPROFILEDEF"]);
 const type=yield* field(graph,profile,"IFCPROFILEDEF","ProfileType");if(type.kind!=="enum"||type.value!=="AREA")throw new IfcStepError("geometry.profile","I profile requires AREA");
 const position=(v:IfcValue,name:string):IfcMatrix=>{if(v.kind==="unset")return ifcIdentity();if(graph.ref(v).name!==name)throw new IfcStepError("geometry.placement","Declared sweep placement dimension required");return graph.axis(v);};
 const pf=position(yield* field(graph,profile,"IFCPARAMETERIZEDPROFILEDEF","Position"),"IFCAXIS2PLACEMENT2D"),sf=position(yield* field(graph,solid,"IFCSWEPTAREASOLID","Position"),"IFCAXIS2PLACEMENT3D"),frame=ifcMultiply(world,sf);
 const dims:number[]=[];for(const name of ["OverallWidth","OverallDepth","WebThickness","FlangeThickness"]){dims.push(ifcNumber(yield* field(graph,profile,"IFCISHAPEPROFILEDEF",name)));}const [width,depth,web,flange]=dims as [number,number,number,number];
 const fillet=yield* field(graph,profile,"IFCISHAPEPROFILEDEF","FilletRadius"),edge=yield* field(graph,profile,"IFCISHAPEPROFILEDEF","FlangeEdgeRadius"),slope=yield* field(graph,profile,"IFCISHAPEPROFILEDEF","FlangeSlope"),radius=fillet.kind==="unset"?0:ifcNumber(fillet);
 if(edge.kind!=="unset"||slope.kind!=="unset")throw new IfcStepError("geometry.profile","I profile flange edge radius and slope require an explicit evaluator");
 const dv=yield* field(graph,solid,"IFCEXTRUDEDAREASOLID","ExtrudedDirection"),direction=graph.ref(dv);exact(direction,["IFCDIRECTION"]);if(ifcAggregate(yield* field(graph,direction,"IFCDIRECTION","DirectionRatios")).length!==3)throw new IfcStepError("geometry.direction","Three-dimensional extrusion direction required");const vector=ifcNormalizeDirection(graph.vector(dv)),height=ifcNumber(yield* field(graph,solid,"IFCEXTRUDEDAREASOLID","Depth"));
 if(!Number.isFinite(scale)||scale<=0||[width,depth,web,flange,height].some(x=>!Number.isFinite(x*scale)||x*scale<2**-1022)||!Number.isFinite(radius)||radius<0||web>=width||2*flange>=depth||radius>0&&(radius>=(width-web)/2||radius>=(depth-2*flange)/2)||vector[2]===0||Math.abs(height*vector[2]*scale)<2**-1022)throw new IfcStepError("geometry.profile","Positive finite dimensions and strictly separated fillet tangencies are required");
 let quarter=0;if(radius>0){const basis=ifcMultiply(frame,pf),bound=circleBasisRadius(radius*scale,[basis[0],basis[1],basis[2]],[basis[4],basis[5],basis[6]]);if(bound===undefined)throw new IfcStepError("geometry.range","Representable I-profile fillet basis required");quarter=ifcCircleSegments(bound,{...policy,maxSegments:policy.maxSegments-12})/4;}
 const n=radius?12+4*quarter:12,values=18*n-12;if(!Number.isSafeInteger(values)||values>maxValues||n>policy.maxSegments)throw new IfcStepError("geometry.limit","I profile exceeds the original mesh value or segment grant");
 const points=yield* ifcIProfileRingSteps(width,depth,web,flange,radius,quarter);
 const ring=points.map((_,i)=>i),caps=yield* triangulateRingsSteps(points,[ring]),positions:IfcTriangleMesh["positions"]=[],indices:number[]=[],count=points.length;
 for(let layer=0;layer<2;layer++)for(const p of points){yield;const base=ifcTransform(pf,p),local=base.map((v,k)=>v+layer*height*vector[k]!) as RingPoint,point=ifcTransform(frame,local).map(v=>v*scale) as RingPoint;if(point.some(v=>!Number.isFinite(v)))throw new IfcStepError("geometry.range","I-profile sweep exceeds finite SI coordinates");positions.push(point);}
 const positive=vector[2]>0;for(const [a,b,c] of caps){yield;indices.push(a,positive?c:b,positive?b:c,a+count,(positive?b:c)+count,(positive?c:b)+count);}for(let a=0;a<count;a++){yield;const b=(a+1)%count,faces=positive?[[a,b,b+count],[a,b+count,a+count]]:[[b,a,a+count],[b,a+count,b+count]];for(const f of faces)indices.push(f[0]!,f[1]!,f[2]!);}
 return{positions,indices};
}

/** 🌀 Reuse the same admitted I-profile boundary for extrusion and revolution. */
export function* ifcIProfileRingSteps(width:number,depth:number,web:number,flange:number,radius:number,quarter:number):IfcIoSteps<RingPoint[]>{
 const W=width/2,D=depth/2,u=web/2,points:RingPoint[]=[];const add=(x:number,y:number)=>points.push([x,y,0]);
 const arc=function*(x:number,y:number,start:number):IfcIoSteps<void>{if(!radius){add(x,y);return;}for(let i=0;i<=quarter;i++){yield;const angle=start-i*Math.PI/(2*quarter);add(x+radius*Math.cos(angle),y+radius*Math.sin(angle));}};
 add(-W,-D);add(W,-D);add(W,-D+flange);yield* arc(u+radius,-D+flange+radius,-Math.PI/2);yield* arc(u+radius,D-flange-radius,Math.PI);add(W,D-flange);add(W,D);add(-W,D);add(-W,D-flange);yield* arc(-u-radius,D-flange-radius,Math.PI/2);yield* arc(-u-radius,-D+flange+radius,0);add(-W,-D+flange);
 return points;
}
