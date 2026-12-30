/** 🗺️ Exact straight two-point grid axes resolve a bounded IFC grid-placement subset. */
import {ifcPlanarCollinear} from "./planar-collinearity.ts";
import type {IfcEntity,IfcValue} from "../../🧬️schema/📸️snapshot/🟦️.ts";
import {ifcNumber} from "../step.ts";import {IfcStepError,type IfcIoSteps} from "../control.ts";
import {ifcAggregate,type IfcGeometryGraph,type IfcMatrix} from "../geometry.ts";
import {ifcGeometryEntity as exact,ifcGeometryFieldSteps as field} from "./source.ts";
type GridPoint = [number,number];
type StraightGridPolyline = { endpoints:[GridPoint,GridPoint]; direction:GridPoint; length:number };

function gridPolylinePoint(graph:IfcGeometryGraph,value:IfcValue|undefined):GridPoint|undefined {
 const point=value?.kind==="reference"?graph.lookup(value.value):undefined, coordinates=point?.args[0];
 if(point?.name!=="IFCCARTESIANPOINT"||point.complex?.length||point.args.length!==1||
    coordinates?.kind!=="aggregate"||coordinates.value.length!==2)return;
 const [x,y]=coordinates.value;
 if((x?.kind!=="real"&&x?.kind!=="integer")||(y?.kind!=="real"&&y?.kind!=="integer"))return;
 const result:GridPoint=[ifcNumber(x),ifcNumber(y)];
 return result.every(Number.isFinite)?result:undefined;
}

/** 📏 Resolves a strictly collinear, forward IFC grid polyline using its authored endpoints. */
export function* ifcStraightGridPolylineSteps(graph:IfcGeometryGraph,curve:IfcEntity):IfcIoSteps<StraightGridPolyline|undefined>{
 const points=curve.args[0];
 if(curve.name!=="IFCPOLYLINE"||curve.complex?.length||curve.args.length!==1||
    points?.kind!=="aggregate"||points.value.length<2)return;
 const first=gridPolylinePoint(graph,points.value[0]),last=gridPolylinePoint(graph,points.value.at(-1));
 if(!first||!last)return;
 const dx=last[0]-first[0],dy=last[1]-first[1],length=Math.hypot(dx,dy);
 if(!Number.isFinite(length)||length<=0)return;
 const coordinate=Math.abs(dx)>=Math.abs(dy)?0:1;
 const forward=last[coordinate]>first[coordinate],end=last[coordinate];
 let previous=first[coordinate];
 for(let index=1;index<points.value.length-1;index++){
  yield;
  const point=gridPolylinePoint(graph,points.value[index]);
  if(!point)return;
  const at=point[coordinate];
  if((forward?at<=previous||at>=end:at>=previous||at<=end)||!ifcPlanarCollinear(first,point,last))return;
  previous=at;
 }
 return {endpoints:[first,last],direction:[dx/length,dy/length],length};
}

/** 📍️ Only unique same-grid, zero-offset straight intersections carry a verified local frame. */
export function* ifcGridPlacementSteps(graph:IfcGeometryGraph,placement:IfcEntity):IfcIoSteps<{parent:IfcValue;local:IfcMatrix}>{
 const fail=():never=>{throw new IfcStepError("exchange.grid-placement","Unique same-grid straight axes, zero offsets and implicit direction required");};
 exact(placement,["IFCGRIDPLACEMENT"]);const parent=yield* field(graph,placement,"IFCOBJECTPLACEMENT","PlacementRelTo"),location=graph.ref(yield* field(graph,placement,"IFCGRIDPLACEMENT","PlacementLocation")),reference=yield* field(graph,placement,"IFCGRIDPLACEMENT","PlacementRefDirection");
 if(parent.kind!=="reference"||reference.kind!=="unset")return fail();exact(location,["IFCVIRTUALGRIDINTERSECTION"]);
 const axes=ifcAggregate(yield* field(graph,location,"IFCVIRTUALGRIDINTERSECTION","IntersectingAxes")),offsets=ifcAggregate(yield* field(graph,location,"IFCVIRTUALGRIDINTERSECTION","OffsetDistances"));if(axes.length!==2||offsets.length<2||offsets.length>3||offsets.some(value=>ifcNumber(value)!==0))fail();
 const resolved=axes.map(value=>graph.ref(value));if(resolved[0]!.id===resolved[1]!.id)fail();
 const groups:{grid:IfcEntity;group:number}[]=[];for(const axis of resolved){const rows=graph.gridOwnersFor(axis.id),first=rows.next();if(first.done||!rows.next().done)return fail();groups.push(first.value);}if(groups[0]!.grid.id!==groups[1]!.grid.id||groups[0]!.group===groups[1]!.group||groups.some(row=>row.group===2))fail();
 const grid=groups[0]!.grid;exact(grid,["IFCGRID"]);const gridParent=yield* field(graph,grid,"IFCPRODUCT","ObjectPlacement");if(gridParent.kind!=="reference"||gridParent.value!==parent.value)fail();
 for(let i=0;i<2;i++){const name=groups[i]!.group===0?"UAxes":"VAxes",members=ifcAggregate(yield* field(graph,grid,"IFCGRID",name));let matches=0;for(const value of members){yield;if(value.kind==="reference"&&value.value===resolved[i]!.id)matches++;}if(matches!==1)fail();}
 const lines:{p:[number,number];d:[number,number];length:number;sense:number}[]=[];
 for(const axis of resolved){yield;exact(axis,["IFCGRIDAXIS"]);const curve=graph.ref(yield* field(graph,axis,"IFCGRIDAXIS","AxisCurve")),sense=yield* field(graph,axis,"IFCGRIDAXIS","SameSense");if(sense.kind!=="enum"||!["T","F"].includes(sense.value))return fail();const line=yield* ifcStraightGridPolylineSteps(graph,curve);if(!line)return fail();
  lines.push({p:line.endpoints[0],d:line.direction,length:line.length,sense:sense.value==="T"?1:-1});
 }
 const [a,b]=lines as [typeof lines[number],typeof lines[number]],cross=(x:[number,number],y:[number,number])=>x[0]*y[1]-x[1]*y[0],det=cross(a.d,b.d);if(!Number.isFinite(det)||Math.abs(det)<1e-12)fail();const delta:[number,number]=[b.p[0]-a.p[0],b.p[1]-a.p[1]],ta=cross(delta,b.d)/det,tb=cross(delta,a.d)/det;if(!Number.isFinite(ta)||!Number.isFinite(tb)||ta<0||ta>a.length||tb<0||tb>b.length)fail();const origin:[number,number]=[a.p[0]+a.d[0]*ta,a.p[1]+a.d[1]*ta],x=a.d.map(v=>v*a.sense||0) as [number,number];if(origin.some(v=>!Number.isFinite(v)))fail();
 return{parent,local:[x[0],x[1],0,0,-x[1]||0,x[0],0,0,0,0,1,0,origin[0]||0,origin[1]||0,0,1]};
}
