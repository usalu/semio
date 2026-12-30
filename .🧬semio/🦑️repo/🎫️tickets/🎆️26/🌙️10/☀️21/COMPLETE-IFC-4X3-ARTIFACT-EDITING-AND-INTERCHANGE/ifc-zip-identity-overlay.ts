import {createHash} from "node:crypto";
export const zipPreimage = "1e38df6a7b56afa6e7464173fc1b94a845e1e7b4a01a58d3c803303039fc69f9";
const once=(source:string,before:string,after:string)=>{if(source.split(before).length!==2)throw Error("ZIP identity anchor mismatch");return source.replace(before,after);};
export function applyZipIdentity(source:string):string {
 if(createHash("sha256").update(source).digest("hex")!==zipPreimage)throw Error("ZIP identity source changed");
 return once(source,"async function view(source: Blob, start: number, size: number, control: IfcIoControl): Promise<DataView> {",'/** 📦 Preserve a valid source member name and use the sanitized download name otherwise. */\nexport function ifcZipMemberName(source: string, fallback: string): string {\n  return validMemberName(source) ? source : fallback;\n}\n\nasync function view(source: Blob, start: number, size: number, control: IfcIoControl): Promise<DataView> {');
}
export function applyZipIdentityApp(source:string):string {
 source=once(source,'import { IfcZipError, ifcZipEnglish, unwrapIfcFile, writeIfcZip, type IfcZipReason } from "./ifc-zip.ts";','import { IfcZipError, ifcZipEnglish, ifcZipMemberName, unwrapIfcFile, writeIfcZip, type IfcZipReason } from "./ifc-zip.ts";');
 return once(source,'const output = compressed ? await writeIfcZip(file, filename, control) : file;','const output = compressed ? await writeIfcZip(file, ifcZipMemberName(current.filename, filename), control) : file;');
}
