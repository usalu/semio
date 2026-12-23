/** ✏️ Pure node editing in path-local coordinates. */
import { parsePathGeometrySegment, type PathGeometrySegment } from "../../🟦️.ts";
import { splitCubic, arcGeometry, arcPoint, inverse, type Point, type Matrix } from "../🟦️.ts";
import { editNode } from "./🎛️node/🟦️.ts";
import { cut } from "../🪡️contours/🟦️.ts";

export type PathPoint = "anchor" | "control1" | "control2";
export interface PathPointRef { readonly index: number; readonly point: PathPoint; }
export type PathEdit =
  | { kind: "node"; index: number; mode: "corner"|"smooth"|"symmetric" }
  | { kind: "nodes"; indices: readonly number[]; mode: "corner"|"smooth"|"symmetric" }
  | { kind: "deletePoints"; points: readonly PathPointRef[] }
  | { kind: "translate"; points: readonly PathPointRef[]; delta: [number,number] }
  | { kind: "position"; index: number; point: PathPoint; to: [number,number] }
  | { kind: "coordinate"; index: number; point: PathPoint; axis: "x" | "y"; value: number }
  | { kind: "split"; index: number; t: number }
  | { kind: "cut"; index: number; t: number }
  | { kind: "convert"; index: number; target: "line" | "cubic" }
  | { kind: "join"; index: number; other: number }
  | { kind: "delete" | "close" | "open"; index: number }
  | { kind: "reverse" };

/** 🧭 Checks contour boundaries before applying an edit. */
function contours(segments: PathGeometrySegment[]): [number, number][] {
  const ranges: [number, number][] = [];
  let start = -1;
  for (let index = 0; index < segments.length; index++) {
    const item = segments[index]!;
    if (item.kind === "move") {
      if (start >= 0) ranges.push([start, index]);
      start = index;
    } else {
      if (start < 0) throw new Error("drawing.path.contour-start");
      if (item.kind === "close") { ranges.push([start, index + 1]); start = -1; }
    }
  }
  if (start >= 0) ranges.push([start, segments.length]);
  return ranges;
}

/** ✂️ Cuts segment `index` at parameter `t`; one cuts at its end anchor. */
export function cutAt(source: readonly PathGeometrySegment[], index: number, t: number): { kept: PathGeometrySegment[]; extra: PathGeometrySegment[][] } {
  if (!(t > 0 && t <= 1)) throw new Error("drawing.input.cut-position");
  return cut(t === 1 ? source : editPath(source, { kind: "split", index, t }), [index]);
}

/** 🪢 Returns a replacement vector; the source remains untouched on failure. */
export function editPath(source: readonly PathGeometrySegment[], operation: PathEdit): PathGeometrySegment[] {
  const segments = source.map(item => parsePathGeometrySegment(item));
  const ranges = contours(segments);
  if(operation.kind==="node")return editNode(segments,operation.index,operation.mode);
  if(operation.kind==="cut") { const {kept,extra}=cutAt(segments,operation.index,operation.t); return [...kept,...extra.flat()]; }
  if(operation.kind==="nodes") {
    if (operation.indices.length > 4096) throw new Error("drawing.selection.point-selection-exceeds-editing-capacity");
    return [...new Set(operation.indices)].sort((a, b) => b - a).reduce((current, index) => editNode(current, index, operation.mode), segments);
  }
  if(operation.kind==="translate") return translatePathPoints(segments,operation.points,operation.delta);
  if (operation.kind === "deletePoints") {
    if (operation.points.length === 0) return segments;
    if (operation.points.length > 4096) throw new Error("drawing.selection.point-selection-exceeds-editing-capacity");
    const removed = new Set<number>();
    for (const {index,point} of operation.points) {
      if (!Number.isSafeInteger(index) || index<0) throw new Error("drawing.path.missing-path-node");
      const segment = segments[index];
      if (!segment || segment.kind === "close") throw new Error("drawing.path.missing-path-node");
      if (point === "anchor") {removed.add(index);continue;}
      const original = source[index]!;
      if (original.kind === "quad" && point === "control1") {segments[index]={kind:"line",to:[...original.to]};continue;}
      if (segment.kind !== "cubic" || (point !== "control1" && point !== "control2")) throw new Error("drawing.path.handle-none");
      const previous = segments[index-1];
      if (!previous || previous.kind === "close") throw new Error("drawing.path.missing-previous-anchor");
      if (point === "control1") segment.ctrl1=[...previous.to];
      else segment.ctrl2=[...segment.to];
    }
    const output:PathGeometrySegment[]=[];
    for (const [start,end] of ranges) {
      const closed=segments[end-1]!.kind==="close";
      let kept=0;
      for (let index=start;index<end-(closed?1:0);index++) {
        if (removed.has(index)) continue;
        const segment=segments[index]!;
        if (segment.kind==="close") throw new Error("drawing.path.invalid-contour");
        output.push(kept++===0?{kind:"move",to:[...segment.to]}:segment);
      }
      if (closed && kept>1) output.push({kind:"close"});
    }
    return output;
  }

  if (operation.kind === "join") {
    if (operation.index === operation.other) throw new Error("drawing.path.endpoints-different");
    const range = (index:number):[number,number] => {
      if (!Number.isSafeInteger(index) || index<0) throw new Error("drawing.path.missing-endpoint");
      const found=ranges.find(([start,end])=>(index===start || index===end-1) && segments[end-1]!.kind!=="close");
      if (!found) throw new Error("drawing.path.endpoints-open");
      return found;
    };
    const a=range(operation.index),b=range(operation.other);
    if (a===b) return editPath(segments,{kind:"close",index:operation.index});
    const first=segments.slice(...a),second=segments.slice(...b);
    const joined=operation.index===a[0]?editPath(first,{kind:"reverse"}):first;
    const target=operation.other===b[0]?second:editPath(second,{kind:"reverse"});
    const end=joined.at(-1)!,start=target[0]!;
    if (end.kind==="close" || start.kind!=="move") throw new Error("drawing.path.missing-endpoint");
    if (end.to[0]!==start.to[0] || end.to[1]!==start.to[1]) joined.push({kind:"line",to:[...start.to]});
    for(let index=1;index<target.length;index++) joined.push(target[index]!);
    const output:PathGeometrySegment[]=[];
    for(const [start,end] of ranges) {
      if(start===Math.min(a[0],b[0])) for(const segment of joined) output.push(segment);
      if(start!==a[0] && start!==b[0]) for(let index=start;index<end;index++) output.push(segments[index]!);
    }
    return output;
  }
  if (operation.kind === "reverse") {
    const output: PathGeometrySegment[] = [];
    for (const [start, end] of ranges) {
      const closed = segments[end - 1]!.kind === "close";
      const last = end - (closed ? 2 : 1);
      const endpoint = segments[last]!;
      if (endpoint.kind === "close") throw new Error("drawing.path.missing-endpoint");
      output.push({ kind: "move", to: [...endpoint.to] });
      for (let index = last; index > start; index--) {
        const item = segments[index]!;
        const previous = segments[index - 1]!;
        if (previous.kind === "close" || item.kind === "close" || item.kind === "move") throw new Error("drawing.path.invalid-contour");
        const to: [number, number] = [...previous.to];
        if (item.kind === "cubic") output.push({ kind: "cubic", ctrl1: [...item.ctrl2], ctrl2: [...item.ctrl1], to });
        else if (item.kind === "arc") output.push({ ...item, sweep: !item.sweep, to });
        else output.push({ ...item, to });
      }
      if (closed) output.push({ kind: "close" });
    }
    return output;
  }
  const index = operation.index;
  if (!Number.isSafeInteger(index) || index < 0 || index >= segments.length) throw new Error("drawing.path.missing-path-node");
  const item = segments[index]!;
  const [start, end] = ranges.find(([start, end]) => index >= start && index < end)!;
  if (operation.kind === "convert") {
    const previous = segments[index-1];
    if (!previous || previous.kind === "close" || item.kind === "move" || item.kind === "close") throw new Error("drawing.path.segment-convert");
    const from = previous.to, to = item.to;
    const mix = (a:[number,number],b:[number,number],t:number):[number,number] => [a[0]*(1-t)+b[0]*t,a[1]*(1-t)+b[1]*t];
    let curves:PathGeometrySegment[];
    if (operation.target === "line") curves=[{kind:"line",to}];
    else if (operation.target !== "cubic") throw new Error("Invalid segment type");
    else if (item.kind === "cubic") curves=[item];
    else if (item.kind === "quad") curves=[{kind:"cubic",ctrl1:mix(from,item.ctrl,2/3),ctrl2:mix(to,item.ctrl,2/3),to}];
    else {
      const arc = item.kind === "arc" ? arcGeometry(from,[item.rx,item.ry],item.rotation,item.largeArc,item.sweep,to) : null;
      curves=[];
      if (arc) {
        let ratio=Math.abs(arc.sweep)/(Math.PI/2);
        if (Math.abs(1-ratio)<1e-7) ratio=1;
        const count=Math.max(1,Math.ceil(ratio)),delta=arc.sweep/count,k=4/3*Math.tan(delta/4),sr=Math.sin(arc.rotation),cr=Math.cos(arc.rotation);
        const map=(x:number,y:number):[number,number]=>[arc.center[0]+x*arc.radii[0]*cr-y*arc.radii[1]*sr,arc.center[1]+x*arc.radii[0]*sr+y*arc.radii[1]*cr];
        let angle=arc.start;
        for(let part=0;part<count;part++) {
          const end=angle+delta,c1=Math.cos(angle),s1=Math.sin(angle),c2=Math.cos(end),s2=Math.sin(end);
          curves.push({kind:"cubic",ctrl1:map(c1-s1*k,s1+c1*k),ctrl2:map(c2+s2*k,s2-c2*k),to:part===count-1?to:map(c2,s2)});
          angle=end;
        }
      } else curves.push({kind:"cubic",ctrl1:mix(from,to,1/3),ctrl2:mix(from,to,2/3),to});
    }
    segments.splice(index,1,...curves);
  } else if (operation.kind === "open" || operation.kind === "close") {
    const closed = segments[end - 1]!.kind === "close";
    if (operation.kind === "open" && closed) segments.splice(end - 1, 1);
    if (operation.kind === "close" && !closed) {
      if (end - start < 2) throw new Error("drawing.path.contour-short");
      segments.splice(end, 0, { kind: "close" });
    }
  } else if (operation.kind === "delete") {
    if (item.kind === "close") throw new Error("drawing.path.anchor-delete");
    if (item.kind === "move") {
      const next = segments[index + 1];
      if (!next || next.kind === "move" || next.kind === "close") segments.splice(start, end - start);
      else { segments[index + 1] = { kind: "move", to: [...next.to] }; segments.splice(index, 1); }
    } else segments.splice(index, 1);
    if(end-start===3 && source[end-1]?.kind==="close")segments.splice(start+1,1);
  } else if (operation.kind === "coordinate" || operation.kind === "position") {
    if(operation.kind==="coordinate" && !["x","y"].includes(operation.axis))throw new Error("drawing.input.invalid-coordinate");
    let to=dragPathPoint(item,operation.point,[1,0,0,1,0,0],[0,0],[0,0],false);
    if(!to)throw new Error("drawing.path.handle-none");
    if(operation.kind==="position")to=operation.to;
    else to[operation.axis==="x"?0:1]=operation.value;
    const [segment,next]=patchPathPoint(item,segments[index+1],operation.point,to);
    segments[index]=segment;
    if(next)segments[index+1]=next;
  } else if (operation.kind === "split") {
    if (!(operation.t > 0 && operation.t < 1)) throw new Error("drawing.input.split-position");
    const previous = segments[index - 1];
    if (!previous || previous.kind === "close" || item.kind === "move" || item.kind === "close") throw new Error("drawing.path.segment-split");
    const t = operation.t;
    const mix = (a: [number,number], b: [number,number]): [number,number] => [a[0]*(1-t)+b[0]*t,a[1]*(1-t)+b[1]*t];
    if (item.kind === "line") segments.splice(index, 1, { kind: "line", to: mix(previous.to, item.to) }, item);
    else if (item.kind === "quad") {
      const a = mix(previous.to, item.ctrl), b = mix(item.ctrl, item.to);
      segments.splice(index, 1, { kind: "quad", ctrl: a, to: mix(a,b) }, { kind: "quad", ctrl: b, to: item.to });
    } else if (item.kind === "cubic") {
      const halves = splitCubic([previous.to,item.ctrl1,item.ctrl2,item.to],t);
      if (!halves) throw new Error("drawing.path.invalid-split-geometry");
      segments.splice(index, 1, ...halves.map(points => ({ kind: "cubic" as const, ctrl1: points[1], ctrl2: points[2], to: points[3] })));
    } else {
      if (item.rx === 0 || item.ry === 0 || (previous.to[0]===item.to[0] && previous.to[1]===item.to[1])) {
        segments.splice(index, 1, { kind: "line", to: mix(previous.to,item.to) }, { kind: "line", to: item.to });
      } else {
        const arc = arcGeometry(previous.to,[item.rx,item.ry],item.rotation,item.largeArc,item.sweep,item.to);
        if (!arc) throw new Error("drawing.path.invalid-arc-geometry");
        const center = arcPoint(arc,t);
        segments.splice(index, 1, { ...item, rx: arc.radii[0], ry: arc.radii[1], largeArc: Math.abs(arc.sweep*t)>Math.PI, to: center }, { ...item, rx: arc.radii[0], ry: arc.radii[1], largeArc: Math.abs(arc.sweep*(1-t))>Math.PI });
      }
    }
  } else throw new Error("drawing.operation.unknown-path-operation");
  return segments.map(item => parsePathGeometrySegment(item));
}

/** 🖱️ Resolves a world-space drag to an absolute path-local point without changing press offset. */
export function dragPathPoint(segment: PathGeometrySegment,point: PathPoint,matrix: Matrix,start: Point,end: Point,constrained: boolean): Point|null {
  const local=point==="anchor"?segment.kind!=="close"?segment.to:null:point==="control1"?segment.kind==="cubic"?segment.ctrl1:segment.kind==="quad"?segment.ctrl:null:point==="control2" && segment.kind==="cubic"?segment.ctrl2:null;
  if(!local || ![...matrix,...start,...end,...local].every(Number.isFinite))return null;
  const inverted=inverse([matrix[0],matrix[1],matrix[2],matrix[3],0,0]);
  if(!inverted)return null;
  let dx=end[0]-start[0],dy=end[1]-start[1];
  if(constrained){if(Math.abs(dx)>=Math.abs(dy))dy=0;else dx=0;}
  const result:Point=[local[0]+inverted[0]*dx+inverted[2]*dy,local[1]+inverted[1]*dx+inverted[3]*dy];
  return result.every(Number.isFinite)?result:null;
}

/** 🩹 Copies only a positioned node and, when needed, its outgoing tangent segment. */
export function patchPathPoint(segment:PathGeometrySegment,next:PathGeometrySegment|undefined,point:PathPoint,to:Point):[PathGeometrySegment,PathGeometrySegment?] {
  if(to.length!==2 || !to.every(Number.isFinite))throw new Error("drawing.input.invalid-coordinate");
  const output=parsePathGeometrySegment(segment);
  let following:PathGeometrySegment|undefined;
  if(point==="anchor") {
    if(output.kind==="close")throw new Error("drawing.path.select-an-anchor");
    const delta:Point=[to[0]-output.to[0],to[1]-output.to[1]];
    const translate=(value:Point):Point=>[value[0]+delta[0],value[1]+delta[1]];
    output.to=[...to];
    if(output.kind==="quad")output.ctrl=translate(output.ctrl);
    if(output.kind==="cubic")output.ctrl2=translate(output.ctrl2);
    if(next?.kind==="quad")following={...next,ctrl:translate(next.ctrl)};
    if(next?.kind==="cubic")following={...next,ctrl1:translate(next.ctrl1)};
  } else if(output.kind==="cubic" && point==="control1")output.ctrl1=[...to];
  else if(output.kind==="cubic" && point==="control2")output.ctrl2=[...to];
  else if(output.kind==="quad" && point==="control1")output.ctrl=[...to];
  else throw new Error("drawing.path.handle-none");
  return [parsePathGeometrySegment(output),following?parsePathGeometrySegment(following):undefined];
}

/** 🎯 Returns the nearest anchor or control in world coordinates; anchors win coincident ties. */
export function pathPointHit(segment:PathGeometrySegment,matrix:Matrix,world:Point,tolerance:number):{point:PathPoint;distance:number}|null {
  if(tolerance<0 || ![...matrix,...world,tolerance].every(Number.isFinite))return null;
  let nearest:{point:PathPoint;distance:number}|null=null;
  for(const point of ["anchor","control1","control2"] as const) {
    const local=dragPathPoint(segment,point,[1,0,0,1,0,0],[0,0],[0,0],false);
    if(!local)continue;
    const [a,b,c,d,e,f]=matrix,distance=Math.hypot(a*local[0]+c*local[1]+e-world[0],b*local[0]+d*local[1]+f-world[1]);
    if(distance<=tolerance && (!nearest || distance<nearest.distance))nearest={point,distance};
  }
  return nearest;
}

/** ↔️ Moves the union of selected coordinates and attached tangents exactly once. */
function translatePathPoints(segments:PathGeometrySegment[],points:readonly PathPointRef[],delta:Point):PathGeometrySegment[] {
  if(points.length===0)throw new Error("drawing.path.select-at-least-one-path-point");
  if(delta.length!==2 || !delta.every(Number.isFinite))throw new Error("drawing.transform.invalid-translation");
  const masks=new Uint8Array(segments.length);
  for(const target of points) {
    if(!Number.isSafeInteger(target.index) || target.index<0)throw new Error("drawing.path.missing-path-node");
    const segment=segments[target.index];
    if(!segment)throw new Error("drawing.path.missing-path-node");
    if(segment.kind==="close")throw new Error("drawing.path.select-a-path-point");
    const bit=target.point==="anchor"?1:target.point==="control1" && (segment.kind==="quad" || segment.kind==="cubic")?2:target.point==="control2" && segment.kind==="cubic"?4:0;
    if(!bit)throw new Error("drawing.path.handle-none");
    masks[target.index]!|=bit;
    if(target.point==="anchor") {
      masks[target.index]!|=segment.kind==="quad"?2:segment.kind==="cubic"?4:0;
      const next=segments[target.index+1];
      if(next?.kind==="quad" || next?.kind==="cubic")masks[target.index+1]!|=2;
    }
  }
  return segments.map((segment,index)=>{
    const shift=(point:Point,bit:number):Point=>masks[index]!&bit?[point[0]+delta[0],point[1]+delta[1]]:point;
    if(segment.kind!=="close")segment.to=shift(segment.to,1);
    if(segment.kind==="quad")segment.ctrl=shift(segment.ctrl,2);
    if(segment.kind==="cubic") {segment.ctrl1=shift(segment.ctrl1,2);segment.ctrl2=shift(segment.ctrl2,4);}
    return parsePathGeometrySegment(segment);
  });
}

/** 🌍️ Translate selected coordinates in document axes without applying the affine origin. */
export function translateWorldPathPoints(source:readonly PathGeometrySegment[],points:readonly PathPointRef[],matrix:Matrix,delta:Point):PathGeometrySegment[] {
  const basis=inverse([matrix[0],matrix[1],matrix[2],matrix[3],0,0]);
  if(!basis || !matrix.every(Number.isFinite) || !delta.every(Number.isFinite))throw new Error("Cannot move points through a singular or nonfinite transform");
  return editPath(source,{kind:"translate",points,delta:[basis[0]*delta[0]+basis[2]*delta[1],basis[1]*delta[0]+basis[3]*delta[1]]});
}
