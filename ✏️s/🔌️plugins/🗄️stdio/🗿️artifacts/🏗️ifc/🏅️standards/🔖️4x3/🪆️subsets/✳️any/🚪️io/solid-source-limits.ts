/** 🔢 Bounds the source and ownership work for certified IFC solid previews. */
export const IFC_SOLID_SOURCE_MAX_BYTES=1_048_576;
export const IFC_SOLID_SOURCE_MAX_ENTITIES=16_384;
export const IFC_SOLID_SOURCE_MAX_VALUES=262_144;

/** 📏 Measures the original IFC source in bytes before admitting its exact topology. */
export function hasIfcSolidSourceSize(source:string):boolean{
 return source.length<=IFC_SOLID_SOURCE_MAX_BYTES&&
  (source.length*3<=IFC_SOLID_SOURCE_MAX_BYTES||new TextEncoder().encode(source).length<=IFC_SOLID_SOURCE_MAX_BYTES);
}
