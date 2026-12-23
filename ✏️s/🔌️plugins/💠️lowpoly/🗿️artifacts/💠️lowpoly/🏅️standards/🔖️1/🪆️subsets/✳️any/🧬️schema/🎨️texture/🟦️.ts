import schema from"./🔣️.json";
const layout=schema.definitions.Layout.const;
export const PAINT_TEXTURE_SIDES:readonly number[]=layout.sides;
export const PAINT_TEXTURE_DEFAULT_SIDE=layout.defaultSide;
export const PAINT_TEXTURE_BYTE_LENGTHS:readonly number[]=layout.sides.map((side)=>side*side*layout.channels);
/** 🎨️ A document paint buffer has a declared canvas extent; malformed content never becomes a new canvas. */
export class PaintTextureError extends Error{
 readonly code="lowpoly.paint.invalid-texture";
 readonly actualBytes:number;
 constructor(actualBytes:number){super("Lowpoly paint pixels must be empty or a whole RGBA square of side "+PAINT_TEXTURE_SIDES.join(", "));this.actualBytes=actualBytes;this.name="PaintTextureError";}
}
/** 🛂️ Validates decoded canonical bytes without modifying, padding, cropping or materializing them. */
export function validatePaintPixels(pixels:Uint8Array):void{if(pixels.byteLength!==0&&!PAINT_TEXTURE_BYTE_LENGTHS.includes(pixels.byteLength))throw new PaintTextureError(pixels.byteLength);}
