/** 🖍️ The colours a document already uses, derived from its layers and never stored. */
import type {Color,Fill} from "../🖌️paint-model/🟦️.ts";

export type SwatchLayer = {attributes?:{fill?:Fill|null;stroke?:{color:Color}|null};children?:SwatchLayer[]|string[]};
export const DOCUMENT_SWATCH_CAPACITY=16;

const hex=(color:Color):string=>"#"+color.slice(0,3).map(value=>Math.round(Math.min(1,Math.max(0,value))*255).toString(16).padStart(2,"0")).join("");

export function documentSwatches(layers:readonly SwatchLayer[]):string[] {
  const swatches=new Set<string>(),pending=[...layers].reverse();
  while(pending.length&&swatches.size<DOCUMENT_SWATCH_CAPACITY){
    const layer=pending.pop()!;
    pending.push(...(layer.children??[]).filter((child):child is SwatchLayer=>typeof child!=="string").reverse());
    const fill=layer.attributes?.fill,stroke=layer.attributes?.stroke;
    const colors=[...(fill?.kind==="solid"?[fill.color]:fill?fill.stops.map(stop=>stop.color):[]),...(stroke?[stroke.color]:[])];
    for(const color of colors) if(swatches.size<DOCUMENT_SWATCH_CAPACITY) swatches.add(hex(color));
  }
  return [...swatches];
}
