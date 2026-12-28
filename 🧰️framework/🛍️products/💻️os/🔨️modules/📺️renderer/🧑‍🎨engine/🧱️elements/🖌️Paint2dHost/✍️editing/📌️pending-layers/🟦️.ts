/** 📌️ The strokes a surface has sent but no published picture holds yet, drawn into the pixels of their layer: one buffer a
 * layer or mask, the published picture plus those strokes by the laws the edit itself runs, composited through the document
 * so that layers above, blend modes, clipping and erasing are what the picture will be. A stroke leaves the buffer in the
 * same step in which the picture that holds it replaces the base, so no frame shows it twice or not at all. */
import {applyStroke,type PixelAlphaBrush,type PixelBrush,type PixelPoint,type PixelRect} from "../../../../../../../../../🔨️modules/🔲️pixels/✍️editing/🟦️.ts";
import {applyEffect,LiveRetouch,type Effect,type Retouch} from "../../../../../../../../../🔨️modules/🔲️pixels/🎛️adjust/🟦️.ts";
import {RegionPreview,type Image} from "../🖌️live-stroke/🗺️regions/🟦️.ts";

export type Target="pixels"|"mask";

/** 🖌️ One finished stroke as the edit will apply it; retouch points are in sixteenths of a pixel. */
export type PendingPaint=
  | {readonly kind:"stroke";readonly points:readonly PixelPoint[];readonly brush:PixelBrush|PixelAlphaBrush;readonly selection?:Uint8Array}
  | {readonly kind:"retouch";readonly retouch:Retouch;readonly settings:{readonly size:number;readonly hardness:number;readonly strength:number};readonly path:readonly (readonly [number,number])[];readonly selection?:Uint8Array}
  | {readonly kind:"gradient";readonly effect:Effect;readonly selection?:Uint8Array};

/** ✍️ Applies `paint` to `image` in place and answers the rectangle it may have changed. */
export function applyPaint(paint:PendingPaint,image:Image):PixelRect|null {
  if(paint.kind==="stroke")return applyStroke(image,paint.points,paint.brush,paint.selection);
  const whole={x:0,y:0,width:image.width,height:image.height};
  if(paint.kind==="gradient"){applyEffect(paint.effect,whole,image.pixels,paint.selection);return whole;}
  const stroke=new LiveRetouch(paint.retouch,paint.settings,{width:image.width,height:image.height},image.pixels.slice(),paint.selection);
  let changed:PixelRect|null=null;
  for(const point of paint.path){const rect=stroke.extend([point[0],point[1]]);if(rect)changed=union(changed,rect);}
  image.pixels.set(stroke.pixels);
  return changed;
}

const union=(a:PixelRect|null,b:PixelRect):PixelRect=>{
  if(!a)return b;
  const x=Math.min(a.x,b.x),y=Math.min(a.y,b.y);
  return {x,y,width:Math.max(a.x+a.width,b.x+b.width)-x,height:Math.max(a.y+a.height,b.y+b.height)-y};
};

/** 🖼️ The picture a surface shows for a layer now: its content key and, once it is decoded, its samples. */
export type Picture={readonly key:string;readonly image?:Image};

type Entry={readonly press:string;readonly paint:PendingPaint;ended:boolean};
type Redraw={readonly base:Uint8Array;readonly baseKey:string;readonly pixels:Uint8Array;at:number};
type Buffer={readonly id:string;readonly target:Target;base:Uint8Array;baseKey:string;readonly image:{width:number;height:number;pixels:Uint8Array};entries:Entry[];redraw:Redraw|null};
type Area={readonly id:string;readonly target:Target;rect:PixelRect};

export const PENDING_BUDGET=64*1024*1024;
const named=(id:string,target:Target)=>target+" "+id;

export class PendingLayers {
  private readonly buffers=new Map<string,Buffer>();
  private readonly areas=new Map<string,Area>();
  private view:{signature:string;preview:RegionPreview}|null=null;
  private readonly budget:number;

  constructor(budget=PENDING_BUDGET){this.budget=budget;}

  /** 🫙️ Whether no stroke waits for its picture. */
  get empty():boolean {return this.buffers.size===0;}

  has(press:string):boolean {return [...this.buffers.values()].some(buffer=>buffer.entries.some(entry=>entry.press===press));}

  /** 🖼️ The drawn picture of a layer with waiting strokes: what the next stroke on it starts from. */
  image(id:string,target:Target):Image|undefined {return this.buffers.get(named(id,target))?.image;}

  /** 🗃️ The drawn buffers, in the order their layers got their first waiting stroke. */
  drawn():{id:string;target:Target;image:Image}[] {return [...this.buffers.values()].map(({id,target,image})=>({id,target,image}));}

  /** 📏️ Whether this owner can accept a new layer buffer of the given size. */
  admits(id:string,target:Target,bytes:number):boolean {
    return this.buffers.has(named(id,target))||[...this.buffers.values()].reduce((sum,entry)=>sum+entry.image.pixels.length,bytes)<=this.budget;
  }

  /** ➕️ Draws the stroke of `press` into the buffer of its layer, starting that buffer from `base`. A buffer that holds a
   * waiting stroke is never given up: `false` when a new one would exceed the budget, and the caller previews that stroke
   * another way. */
  add(press:string,id:string,target:Target,base:{key:string;image:Image},paint:PendingPaint):boolean {
    const key=named(id,target),bytes=base.image.pixels.length;
    let buffer=this.buffers.get(key);
    if(!buffer){
      if(!this.admits(id,target,bytes))return false;
      buffer={id,target,base:base.image.pixels,baseKey:base.key,image:{width:base.image.width,height:base.image.height,pixels:base.image.pixels.slice()},entries:[],redraw:null};
      this.buffers.set(key,buffer);
    }
    const rect=applyPaint(paint,buffer.image);
    buffer.entries.push({press,paint,ended:false});
    if(buffer.redraw&&buffer.redraw.at===buffer.entries.length-1){applyPaint(paint,{...buffer.image,pixels:buffer.redraw.pixels});buffer.redraw.at++;}
    if(rect)this.cover(buffer,rect);
    return true;
  }

  /** 🧾️ Takes the ended presses and, for each layer, the picture the surface shows now, and plans the redraw of the layers
   * they change: a new picture becomes the base only once it is decoded, and the ended strokes leave with it. Until
   * [`PendingLayers.advance`] has redrawn a layer, its buffer stays as it was. */
  settle(ended:ReadonlySet<string>,picture:(id:string,target:Target)=>Picture|undefined):void {
    for(const [key,buffer] of this.buffers){
      let changed=false;
      for(const entry of buffer.entries)if(!entry.ended&&ended.has(entry.press)){entry.ended=true;changed=true;}
      const now=picture(buffer.id,buffer.target),planned=buffer.redraw?.baseKey??buffer.baseKey;
      const moved=!!now&&now.key!==planned;
      if(!buffer.redraw&&buffer.entries.some(entry=>entry.ended))changed=true;
      if(moved&&now.image){
        if(now.image.width!==buffer.image.width||now.image.height!==buffer.image.height){this.buffers.delete(key);this.forget(buffer);continue;}
        changed=true;
      }
      if(!changed||moved&&!now.image)continue;
      const base=moved?now.image!.pixels:buffer.redraw?.base??buffer.base;
      buffer.redraw={base,baseKey:moved?now.key:planned,pixels:base.slice(),at:0};
    }
  }

  /** 🔁️ Redraws planned layers one stroke at a time until `spent` says the frame is used up, and swaps each finished one in
   * at once, so that no frame holds a half redrawn layer. `true` while some are left. */
  advance(spent:()=>boolean):boolean {
    for(const [key,buffer] of this.buffers){
      const redraw=buffer.redraw;
      if(!redraw)continue;
      const image={width:buffer.image.width,height:buffer.image.height,pixels:redraw.pixels};
      for(;redraw.at<buffer.entries.length;){
        const entry=buffer.entries[redraw.at++]!;
        if(entry.ended)continue;
        applyPaint(entry.paint,image);
        if(spent()&&redraw.at<buffer.entries.length)return true;
      }
      buffer.redraw=null;buffer.base=redraw.base;buffer.baseKey=redraw.baseKey;
      buffer.entries=buffer.entries.filter(entry=>!entry.ended);
      buffer.image.pixels.set(redraw.pixels);
      this.cover(buffer,this.areas.get(key)?.rect??{x:0,y:0,width:buffer.image.width,height:buffer.image.height});
      if(buffer.entries.length===0)this.buffers.delete(key);
    }
    return false;
  }

  private cover(buffer:{id:string;target:Target},rect:PixelRect):void {
    const key=named(buffer.id,buffer.target),known=this.areas.get(key);
    this.areas.set(key,{id:buffer.id,target:buffer.target,rect:union(known?.rect??null,rect)});
    this.view?.preview.mark(buffer.id,rect,buffer.target);
  }

  private forget(buffer:{id:string;target:Target}):void {this.areas.delete(named(buffer.id,buffer.target));this.view=null;}

  /** 🧩️ The composite to paint the waiting strokes from, rebuilt and queued anew whenever `signature` says the document or
   * one of its pictures changed; `null` where the document cannot be composited here. */
  preview(documentJson:string,images:ReadonlyMap<string,Image>,signature:string):RegionPreview|null {
    const whole=signature+[...this.buffers.keys()].join();
    if(this.view?.signature===whole)return this.view.preview;
    const preview=RegionPreview.create(documentJson,this.drawn(),images);
    this.view=preview&&{signature:whole,preview};
    if(preview)for(const area of this.areas.values())preview.mark(area.id,area.rect,area.target);
    return preview;
  }

  /** 🧹️ Forgets everything, once the surface itself shows all of it. */
  clear():void {this.buffers.clear();this.areas.clear();this.view=null;}
}
