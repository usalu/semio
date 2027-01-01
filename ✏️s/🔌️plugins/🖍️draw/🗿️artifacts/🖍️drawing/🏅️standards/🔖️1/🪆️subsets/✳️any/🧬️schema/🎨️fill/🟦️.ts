/** 🎨️ Owned fill edits shared by inspector controls and gradient handles. */
import {sampleGradientStops} from "./🎨️sampling/🟦️.ts";
import type { Color, Stop, Fill } from "./🖌️paint-model/🟦️.ts";
export type FillEdit = {kind:"type";value:"none"|Exclude<Fill["kind"],"pattern">} | {kind:"coordinate";axis:"x1"|"y1"|"x2"|"y2"|"cx"|"cy"|"r"|"angle"|"width"|"height";value:number} | {kind:"color";index?:number;value:Color} | {kind:"alpha";index?:number;value:number} | {kind:"offset";index:number;value:number} | {kind:"addStop";offset:number} | {kind:"removeStop";index:number} | {kind:"pattern";asset:string;width:number;height:number};
const invalid = (message:string):never => { throw new Error(message); };
const unit = (value:number,message="Value must be between zero and one"):number => Number.isFinite(value) && value>=0 && value<=1 ? value : invalid(message);
/** 📐️ Places the gradient a type change made: the previous gradient's geometry where it has a meaning, else across the layer's bounds `[x, y, width, height]`; without either the defaults stay. */
export function placeGradient(previous:Fill|null, next:Fill, bounds:readonly [number,number,number,number]|null):Fill {
  const fitted=bounds&&{center:[bounds[0]+bounds[2]/2,bounds[1]+bounds[3]/2] as const,width:bounds[2],half:Math.max(bounds[2],bounds[3])/2};
  const carried=previous?.kind==="linearGradient"&&(previous.x1!==previous.x2||previous.y1!==previous.y2)?{center:[(previous.x1+previous.x2)/2,(previous.y1+previous.y2)/2] as const,half:Math.hypot(previous.x2-previous.x1,previous.y2-previous.y1)/2,angle:Math.atan2(previous.y2-previous.y1,previous.x2-previous.x1)}
    :previous?.kind==="radialGradient"?{center:[previous.cx,previous.cy] as const,half:previous.r,angle:0}
    :previous?.kind==="conicGradient"?{center:[previous.cx,previous.cy] as const,half:undefined,angle:previous.angle}:undefined;
  const center=carried?.center??fitted?.center;
  if(!center)return next;
  const found=carried?.half??fitted?.half,half=found!==undefined&&found>0?found:undefined,angle=carried?.angle??0;
  if(next.kind==="linearGradient"){
    const reach=carried?half:fitted&&fitted.width>0?fitted.width/2:undefined;
    if(reach===undefined)return next;
    const dx=reach*Math.cos(angle),dy=reach*Math.sin(angle);
    return {...next,x1:center[0]-dx,y1:center[1]-dy,x2:center[0]+dx,y2:center[1]+dy};
  }
  if(next.kind==="radialGradient")return half===undefined?next:{...next,cx:center[0],cy:center[1],r:half};
  if(next.kind==="conicGradient")return {...next,cx:center[0],cy:center[1],angle};
  return next;
}
export function editFill(source:Fill|null, edit:FillEdit):Fill|null {
  if (source && "stops" in source && (source.stops.length>64 || source.stops.some(stop => !Number.isFinite(stop.offset) || stop.offset<0 || stop.offset>1 || stop.color.some(value => !Number.isFinite(value) || value<0 || value>1)))) invalid("Invalid gradient stops");
  if (edit.kind==="pattern") {
    if (!edit.asset || ![edit.width,edit.height].every(value=>Number.isFinite(value)&&value>0)) invalid("drawing.fill.pattern-invalid");
    const unchanged = source?.kind === "pattern" ? source : undefined;
    return {kind:"pattern",asset:edit.asset,width:edit.width,height:edit.height,transform:unchanged?[...unchanged.transform]:[1,0,0,1,0,0],...(unchanged?.opacity===undefined?{}:{opacity:unchanged.opacity})};
  }
  if (edit.kind==="type") {
    const color:Color = source?.kind==="solid" ? [...source.color] : source && "stops" in source && source.stops[0] ? [...source.stops[0].color] : [0,0,0,1];
    const stops:Stop[] = source && "stops" in source && source.stops.length ? structuredClone(source.stops) : [{offset:0,color},{offset:1,color:[1,1,1,color[3]]}];
    if (edit.value==="none") return null;
    if (source?.kind===edit.value) return structuredClone(source);
    if (edit.value==="solid") return {kind:"solid",color};
    if (edit.value==="conicGradient") return {kind:"conicGradient",cx:50,cy:50,angle:0,stops};
    return edit.value==="linearGradient" ? {kind:"linearGradient",x1:0,y1:0,x2:100,y2:0,stops} : {kind:"radialGradient",cx:50,cy:50,r:50,stops};
  }
  if (!source) return invalid("drawing.fill.enable-first");
  const fill=structuredClone(source);
  const stops=():Stop[] => "stops" in fill ? fill.stops : invalid("drawing.fill.gradient-required");
  const stop=(index:number):Stop => Number.isInteger(index) && index>=0 && stops()[index] ? stops()[index]! : invalid("drawing.fill.missing-gradient-stop");
  const color=(index?:number):Color => fill.kind==="solid" && index===undefined ? fill.color : index!==undefined ? stop(index).color : invalid("drawing.fill.select-a-gradient-stop");
  switch(edit.kind) {
    case "coordinate":
      if (!Number.isFinite(edit.value) || (["r","width","height"].includes(edit.axis) && edit.value<=0) || !(edit.axis in fill)) invalid("drawing.input.invalid-gradient-coordinate");
      (fill as unknown as Record<string,unknown>)[edit.axis]=edit.value; break;
    case "color": {
      if(edit.value.length!==4||edit.value.some(value=>!Number.isFinite(value)||value<0||value>1))invalid("drawing.fill.color-invalid");
      const target=color(edit.index);for(let index=0;index<4;index++){const value=edit.value[index];if(value===undefined)return invalid("drawing.fill.color-invalid");target[index]=value;}
      break;
    }
    case "alpha": {
      const opacity=unit(edit.value,"drawing.input.opacity");
      if(fill.kind==="pattern" && edit.index===undefined) {
        if(opacity===1) delete fill.opacity; else fill.opacity=opacity;
      } else color(edit.index)[3]=opacity;
      break;
    }
    case "offset": stop(edit.index).offset=unit(edit.value); stops().sort((a,b)=>a.offset-b.offset); break;
    case "removeStop": if(stops().length<=2) invalid("drawing.fill.stops-two"); stop(edit.index); stops().splice(edit.index,1); break;
    case "addStop": {
      const offset=unit(edit.offset),items=stops();
      if(!items.length || items.length>=64) invalid("drawing.fill.cannot-add-another-gradient-stop");
      items.sort((a,b)=>a.offset-b.offset);
      const color=sampleGradientStops(items,offset);
      let right=items.findIndex(stop=>stop.offset>offset); if(right<0) right=items.length;
      items.splice(right,0,{offset,color}); break;
    }
  }
  return fill;
}
