/** 🗂️ Admission, families, stand-ins and previews follow the shared cases; admitted files also parse independently. */
import {expect,test} from "bun:test";
import opentype from "opentype.js";
import law from "./🧫️fixtures/🔣️.json";
import {admitFont,chooseFace,fontFamilies,fontRefusal,previewLine,MAX_DOCUMENT_FONT_BYTES} from "../../🟦️.ts";

const framework=new URL("../../../../../../../",import.meta.url);
const read=async(file:string)=>new Uint8Array(await Bun.file(new URL(file,framework)).arrayBuffer());
const permitted=(bytes:Uint8Array,fsType:number)=>{
  const copy=bytes.slice(),view=new DataView(copy.buffer);
  for(let index=0;index<view.getUint16(4);index++)if(String.fromCharCode(...copy.subarray(12+index*16,16+index*16))==="OS/2")view.setUint16(view.getUint32(20+index*16)+8,fsType);
  return copy;
};

test("families, previews and stand-ins follow the shared cases",()=>{
  const families=fontFamilies(law.faces);
  expect(families.map(family=>({name:family.name,order:family.faces.map(face=>face.face)}))).toEqual(law.families);
  for(const family of families)expect(previewLine(family)).toEqual({face:law.preview[family.name as keyof typeof law.preview],text:family.name});
  for(const row of law.choices){
    const choice=chooseFace(families,row.family,row.weight,row.italic,"Fallback")!;
    expect(choice.face,`${row.family} ${row.weight} ${row.italic}`).toBe(row.face);
    if(row.notice===null)expect(choice.notice).toBeNull();
    else expect(choice.notice!.en.includes("missing")).toBe(row.notice==="missing");
  }
  expect(chooseFace(families,"Gone",400,false,"Gone")).toBeNull();
});
test("untrusted files are admitted by bounds, licence and document budget",async()=>{
  for(const file of law.accepted){
    const bytes=await read(file),identity=admitFont(bytes,[],0);
    expect(opentype.parse(bytes.slice().buffer as ArrayBuffer).numGlyphs,file).toBe(identity.glyphs);
    expect(()=>admitFont(bytes,[identity],bytes.length)).toThrow("font.duplicate");
    expect(()=>admitFont(bytes,[],MAX_DOCUMENT_FONT_BYTES)).toThrow("font.document-full");
    expect(()=>admitFont(bytes.subarray(0,bytes.length-1024),[],0)).toThrow("font.truncated");
    for(const row of law.permissions){
      const changed=permitted(bytes,row.fsType);
      if(row.code===null)expect(admitFont(changed,[],0).family).toBe(identity.family);else expect(()=>admitFont(changed,[],0)).toThrow(row.code);
    }
  }
});
test("every refusal is said in English and German",()=>{
  for(const code of law.refusals){const message=fontRefusal(code);expect(message.en.length).toBeGreaterThan(0);expect(message.de).not.toBe(message.en);}
});
