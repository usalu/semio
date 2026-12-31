/** 🎚️ A masked lasso encloses the visible cells of the prepared contour arrangement. */
import {candidateEdges,type MaskedCrossingPaint} from "../🎚️masked-crossing/🟦️.ts";
import {sideWinding} from "../🪢️lasso/🟦️.ts";

type Point=readonly[number,number];
type Edge=readonly[Point,Point];
type Sides=readonly[boolean,boolean];

function cut([from,to]:Edge,[a,b]:Edge,cuts:number[]):void{
 const dx=to[0]-from[0],dy=to[1]-from[1],ex=b[0]-a[0],ey=b[1]-a[1],ox=a[0]-from[0],oy=a[1]-from[1],denominator=dx*ey-dy*ex,length=Math.hypot(dx,dy);
 if(!length)return;
 if(Math.abs(denominator)>Number.EPSILON*16*length*Math.hypot(ex,ey)){const t=(ox*ey-oy*ex)/denominator,u=(ox*dy-oy*dx)/denominator;if(t>0&&t<1&&u>=0&&u<=1)cuts.push(t);}
 else if(Math.abs(ox*dy-oy*dx)<=Number.EPSILON*8*Math.max(1,Math.abs(a[0]),Math.abs(a[1]),Math.abs(from[0]),Math.abs(from[1]))*length){for(const p of [a,b]){const t=Math.abs(dx)>=Math.abs(dy)?(p[0]-from[0])/dx:(p[1]-from[1])/dy;if(t>0&&t<1)cuts.push(t);}}
}

function* sorted(values:number[]):Generator<void,number[],void>{
 let from=values,to=new Array<number>(values.length);
 for(let width=1;width<from.length;width*=2){
  for(let start=0;start<from.length;start+=width*2){
   let left=start,right=Math.min(start+width,from.length),end=Math.min(start+2*width,from.length),out=start;
   const middle=right;
   while(left<middle||right<end){to[out++]=right>=end||(left<middle&&from[left]!<=from[right]!)?from[left++]!:from[right++]!;yield;}
  }
  [from,to]=[to,from];
 }
 return from;
}

function* winding(contours:readonly (readonly Point[])[],point:Point,normal:Point):Generator<void,readonly[number,number],void>{
 const result:[number,number]=[0,0];
 for(const contour of contours)for(let at=0;at<contour.length;at++){const a=contour[at]!,b=contour[(at+1)%contour.length]!;result[0]+=sideWinding(point,normal,-1,a,b);result[1]+=sideWinding(point,normal,1,a,b);yield;}
 return result;
}

function* covers(node:MaskedCrossingPaint,point:Point,normal:Point,flatness:number,memo:Map<MaskedCrossingPaint,Sides>):Generator<void,Sides,void>{
 yield;
 const known=memo.get(node);if(known)return known;
 const paint=node.geometry.paint;
 if(paint.kind==="empty"){const empty=[false,false] as const;memo.set(node,empty);return empty;}
 if(paint.kind==="path"&&paint.regions.flatness!==flatness)throw new RangeError("Prepared scene cache precision changed");
 const fill=yield* winding(paint.kind==="path"?paint.regions.fill:[paint.corners],point,normal),stroke=paint.kind==="path"?yield* winding(paint.regions.stroke,point,normal):[0,0] as const;
 const sides:[boolean,boolean]=[0,1].map(side=>(paint.kind==="path"&&paint.regions.fillRule==="evenodd"?fill[side]!%2!==0:fill[side]!==0)||stroke[side]!==0) as [boolean,boolean];
 for(const group of node.masks){const allowed:[boolean,boolean]=[false,false];for(const member of group){const part=yield* covers(member,point,normal,flatness,memo);allowed[0] ||=part[0];allowed[1] ||=part[1];}sides[0] &&=allowed[0];sides[1] &&=allowed[1];}
 memo.set(node,sides);return sides;
}

/** 🪢️ Partition every boundary and inspect both infinitesimal sides under work grants. */
export function* maskedLasso(node:MaskedCrossingPaint,polygon:readonly Point[],flatness:number):Generator<void,boolean,void>{
 const edges:Edge[]=[];
 for(const edge of candidateEdges(node,[-Infinity,-Infinity,Infinity,Infinity],new Set())){yield;if(edge)edges.push(edge);}
 for(let at=0;at<polygon.length;at++){edges.push([polygon[at]!,polygon[(at+1)%polygon.length]!]);yield;}
 let visible=false;
 for(const edge of edges){
  const [a,b]=edge;if(a[0]===b[0]&&a[1]===b[1]){yield;continue;}
  const cuts=[0,1];for(const other of edges){cut(edge,other,cuts);yield;}const ordered=yield* sorted(cuts);
  for(let at=0;at+1<ordered.length;at++){
   if(ordered[at]===ordered[at+1]){yield;continue;}
   const t=(ordered[at]!+ordered[at+1]!)/2,point:Point=[a[0]*(1-t)+b[0]*t,a[1]*(1-t)+b[1]*t],normal:Point=[a[1]-b[1],b[0]-a[0]];
   const lasso=yield* winding([polygon],point,normal),painted=yield* covers(node,point,normal,flatness,new Map());
   for(let side=0;side<2;side++)if(painted[side]){visible=true;if(lasso[side]!%2===0)return false;}
   yield;
  }
 }
 return visible;
}
