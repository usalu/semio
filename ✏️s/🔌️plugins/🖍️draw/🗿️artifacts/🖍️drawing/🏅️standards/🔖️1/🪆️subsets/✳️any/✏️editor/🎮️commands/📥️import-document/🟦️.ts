/** 📥️ Document import: an empty payload asks the host for a drawing file, a payload carrying its content is imported through the retained job. */
export interface ImportDocument {payload?:string;name?:string|null}
export const DOCUMENT_IMPORT_SOURCE_BYTES=16_777_216;
export const DOCUMENT_IMPORT_PAYLOAD_BYTES=Math.ceil(DOCUMENT_IMPORT_SOURCE_BYTES/3)*4+256;
export function validateDocumentImport(input:ImportDocument):void {if((input.payload??"").length>DOCUMENT_IMPORT_PAYLOAD_BYTES||input.name!==null&&input.name!==undefined&&input.name.length>1024)throw new RangeError("drawing.import.size");}
export function documentImportRequestsFile(input:ImportDocument):boolean {return (input.payload??"")==="";}
