/** 📥️ SVG import: an empty payload asks the host for an `.svg` file, a payload carrying its text is imported through the stepped SVG import job. */
export interface ImportSvg {payload?:string;name?:string|null}
export const SVG_IMPORT_SOURCE_BYTES=16_777_216;
export function validateSvgImport(input:ImportSvg):void {if((input.payload??"").length>SVG_IMPORT_SOURCE_BYTES||input.name!==null&&input.name!==undefined&&input.name.length>1024)throw new RangeError("SVG import exceeds its declared source extent");}
export function svgImportRequestsFile(input:ImportSvg):boolean {return (input.payload??"")==="";}
