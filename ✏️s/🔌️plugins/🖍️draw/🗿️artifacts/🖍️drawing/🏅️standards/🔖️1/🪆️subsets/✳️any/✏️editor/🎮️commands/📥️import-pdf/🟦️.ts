/** 📥️ `importPdf`: the TypeScript twin of the request and validation rules. */
export interface ImportPdf {payload?:string;name?:string|null;pages?:string|null;parentId?:string|null;insertIndex?:number|null;x?:number|null;y?:number|null}
/** 📎️ One file of a gesture. */
export interface PdfFile {payload:string;name?:string}
/** 🔌️ The files of one dispatch, in drop order: the only place that knows how the arguments carry them. */
export const pdfFiles=(input:ImportPdf):PdfFile[]=>[{payload:input.payload??"",...(input.name===null||input.name===undefined?{}:{name:input.name})}];
export const PDF_IMPORT_FILE_BYTES=16_777_216;
export const PDF_IMPORT_SOURCE_BYTES=22_369_752;
export const PDF_IMPORT_PAGE_LIMIT=1_000_000;
export const PDF_IMPORT_FILE_LIMIT=8;
export const PDF_IMPORT_PAGES_TEXT=256;
const given=<T>(value:T|null|undefined):value is T=>value!==null&&value!==undefined;
export const pdfImportBody=(payload:string):string|undefined=>/^data:[^;,]*;base64,(.*)$/s.exec(payload)?.[1];
export function validPdfFile(input:{payload?:string;name?:string|null;page?:number|null}):boolean {
  const payload=input.payload??"";
  return payload.length<=PDF_IMPORT_SOURCE_BYTES&&(!given(input.name)||input.name.length<=1024)&&(!given(input.page)||Number.isSafeInteger(input.page)&&input.page>=1&&input.page<=PDF_IMPORT_PAGE_LIMIT)&&(payload===""||pdfImportBody(payload)!==undefined);
}
export function validatePdfImport(input:ImportPdf):void {
  const short=(id:string|null|undefined)=>!given(id)||id.length>0&&id.length<=1024;
  if(!validPdfFile({...(input.payload===undefined?{}:{payload:input.payload}),name:input.name??null})||given(input.pages)&&input.pages.length>PDF_IMPORT_PAGES_TEXT||pdfFiles(input).length>PDF_IMPORT_FILE_LIMIT||!short(input.parentId)||given(input.x)!==given(input.y)||[input.x,input.y].some(value=>given(value)&&!Number.isFinite(value)))throw new RangeError("drawing.import.pdf-choose");
}
export function pdfImportRequestsFile(input:{payload?:string}):boolean {return (input.payload??"")==="";}
