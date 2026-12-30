/** 🛤️ Evaluates continuous IFC4.3 gradient paths in authored length coordinates. */
import type {IfcEntity,IfcValue} from "../../🧬️schema/📸️snapshot/🟦️.ts";
import {IfcStepError,type IfcIoSteps} from "../control.ts";
import {ifcNumber} from "../step.ts";
import {ifcAggregate,type IfcGeometryGraph} from "../geometry.ts";
import {ifcGeometryEntity as exact} from "./source.ts";
import {planarPose,type PlanarPoint,type PlanarPose,type PlanarPrimitive} from "./alignment-planar-pose.ts";

type Point=[number,number,number];
interface Segment {start:number;stop:number;primitive:PlanarPrimitive;origin:PlanarPoint;heading:PlanarPoint}
interface PlanarPath {segments:Segment[];first:PlanarPose;last:PlanarPose;length:number;curvatureBound:number;minimumForward:number}
export interface IfcGradientPose {origin:Point;tangent:Point;left:Point;up:Point}
export interface IfcGradientPath {length:number;curvatureBound:number;knots:readonly number[];minimumHorizontal:number;at(station:number):IfcGradientPose}

const refuse=(reason:string):never=>{throw new IfcStepError("geometry.sectioned-solid",reason);};

function length(value:IfcValue|undefined):number {
  if(value?.kind!=="typedValue"||value.value.name!=="IFCLENGTHMEASURE"||value.value.items.length!==1)
    return refuse("A length-valued gradient segment measure is required");
  const number=ifcNumber(value.value.items[0]);
  if(!Number.isFinite(number))refuse("A finite gradient segment measure is required");
  return number;
}

function readPlacement(graph:IfcGeometryGraph,value:IfcValue|undefined) {
  exact(graph.ref(value),["IFCAXIS2PLACEMENT2D"]);
  const matrix=graph.axis(value);
  return {origin:[matrix[12],matrix[13]] as PlanarPoint,heading:[matrix[0],matrix[1]] as PlanarPoint};
}

function primitive(graph:IfcGeometryGraph,curve:IfcEntity,start:number,signedLength:number):PlanarPrimitive {
  if(curve.name==="IFCLINE"){
    exact(curve,["IFCLINE"]);
    const point=graph.ref(curve.args[0]),vector=graph.ref(curve.args[1]);
    exact(point,["IFCCARTESIANPOINT"]);
    exact(vector,["IFCVECTOR"]);
    const [x,y,...rest]=ifcAggregate(point.args[0]),direction=graph.ref(vector.args[0]);
    exact(direction,["IFCDIRECTION"]);
    const [dx,dy,...more]=ifcAggregate(direction.args[0]);
    if(ifcNumber(x)!==0||ifcNumber(y)!==0||rest.length||ifcNumber(dx)<=0||ifcNumber(dy)!==0||
       more.length||ifcNumber(vector.args[1])!==1||signedLength<0)
      refuse("A gradient line requires its canonical positive parent axis");
    return {kind:"line"};
  }
  if(curve.name!=="IFCCLOTHOID"&&curve.name!=="IFCCIRCLE")return refuse("The gradient path requires line, clothoid or circular parents");
  exact(curve,[curve.name]);
  const {origin,heading}=readPlacement(graph,curve.args[0]);
  if(origin[0]!==0||origin[1]!==0||heading[0]!==1||heading[1]!==0)
    refuse("A gradient curve parent requires its canonical two-dimensional frame");
  const value=ifcNumber(curve.args[1]);
  if(curve.name==="IFCCIRCLE")return {kind:"circle",radius:value,sense:signedLength<0?-1:1};
  if(start!==0||signedLength<=0)refuse("A gradient clothoid must run forward from the inflection");
  return {kind:"clothoid",constant:value};
}

function pose(segment:Segment,at:number):PlanarPose {
  const result=planarPose(segment.primitive,segment.origin,segment.heading,at-segment.start);
  return result??refuse("A gradient segment could not be evaluated within its represented range");
}

const distance=(a:PlanarPoint,b:PlanarPoint):number=>Math.hypot(a[0]-b[0],a[1]-b[1]);

function* planarPath(graph:IfcGeometryGraph,curve:IfcEntity,precision:number,maximum:number,vertical:boolean,frameRadius:number):IfcIoSteps<PlanarPath> {
  const refs=ifcAggregate(curve.args[0]),self=curve.args[1];
  if(refs.length===0||refs.length>maximum||self?.kind!=="enum"||!["F","U"].includes(self.value))
    refuse("A bounded gradient segment roster without a self-intersection claim is required");
  const segments:Segment[]=[];
  let first:PlanarPose|undefined,last:PlanarPose|undefined,station=0,curvatureBound=0,minimumForward=1;
  for(let i=0;i<refs.length;i++){
    yield;
    const entity=graph.ref(refs[i]);
    exact(entity,["IFCCURVESEGMENT"]);
    const transition=entity.args[0],start=length(entity.args[2]),span=length(entity.args[3]);
    const placed=readPlacement(graph,entity.args[1]),parent=primitive(graph,graph.ref(entity.args[4]),start,span);
    const stop=station+Math.abs(span);
    const previous=segments.at(-1),previousLength=previous?previous.stop-previous.start:0;
    const angular=Math.min(1e-8,precision/Math.max(1,frameRadius,previousLength,Math.abs(span)));
    if(transition?.kind!=="enum"||!Number.isFinite(stop))return refuse("A finite gradient segment transition is required");
    if(span===0){
      if(i!==refs.length-1||!last||transition.value!=="DISCONTINUOUS"||parent.kind!=="line")
        return refuse("A zero-length gradient segment must be its terminal line");
      if(distance(placed.origin,last.position)>precision||distance(placed.heading,last.tangent)>angular)
        refuse("The terminal gradient frame must meet its predecessor");
      break;
    }
    if(stop<=station||!["CONTSAMEGRADIENT","CONTSAMEGRADIENTSAMECURVATURE"].includes(transition.value))
      refuse("Gradient segments require a forward continuous tangent");
    if(vertical&&(parent.kind==="clothoid"||parent.kind==="circle"&&Math.abs(span/parent.radius)>=Math.PI/2))
      refuse("The gradient profile requires monotonic line or short circular segments");
    const segment:Segment={...placed,start:station,stop,primitive:parent};
    const entered=pose(segment,station),end=pose(segment,stop);
    if(last&&(distance(last.position,entered.position)>precision||distance(last.tangent,entered.tangent)>angular))
      refuse("Gradient segment position and tangent must agree at the handoff");
    if(vertical&&(entered.tangent[0]<=0||end.tangent[0]<=0||end.position[0]<=entered.position[0]))
      refuse("The gradient profile requires increasing horizontal distances");
    if(!first)first=entered;
    last=end;
    segments.push(segment);
    station=stop;
    curvatureBound=Math.max(curvatureBound,Math.abs(entered.curvature),Math.abs(end.curvature));
    if(vertical)minimumForward=Math.min(minimumForward,entered.tangent[0],end.tangent[0]);
  }
  if(!first||!last)return refuse("A gradient path requires at least one nonzero segment");
  return {segments,first,last,length:station,curvatureBound,minimumForward};
}

function at(path:PlanarPath,distance:number):PlanarPose {
  if(!Number.isFinite(distance)||distance<0||distance>path.length)return refuse("A gradient station must lie on its declared path");
  let left=0,right=path.segments.length-1;
  while(left<right){
    const center=Math.floor((left+right)/2);
    if(distance<=path.segments[center]!.stop)right=center;
    else left=center+1;
  }
  return pose(path.segments[left]!,distance);
}

function* gradientKnots(plan:PlanarPath,profile:PlanarPath,precision:number):IfcIoSteps<number[]> {
  const horizontal:number[]=[],vertical:number[]=[];
  for(let i=1;i<profile.segments.length;i++){yield;vertical.push(profile.segments[i]!.start);}
  for(let i=1;i<plan.segments.length;i++){
    yield;
    const target=plan.segments[i]!.start;
    let left=0,right=profile.length;
    for(let n=0;n<53;n++){
      yield;
      const middle=left+(right-left)/2;
      if(middle===left||middle===right)break;
      if(at(profile,middle).position[0]<target)left=middle;
      else right=middle;
    }
    const before=Math.abs(at(profile,left).position[0]-target),after=Math.abs(at(profile,right).position[0]-target);
    if(Math.min(before,after)>precision)refuse("A horizontal handoff must be locatable on the native gradient");
    horizontal.push(before<after?left:right);
  }
  const combined:number[]=[];
  let a=0,b=0;
  while(a<horizontal.length||b<vertical.length){
    yield;
    const next=b===vertical.length||a<horizontal.length&&horizontal[a]!<=vertical[b]!?horizontal[a++]!:vertical[b++]!;
    if(next>0&&next<profile.length&&next!==(combined.at(-1)??0))combined.push(next);
  }
  return combined;
}

/** 📍 Native gradient arc distance follows the vertical profile, then evaluates the projected plan. */
export function* gradientPathSteps(graph:IfcGeometryGraph,directrix:IfcEntity,precision:number,maximum:number,frameRadius=0):IfcIoSteps<IfcGradientPath> {
  exact(directrix,["IFCGRADIENTCURVE"]);
  const base=graph.ref(directrix.args[2]);
  exact(base,["IFCCOMPOSITECURVE"]);
  if(directrix.args[3]?.kind!=="unset"||!Number.isFinite(precision)||precision<=0)
    refuse("A bounded gradient path requires the original context precision and implicit endpoint");
  if(ifcAggregate(base.args[0]).length+ifcAggregate(directrix.args[0]).length>maximum)
    refuse("The gradient path exceeds the original curve grant");
  const horizontal=yield* planarPath(graph,base,precision,maximum,false,frameRadius);
  const vertical=yield* planarPath(graph,directrix,precision,maximum,true,frameRadius);
  if(Math.abs(vertical.first.position[0])>precision||Math.abs(vertical.last.position[0]-horizontal.length)>precision)
    refuse("The gradient profile must cover its complete horizontal base");
  const knots=yield* gradientKnots(horizontal,vertical,precision);
  return {
    length:vertical.length,knots,minimumHorizontal:vertical.minimumForward,
    curvatureBound:Math.hypot(horizontal.curvatureBound,vertical.curvatureBound),
    at(station:number):IfcGradientPose {
      const height=at(vertical,station);
      const plan=at(horizontal,Math.max(0,Math.min(horizontal.length,height.position[0])));
      const [x,y]=plan.tangent,[c,s]=height.tangent;
      return {
        origin:[plan.position[0],plan.position[1],height.position[1]],
        tangent:[c*x,c*y,s],
        left:[-y,x,0],
        up:[-s*x,-s*y,c],
      };
    },
  };
}
