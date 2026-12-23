/** 🧪️ Shared decoration vectors, cross-checked against polygon-clipping. */
import {expect,test} from "bun:test";
import polygonClipping from "polygon-clipping";
import rows from "../🧫️fixtures/🔣️.json";
import {arrowhead,decoratedOutline,DocumentDecorationJob,type DecoratedStroke} from "../../🟦️.ts";
import {ScenePlanBuildJob,type ScenePlanNode} from "../../../🗺️plan-model/🎟️owned/🟦️.ts";
import {RetainedWorkLedger} from "../../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts";
import type {PathSegment} from "@semio-tech/framework/2d";

type Point=[number,number];
const signed=(ring:Point[])=>ring.reduce((sum,a,at)=>{const b=ring[(at+1)%ring.length]!;return sum+a[0]*b[1]-b[0]*a[1];},0)/2;
const area=(rings:Point[][])=>Math.abs(rings.reduce((sum,ring)=>sum+signed(ring),0));
const painted=(rings:Point[][],[x,y]:Point)=>rings.reduce((winding,ring)=>ring.reduce((winding,a,at)=>{const b=ring[(at+1)%ring.length]!;if((a[1]<=y)===(b[1]<=y))return winding;return x<a[0]+(y-a[1])/(b[1]-a[1])*(b[0]-a[0])?winding+(b[1]>a[1]?1:-1):winding;},winding),0)!==0;

for(const row of rows)test(`decorated stroke: ${row.name}`,()=>{
 const rings=decoratedOutline(row.segments as PathSegment[],[1,0,0,1,0,0],"nonzero",row.stroke as DecoratedStroke);
 if(row.area!==undefined)expect(area(rings)).toBeCloseTo(row.area,6);
 for(const point of row.painted)expect(painted(rings,point as Point)).toBe(true);
 for(const point of row.clear)expect(painted(rings,point as Point)).toBe(false);
});
test("arrowhead union area agrees with polygon-clipping",()=>{
 const line:Point[]=[[0,-5],[100,-5],[100,5],[0,5]];
 for(const kind of ["arrow","triangle","circle","square","bar"] as const){
  const union=polygonClipping.union([line],[arrowhead(kind,[100,0],[1,0],10)]);
  const expected=union.reduce((sum,polygon)=>sum+polygon.reduce((inner,ring,at)=>inner+(at===0?1:-1)*Math.abs(signed(ring.slice(0,-1) as Point[])),0),0);
  const rings=decoratedOutline([{kind:"move",to:[0,0]},{kind:"line",to:[100,0]}],[1,0,0,1,0,0],"nonzero",{width:10,cap:"butt",join:"miter",endArrow:kind});
  expect(area(rings)).toBeCloseTo(expected,6);
 }
});

const ledger=()=>new RetainedWorkLedger({maximumItems:4096,maximumCopyBytes:2**30,maximumCapacityBytes:2**30,maximumReleaseBytes:2**30,maximumDepth:256});
const until=(job:{advance(items:number,work:RetainedWorkLedger):unknown},ready:()=>boolean)=>{for(let turn=0;turn<100000&&!ready();turn++)job.advance(64,ledger());expect(ready()).toBe(true);};
test("a decorated plan node keeps its fill layer and gains one outline fill under the same identity",()=>{
 for(const row of rows){
  const source={sourcePath:[0],lockedAncestors:0,id:"layer",groups:[],transform:[1,0,0,1,0,0],opacity:1,blendMode:"normal",visible:true,content:{kind:"path",segments:row.segments,fillRule:"nonzero",fill:null,stroke:row.stroke}} as unknown as ScenePlanNode;
  const builder=new ScenePlanBuildJob(1e9);builder.appendNode(source);until(builder,()=>builder.waiting());builder.seal();until(builder,()=>builder.resultReady());
  const job=new DocumentDecorationJob(builder.intoRetirement().output!,1e9);until(job,()=>job.progress().done);
  const nodes=job.intoRetirement().output!.borrow().nodes;
  if(!("align"in row.stroke||"startArrow"in row.stroke||"endArrow"in row.stroke)){expect(nodes.length).toBe(1);continue;}
  expect(nodes.length).toBe(2);
  const base=nodes.at(0)!.content,paint=nodes.at(1)!.content;
  expect(nodes.at(1)!.id).toBe("layer");
  expect(base.kind==="path"&&base.stroke).toBeNull();
  if(paint.kind!=="path")throw Error("outline node is not a path");
  const rings:Point[][]=[];for(let at=0;at<paint.segments.length;at++){const segment=paint.segments.at(at)!;if(segment.kind==="move")rings.push([[segment.to[0],segment.to[1]]]);else if(segment.kind==="line")rings.at(-1)!.push([segment.to[0],segment.to[1]]);}
  for(const point of row.painted)expect(painted(rings,point as Point)).toBe(true);
  for(const point of row.clear)expect(painted(rings,point as Point)).toBe(false);
 }
});
