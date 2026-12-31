/** 🎚️ A crossing rectangle searches for points common to a layer and every ancestor matte. */
import {PreparedRegionQueryJob,type PreparedRegionStamp} from "../../../🟦️.ts";
import type {PreparedGeometry} from "../../🟦️.ts";

type Point=readonly[number,number];
type Edge=readonly[Point,Point];
type Bounds=readonly[number,number,number,number];

export type MaskedCrossingPaint={
 readonly entry:number;
 readonly geometry:PreparedGeometry;
 readonly masks:readonly (readonly MaskedCrossingPaint[])[];
};

const contains=(bounds:Bounds,p:Point):boolean=>p[0]>=bounds[0]&&p[0]<=bounds[2]&&p[1]>=bounds[1]&&p[1]<=bounds[3];
const overlaps=(l:Bounds,r:Bounds):boolean=>l[0]<=r[2]&&l[2]>=r[0]&&l[1]<=r[3]&&l[3]>=r[1];
const edgeBounds=([a,b]:Edge):Bounds=>[Math.min(a[0],b[0]),Math.min(a[1],b[1]),Math.max(a[0],b[0]),Math.max(a[1],b[1])];

function intersection([a,b]:Edge,[c,d]:Edge):Point|null{
 const ax=b[0]-a[0],ay=b[1]-a[1],bx=d[0]-c[0],by=d[1]-c[1],cx=c[0]-a[0],cy=c[1]-a[1];
 const determinant=ax*by-ay*bx;
 if(determinant===0)return null;
 const t=(cx*by-cy*bx)/determinant,u=(cx*ay-cy*ax)/determinant;
 return t>=0&&t<=1&&u>=0&&u<=1?[a[0]+t*ax,a[1]+t*ay]:null;
}

function* contourEdges(contour:readonly Point[]):Generator<Edge,void,void>{
 for(let at=0;at<contour.length;at++)yield[contour[at]!,contour[(at+1)%contour.length]!];
}

export function* candidateEdges(node:MaskedCrossingPaint,region:Bounds,seen:Set<MaskedCrossingPaint>):Generator<Edge|null,void,void>{
 yield null;
 if(seen.has(node))return;
 seen.add(node);
 const {bounds,paint}=node.geometry;
 if(!bounds||!overlaps(bounds,region))return;
 if(paint.kind==="image")yield* contourEdges(paint.corners);
 if(paint.kind==="path"){
  for(const contours of [paint.regions.fill,paint.regions.stroke])for(const contour of contours)yield* contourEdges(contour);
 }
 for(const group of node.masks)for(const member of group)yield* candidateEdges(member,region,seen);
}

function* covers(node:MaskedCrossingPaint,point:Point,identity:Omit<PreparedRegionStamp,"entry">,quadContains:(quad:readonly Point[],point:Point,tolerance:number)=>boolean,memo:Map<MaskedCrossingPaint,boolean>):Generator<void,boolean,void>{
 yield;
 const cached=memo.get(node);
 if(cached!==undefined)return cached;
 const {bounds,paint}=node.geometry;
 if(!bounds||!contains(bounds,point)||paint.kind==="empty"){memo.set(node,false);return false;}
 let painted:boolean;
 if(paint.kind==="image")painted=quadContains(paint.corners,point,0);
 else{
  const stamp={...identity,entry:node.entry},query=new PreparedRegionQueryJob(stamp,point,0,identity.flatness);
  while(!query.advance(paint.regions,stamp,1).done)yield;
  painted=query.result(stamp);
 }
 if(!painted){memo.set(node,false);return false;}
 for(const group of node.masks){
  let inside=false;
  for(const member of group)if(yield* covers(member,point,identity,quadContains,memo)){inside=true;break;}
  if(!inside){memo.set(node,false);return false;}
 }
 memo.set(node,true);return true;
}

/** 🔬️ Visits arrangement vertices and yields on each tested contour edge pair. */
function* witnesses(node:MaskedCrossingPaint,region:Bounds):Generator<Point|null,void,void>{
 const [left,top,right,bottom]=region;
 yield [(left+right)/2,(top+bottom)/2];
 const edges:{edge:Edge;bounds:Bounds}[]=[];
 const corners:readonly Point[]=[[left,top],[right,top],[right,bottom],[left,bottom]];
 function* candidates(){yield* contourEdges(corners);yield* candidateEdges(node,region,new Set());}
 for(const edge of candidates()){
  yield null;
  if(!edge)continue;
  const bounds=edgeBounds(edge);
  if(!overlaps(bounds,region))continue;
  if(contains(region,edge[0]))yield edge[0];
  for(const prior of edges){
   yield null;
   if(!overlaps(bounds,prior.bounds))continue;
   const hit=intersection(edge,prior.edge);
   if(hit&&contains(region,hit))yield hit;
  }
  edges.push({edge,bounds});
 }
}

/** 🪟️ Tests masked paint for overlap or complete nonempty enclosure by a rectangle. */
export function* maskedRectangle(node:MaskedCrossingPaint,min:Point,max:Point,clipped:Bounds,crossing:boolean,identity:Omit<PreparedRegionStamp,"entry">,quadContains:(quad:readonly Point[],point:Point,tolerance:number)=>boolean):Generator<void,boolean,void>{
 const rectangle=[min[0],min[1],max[0],max[1]] as const;
 const region=crossing?rectangle:clipped;
 const boundInside=contains(rectangle,[clipped[0],clipped[1]])&&contains(rectangle,[clipped[2],clipped[3]]);
 let visible=false;
 for(const witness of witnesses(node,region)){
  yield;
  if(!witness)continue;
  const inside=crossing||contains(rectangle,witness);
  if(visible&&inside)continue;
  if(yield* covers(node,witness,identity,quadContains,new Map())){
   if(!inside)return false;
   if(crossing||boundInside)return true;
   visible=true;
  }
 }
 return !crossing&&visible;
}
