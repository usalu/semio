/** 🧵️ The start-offset handle of a text on a path: the point the offset names and the drag along the sampled baseline. */
import {MAX_TEXT_EXTENT} from "../../../📝️text/📐️typography/🟦️.ts";
import {textPathPoint,type DrawingTextPath,type DrawingTextPathVertex} from "../../../📝️text/🧵️path/🟦️.ts";

/** 📍️ The point the start offset names, held inside the path's ends. */
export function textPathOffsetPoint(line:readonly DrawingTextPathVertex[],path:DrawingTextPath):[number,number]|null{
  const end=line[line.length-1];
  if(end===undefined)return null;
  const at=path.side==="left"?path.startOffset:end[2]-path.startOffset;
  return textPathPoint(line,Math.min(end[2],Math.max(0,at)))?.point??null;
}
/** 🧲️ The arc length of the point of the path nearest to `point`. */
export function textPathNearestArc(line:readonly DrawingTextPathVertex[],[x,y]:readonly[number,number]):number|null{
  let best:number|null=null,distance=Infinity;
  for(let index=1;index<line.length;index++){
    const from=line[index-1]!,to=line[index]!;
    if(!(to[2]>from[2]))continue;
    const dx=to[0]-from[0],dy=to[1]-from[1],t=Math.min(1,Math.max(0,((x-from[0])*dx+(y-from[1])*dy)/(dx*dx+dy*dy))),next=Math.hypot(x-from[0]-dx*t,y-from[1]-dy*t);
    if(next<distance){distance=next;best=from[2]+(to[2]-from[2])*t;}
  }
  return best;
}
/** ↔️ The reference of a text after its offset handle is dragged from `start` to `cursor`, both in the text's coordinates. */
export function textPathDrag(line:readonly DrawingTextPathVertex[],path:DrawingTextPath,start:readonly[number,number],cursor:readonly[number,number]):DrawingTextPath|null{
  const from=textPathNearestArc(line,start),to=textPathNearestArc(line,cursor);
  if(from===null||to===null)return null;
  const travel=path.side==="left"?to-from:from-to;
  return{...path,startOffset:Math.min(MAX_TEXT_EXTENT,Math.max(-MAX_TEXT_EXTENT,path.startOffset+travel))};
}
