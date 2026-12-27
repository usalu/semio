/** 🗂️ The fonts a document may carry: admission of untrusted files, families grouped from their faces, the stand-in for a missing face and the preview line of a family. */
import {fontIdentity,type FontIdentity,type FontOutlines} from "../🪪️identity/🟦️.ts";

/** 📦️ Bytes all carried fonts of one document may weigh together. */
export const MAX_DOCUMENT_FONT_BYTES=64<<20;
/** 🔢️ Faces one document may carry. */
export const MAX_DOCUMENT_FACES=64;
export type FontMessage={en:string;de:string};

const REFUSALS:Record<string,FontMessage>={
  "font.too-large":{en:"The font file is larger than 32 MB.",de:"Die Schriftdatei ist größer als 32 MB."},
  "font.document-full":{en:"The fonts of this document would be larger than 64 MB together.",de:"Die Schriften dieses Dokuments wären zusammen größer als 64 MB."},
  "font.too-many":{en:"This document already carries 64 font styles.",de:"Dieses Dokument enthält bereits 64 Schriftschnitte."},
  "font.format":{en:"Only single TrueType and OpenType files (TTF, OTF) can be added.",de:"Nur einzelne TrueType- und OpenType-Dateien (TTF, OTF) können hinzugefügt werden."},
  "font.restricted":{en:"The licence of this font does not allow adding it to a document.",de:"Die Lizenz dieser Schrift erlaubt nicht, sie in ein Dokument aufzunehmen."},
  "font.preview-only":{en:"The licence of this font allows viewing and printing only, not editing.",de:"Die Lizenz dieser Schrift erlaubt nur Ansehen und Drucken, nicht Bearbeiten."},
  "font.bitmap-only":{en:"The licence of this font allows embedding its bitmaps only, not its outlines.",de:"Die Lizenz dieser Schrift erlaubt nur das Einbetten ihrer Bitmaps, nicht ihrer Umrisse."},
  "font.duplicate":{en:"This document already has this font style.",de:"Dieses Dokument enthält diesen Schriftschnitt bereits."},
};
/** 🚫️ The message of a refusal code of {@link admitFont} and `fontIdentity`. */
export const fontRefusal=(code:string):FontMessage=>REFUSALS[code]??{en:"The font file is damaged or incomplete.",de:"Die Schriftdatei ist beschädigt oder unvollständig."};

function tablesAreBounded(bytes:Uint8Array,outlines:FontOutlines):void{
  const view=new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength),count=view.getUint16(4),tags=new Set<string>();
  for(let index=0;index<count;index++){
    const record=12+index*16;
    if(record+16>bytes.length||view.getUint32(record+8)+view.getUint32(record+12)>bytes.length)throw Error("font.truncated");
    tags.add(String.fromCharCode(...bytes.subarray(record,record+4)));
  }
  const required=outlines==="truetype"?["cmap","hhea","hmtx","glyf","loca"]:["cmap","hhea","hmtx","CFF "];
  if(!required.every(tag=>tags.has(tag)))throw Error("font.tables");
  const metrics=[...tags].indexOf("OS/2");
  if(metrics>=0){const at=view.getUint32(20+metrics*16);if(at+10<=bytes.length&&(view.getUint16(at+8)&0x200)!==0)throw Error("font.bitmap-only");}
}
/** 📜️ What the licence bits of a font let a document do with it. */
export const permissionNotice=(embedding:FontIdentity["embedding"]):FontMessage=>
  embedding==="previewAndPrint"?{en:"This font is not added: its licence allows viewing and printing only, and a document is edited.",de:"Diese Schrift wird nicht hinzugefügt: Ihre Lizenz erlaubt nur Ansehen und Drucken, ein Dokument wird aber bearbeitet."}
  :embedding==="restricted"?{en:"This font is not added: its licence forbids embedding.",de:"Diese Schrift wird nicht hinzugefügt: Ihre Lizenz verbietet das Einbetten."}
  :{en:"This font travels with the document: collaborators can edit with it and exports may contain it.",de:"Diese Schrift reist mit dem Dokument: Mitwirkende können damit arbeiten und Exporte dürfen sie enthalten."};
/** 🛂️ Admits an untrusted font file into a document that already carries `held` faces weighing `heldBytes`. */
export function admitFont(bytes:Uint8Array,held:readonly FontIdentity[],heldBytes:number):FontIdentity{
  const identity=fontIdentity(bytes);
  tablesAreBounded(bytes,identity.outlines);
  if(identity.glyphs===0)throw Error("font.tables");
  if(identity.embedding==="restricted")throw Error("font.restricted");
  if(identity.embedding==="previewAndPrint")throw Error("font.preview-only");
  if(held.length>=MAX_DOCUMENT_FACES)throw Error("font.too-many");
  if(heldBytes+bytes.length>MAX_DOCUMENT_FONT_BYTES)throw Error("font.document-full");
  if(held.some(face=>face.family===identity.family&&face.weight===identity.weight&&face.italic===identity.italic))throw Error("font.duplicate");
  return identity;
}

export type FamilyFace={face:number;style:string;weight:number;italic:boolean};
export type FontFamily={name:string;faces:FamilyFace[]};
const codePoints=(a:string,b:string)=>{const x=Array.from(a),y=Array.from(b);for(let at=0;at<Math.min(x.length,y.length);at++){const d=x[at]!.codePointAt(0)!-y[at]!.codePointAt(0)!;if(d!==0)return d;}return x.length-y.length;};
/** 🗂️ The families of `faces`, ordered by name. */
export function fontFamilies(faces:readonly Pick<FontIdentity,"family"|"style"|"weight"|"italic">[]):FontFamily[]{
  const families=new Map<string,FamilyFace[]>();
  faces.forEach(({family,style,weight,italic},face)=>{const list=families.get(family)??[];list.push({face,style,weight,italic});families.set(family,list);});
  return Array.from(families,([name,list])=>({name,faces:list.sort((a,b)=>a.weight-b.weight||Number(a.italic)-Number(b.italic)||a.face-b.face)})).sort((a,b)=>codePoints(a.name,b.name));
}
/** ⚖️ The CSS `font-weight` matching order: the smaller key wins. */
function weightRank(wanted:number,weight:number):number{
  const distance=Math.abs(wanted-weight);
  const tier=wanted>=400&&wanted<=500?(weight>=wanted&&weight<=500?0:weight<wanted?1:2):((wanted<400)===(weight<=wanted)||weight===wanted?0:1);
  return tier*10000+distance;
}
export type FontChoice={face:number;notice:FontMessage|null};
const best=(faces:readonly FamilyFace[],italic:boolean,weight:number)=>faces.reduce<FamilyFace|undefined>((found,face)=>found===undefined||Number(face.italic!==italic)*100000+weightRank(weight,face.weight)<Number(found.italic!==italic)*100000+weightRank(weight,found.weight)?face:found,undefined);
/** 🔎️ The face of `family` closest to `weight` and `italic`, else of `fallback`; `null` when neither family has a face. */
export function chooseFace(families:readonly FontFamily[],family:string,weight:number,italic:boolean,fallback:string):FontChoice|null{
  const closest=(name:string)=>best(families.find(known=>known.name===name)?.faces??[],italic,weight);
  const found=closest(family);
  if(found!==undefined)return{face:found.face,notice:found.weight===weight&&found.italic===italic?null:{en:`${family} has no such style; showing ${found.style} instead.`,de:`${family} hat diesen Schnitt nicht; stattdessen wird ${found.style} angezeigt.`}};
  const other=closest(fallback);
  return other===undefined?null:{face:other.face,notice:{en:`The font ${family} is missing; showing ${fallback} instead. The text keeps its font until you replace it.`,de:`Die Schrift ${family} fehlt; stattdessen wird ${fallback} angezeigt. Der Text behält seine Schrift, bis du sie ersetzt.`}};
}
/** 👀️ The line a family list shows: the family's own name in its upright face closest to regular. */
export function previewLine(family:FontFamily):{face:number;text:string}|null{
  const found=best(family.faces,false,400);
  return found===undefined?null:{face:found.face,text:family.name};
}
