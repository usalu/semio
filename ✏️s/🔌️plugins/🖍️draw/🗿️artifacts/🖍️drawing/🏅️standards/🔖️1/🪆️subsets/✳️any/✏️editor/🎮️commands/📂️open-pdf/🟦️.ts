/** 📂️ `openPdf`: the TypeScript twin of the request and validation rules. */
import {validPdfFile} from "../📥️import-pdf/🟦️.ts";
export interface OpenPdf {payload?:string;name?:string|null;page?:number|null}
export function validatePdfOpen(input:OpenPdf):void {if(!validPdfFile(input))throw new RangeError("drawing.import.pdf-choose");}
