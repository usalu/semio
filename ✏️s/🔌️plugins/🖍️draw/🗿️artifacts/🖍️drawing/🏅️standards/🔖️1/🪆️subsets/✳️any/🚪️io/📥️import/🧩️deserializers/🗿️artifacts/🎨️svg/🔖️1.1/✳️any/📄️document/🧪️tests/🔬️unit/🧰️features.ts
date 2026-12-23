/** 🧰️ A language-neutral one-line-per-layer outline of an imported drawing, shared by every feature case. */
import {drawingTransformToMatrix} from "../../../../../../../../../../🧬️schema/🧮️geometry/↗️affine/🟦️.ts";
import {drawingNumbers} from "../../../../../../../../../../🧪️tests/🧫️fixtures/🟦️.ts";
const number=(value:number)=>String(Math.round(value*1000)/1000+0);
const hex=(color:number[])=>"#"+color.map(value=>Math.round(value*255).toString(16).padStart(2,"0")).join("");
const gradients:Record<string,string>={linearGradient:"linear",radialGradient:"radial",conicGradient:"conic"};
const paint=(fill:any):string=>fill.kind==="solid"?hex(fill.color):fill.kind==="pattern"?`pattern(${number(fill.width)}x${number(fill.height)}@${fill.transform.map(number).join(",")}):${fill.asset}`:`${gradients[fill.kind]}(${fill.stops.length})`;
const letters:Record<string,string>={move:"M",line:"L",quad:"Q",cubic:"C",arc:"A",close:"Z"};
export function svgImportOutline(layers:any[]):string[] {
  return layers.flatMap(source=>{
    const layer=drawingNumbers(source) as any,matrix=drawingTransformToMatrix(layer.transform).map(number).join(" ");
    let line=`${layer.id} ${layer.kind} ${layer.name}`;
    if(layer.visible===false)line+=" hidden";
    if(matrix!=="1 0 0 1 0 0")line+=` m=${matrix}`;
    if(layer.opacity!==1)line+=` o=${number(layer.opacity)}`;
    if(layer.blendMode!=="normal")line+=` blend=${layer.blendMode}`;
    if(layer.kind==="path"||layer.kind==="text"){
      const {fill,stroke}=layer.attributes;
      if(fill)line+=` fill=${paint(fill)}`;
      if(stroke)line+=` stroke=${stroke.paint?`${paint(stroke.paint)}:`:""}${hex(stroke.color)}/${number(stroke.width)}`;
    }
    const compositing=layer.attributes?.compositing;
    if(compositing?.mask)line+=` mask=${compositing.mask.mode}`;
    if(compositing?.blur!==undefined)line+=` blur=${number(compositing.blur)}`;
    if(compositing?.shadow){const {dx,dy,blur,color}=compositing.shadow;line+=` shadow=${[dx,dy,blur].map(number).join(",")},${hex(color)}`;}
    if(layer.kind==="path")line+=` d=${layer.segments.map((s:any)=>s.kind==="close"?"Z":`${letters[s.kind]} ${s.to.map(number).join(" ")}`).join(" ")}`;
    if(layer.kind==="text")line+=` text=${number(layer.x)},${number(layer.y)} ${number(layer.size)} ${JSON.stringify(layer.content)}`;
    if(layer.kind==="image")line+=` image=${number(layer.width)}x${number(layer.height)}:${layer.imageKey}`;
    if(layer.crop)line+=` crop=${[layer.crop.x,layer.crop.y,layer.crop.width,layer.crop.height].map(number).join(",")}`;
    return [line,...(layer.kind==="group"?svgImportOutline((source as any).children):[])];
  });
}
