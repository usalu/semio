import type {Frame} from '../../../../🧬️schema/🟦️.ts';
import {binary64Value} from '@semio-tech/framework/value/ieee754';
export interface FlowRect {x:number;y:number;width:number;height:number}
export interface FlowBounds extends FlowRect {rotation:number}
export interface FlowFrame {pageIndex:number;frameIndex:number;parent:boolean;storyIndex:number;next:number|null;columns:number;gutter:number;bounds:FlowBounds;inset:FlowRect}
/** 📚️ Immutable scalar rows stay with the original paged metadata owner. Length admits all u32 ordinals. */
export interface FlowFrameSource {readonly length:number;get(index:number):FlowFrame|undefined;lineHeight?():number;obstacleCount?(index:number):number;obstacle?(index:number,at:number):FlowObstacle|undefined}
/** 🚧️ The four corners of a frame text flows around, in the unturned layout space of the text frame. */
export type FlowObstacle=readonly (readonly [number,number])[];
export interface WrapPosition {readonly line:number;readonly x:number}
/** 📏️ The narrowest gap beside an obstacle that takes text, in line heights. */
const NARROWEST_GAP=3;
/** ↔️ The horizontal extent of a convex obstacle within the lines from `top` to `bottom`, if it reaches into them. */
function obstacleSpan(quad:FlowObstacle,top:number,bottom:number):[number,number]|undefined{
  const low=top+1e-6,high=bottom-1e-6,xs:number[]=[];
  for(let at=0;at<4;at++){
    const a=quad[at]!,b=quad[(at+1)%4]!;
    if(a[1]>low&&a[1]<high)xs.push(a[0]);
    for(const edge of [low,high])if((a[1]-edge)*(b[1]-edge)<0)xs.push(a[0]+(b[0]-a[0])*(edge-a[1])/(b[1]-a[1]));
  }
  const from=Math.min(...xs),to=Math.max(...xs);
  return from<to?[from,to]:undefined;
}
/** 🧩️ The next rectangle of `column` free of obstacles at or after `from`, in reading order; lines nothing reaches into are joined. */
export function wrapSlot(column:FlowRect,line:number,count:number,obstacle:(at:number)=>FlowObstacle|undefined,from:WrapPosition={line:0,x:0}):{rect:FlowRect;after:WrapPosition}|undefined{
  const lines=Math.floor(column.height/line+1e-9),left=column.x,right=column.x+column.width;
  const span=(row:number,at:number)=>{const quad=obstacle(at),found=quad&&obstacleSpan(quad,column.y+row*line,column.y+(row+1)*line);return found&&found[1]>left&&found[0]<right?found:undefined;};
  const spans=(row:number)=>Array.from({length:count},(_,at)=>span(row,at)).filter((found):found is [number,number]=>found!==undefined);
  let position=from;
  while(position.line<lines){
    const row=position.line,y=column.y+row*line,taken=spans(row);
    if(!taken.length){
      let end=row+1;
      while(end<lines&&!spans(end).length)end++;
      return{rect:{x:left,y,width:column.width,height:(end-row)*line},after:{line:end,x:left}};
    }
    let start=Math.max(position.x,left);
    while(start<right){
      const blocked=taken.filter(([a,b])=>a<=start&&b>start).map(([,b])=>b);
      if(blocked.length){start=Math.max(...blocked);continue;}
      const end=Math.min(right,...taken.filter(([a])=>a>start).map(([a])=>a));
      if(end-start>=line*NARROWEST_GAP)return{rect:{x:start,y,width:end-start,height:line},after:{line:row,x:end}};
      start=end;
    }
    position={line:row+1,x:left};
  }
  return undefined;
}
/** 🧭️ The corners of `obstacle` as the text frame `text` sees them: its turned outline, or for a box wrap the upright box around it, both turned back into the text frame's own space. */
export function obstacleQuad(obstacle:FlowBounds,contour:boolean,text:FlowBounds):FlowObstacle{
  const turn=([x,y]:readonly[number,number],cx:number,cy:number,angle:number):[number,number]=>{const sin=Math.sin(angle),cos=Math.cos(angle);return[cx+(x-cx)*cos-(y-cy)*sin,cy+(x-cx)*sin+(y-cy)*cos];};
  const b=obstacle,corners:[number,number][]=[[b.x,b.y],[b.x+b.width,b.y],[b.x+b.width,b.y+b.height],[b.x,b.y+b.height]];
  let quad=corners.map(point=>turn(point,b.x+b.width*0.5,b.y+b.height*0.5,b.rotation));
  if(!contour){const xs=quad.map(([x])=>x),ys=quad.map(([,y])=>y),left=Math.min(...xs),right=Math.max(...xs),top=Math.min(...ys),bottom=Math.max(...ys);quad=[[left,top],[right,top],[right,bottom],[left,bottom]];}
  return quad.map(point=>turn(point,text.x+text.width*0.5,text.y+text.height*0.5,-text.rotation));
}
export interface FlowRegion {readonly frame:number;readonly pageIndex:number;readonly frameIndex:number;readonly parent:boolean;readonly storyIndex:number;readonly column:number;readonly start:number;readonly end:number;readonly rect:Readonly<FlowRect>;readonly rotation:number;readonly center:readonly[number,number]}
export type FlowStep={kind:'progress'|'done'|'overset'|'cancelled'}|{kind:'region';region:FlowRegion};
export type FlowFrameContext=Pick<FlowFrame,'pageIndex'|'frameIndex'|'parent'|'storyIndex'|'next'|'gutter'>;
const index=(value:number)=>Number.isInteger(value)&&value>=0&&value<=0xffffffff;
const boundary=(text:Uint8Array,at:number)=>index(at)&&at<=text.length&&(at===text.length||at===0||(text[at]!&0xc0)!==0x80);
function validate(frame:FlowFrame):void{
  if(![frame.pageIndex,frame.frameIndex,frame.storyIndex].every(index)||frame.next!==null&&!index(frame.next)||!index(frame.columns)||frame.columns===0||typeof frame.parent!=='boolean'||![frame.gutter,frame.bounds.x,frame.bounds.y,frame.bounds.width,frame.bounds.height,frame.bounds.rotation,frame.inset.x,frame.inset.y,frame.inset.width,frame.inset.height].every(Number.isFinite)||Math.min(frame.gutter,frame.bounds.width,frame.bounds.height,frame.inset.width,frame.inset.height)<0)throw Error('layout.flow.frame');
}
/** 🧭️ Projects one resolved canonical text frame after its stable story and thread addresses are admitted. */
export function flowFrameFromModel(frame:Frame,context:FlowFrameContext):FlowFrame{
  if(frame.kind!=='text')throw Error('layout.flow.text-frame');
  const b=frame.bounds,i=frame.inset,value:FlowFrame={...context,columns:frame.columns,bounds:{x:binary64Value(b.x),y:binary64Value(b.y),width:binary64Value(b.w),height:binary64Value(b.h),rotation:binary64Value(b.rotation)},inset:{x:binary64Value(i.x),y:binary64Value(i.y),width:binary64Value(i.w),height:binary64Value(i.h)}};
  validate(value);return value;
}
/** 🧵️ Constant-space feedback cursor over immutable resolved frames and an admitted immutable UTF-8 source. */
export class TextFlowCursor {
  private frame:number;private column=0;private columns=0;private nextFrame:number|null=null;private start:number;private entered=false;private visits=0;private story:number|null=null;
  private source:Uint8Array|null=null;private pending:FlowRegion|null=null;private terminal:'done'|'overset'|'cancelled'|null=null;
  private wrap:WrapPosition={line:0,x:0};private wrapped:WrapPosition|null=null;
  constructor(head:number,start=0){if(!index(head)||!index(start))throw Error('layout.flow.address');this.frame=head;this.start=start;}
  private finish(kind:'done'|'overset'|'cancelled'):FlowStep{this.terminal=kind;this.source=null;this.pending=null;return{kind};}
  private next(next:number|null):FlowStep{
    this.column=0;this.wrap={line:0,x:0};this.entered=false;
    if(next===null)return this.finish('overset');
    this.frame=next;return{kind:'progress'};
  }
  advance(frames:readonly FlowFrame[],text:Uint8Array,grant:number):FlowStep{
    return this.advanceSource({length:frames.length,get:index=>frames[index]},text,grant);
  }
  advanceSource(frames:FlowFrameSource,text:Uint8Array,grant:number):FlowStep{
    if(this.terminal)return{kind:this.terminal};
    if(!index(grant))throw Error('layout.flow.grant');if(grant===0)return{kind:'progress'};
    if(this.source!==null&&this.source!==text)throw Error('layout.flow.stale-source');
    if(!boundary(text,this.start))throw Error('layout.flow.source-boundary');
    if(this.start===text.length)return this.finish('done');
    this.source=text;if(this.pending)return{kind:'region',region:this.pending};
    if(!Number.isInteger(frames.length)||frames.length<0||frames.length>0x100000000)throw Error('layout.flow.source-length');
    const frame=frames.get(this.frame);if(!frame)throw Error('layout.flow.frame-missing');validate(frame);this.columns=frame.columns;this.nextFrame=frame.next;
    if(!this.entered){if(this.visits>=frames.length)throw Error('layout.flow.cycle');if(this.story!==null&&this.story!==frame.storyIndex)throw Error('layout.flow.story');this.story=frame.storyIndex;this.visits++;this.entered=true;}
    const left=Math.max(0,frame.inset.x),top=Math.max(0,frame.inset.y),right=Math.min(frame.bounds.width,frame.inset.x+frame.inset.width),bottom=Math.min(frame.bounds.height,frame.inset.y+frame.inset.height);
    const width=(right-left-frame.gutter*(frame.columns-1))/frame.columns,height=bottom-top;
    if(!Number.isFinite(width)||!Number.isFinite(height))throw Error('layout.flow.geometry');
    if(width<=0||height<=0)return this.next(frame.next);
    let rect:FlowRect={x:frame.bounds.x+left+this.column*(width+frame.gutter),y:frame.bounds.y+top,width,height},center:[number,number]=[frame.bounds.x+frame.bounds.width*0.5,frame.bounds.y+frame.bounds.height*0.5];
    if(![rect.x,rect.y,...center].every(Number.isFinite))throw Error('layout.flow.geometry');
    const count=frames.obstacleCount?.(this.frame)??0,line=frames.lineHeight?.()??0,obstacle=(at:number)=>frames.obstacle?.(this.frame,at);
    const column=rect,reaches=line>0&&Array.from({length:count},(_,at)=>obstacle(at)).some(quad=>{const span=quad&&obstacleSpan(quad,column.y,column.y+column.height);return span!==undefined&&span[1]>column.x&&span[0]<column.x+column.width;});
    this.wrapped=null;
    if(reaches){
      const slot=wrapSlot(column,line,count,obstacle,this.wrap);
      if(!slot){this.columnDone();return{kind:this.terminal??'progress'};}
      rect=slot.rect;this.wrapped=slot.after;
    }
    this.pending=Object.freeze({frame:this.frame,pageIndex:frame.pageIndex,frameIndex:frame.frameIndex,parent:frame.parent,storyIndex:frame.storyIndex,column:this.column,start:this.start,end:text.length,rect:Object.freeze(rect),rotation:frame.bounds.rotation,center:Object.freeze(center)});
    return{kind:'region',region:this.pending};
  }
  accept(text:Uint8Array,end:number):void{
    if(!this.pending||this.source!==text||!boundary(text,end)||end<this.pending.start||end>this.pending.end)throw Error('layout.flow.feedback');
    const region=this.pending;this.pending=null;this.start=end;
    if(end===text.length){this.finish('done');return;}
    if(this.wrapped){this.wrap=this.wrapped;this.wrapped=null;}else this.columnDone();
  }
  private columnDone():void{this.column+=1;this.wrap={line:0,x:0};if(this.column>=this.columns)this.next(this.nextFrame);}
  cancel():void{if(!this.terminal)this.finish('cancelled');}
  terminalIsEmpty():boolean{return this.terminal!==null&&this.source===null&&this.pending===null;}
}
