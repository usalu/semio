/** 🪪️ Family, style, weight and embedding permission an untrusted TrueType or OpenType file states about itself. */

/** 📦️ Largest font file a document takes in. */
export const MAX_FONT_FILE_BYTES=32<<20;
const MAX_TABLES=128,MAX_NAME_RECORDS=4096,MAX_NAME_BYTES=512;
export type FontOutlines="truetype"|"cff";
/** 🔏️ What the file's `OS/2.fsType` permits a document carrying it to do. */
export type FontEmbedding="installable"|"editable"|"previewAndPrint"|"restricted";
export type FontIdentity={family:string;style:string;weight:number;italic:boolean;outlines:FontOutlines;embedding:FontEmbedding;glyphs:number};

const nameText=(platform:number,encoded:Uint8Array):string=>{
  const decoded=platform===1?Array.from(encoded,byte=>byte<128?String.fromCharCode(byte):"\ufffd").join(""):new TextDecoder("utf-16be").decode(encoded.subarray(0,encoded.length&~1));
  return decoded.replace(/\p{Cc}/gu,"").trim();
};
/** 🔎️ Reads the identity of a single-face SFNT file, refusing collections, web containers and anything out of bounds. */
export function fontIdentity(bytes:Uint8Array):FontIdentity{
  if(bytes.length>MAX_FONT_FILE_BYTES)throw Error("font.too-large");
  const view=(source:Uint8Array)=>new DataView(source.buffer,source.byteOffset,source.byteLength);
  const word=(source:Uint8Array,at:number)=>{if(at+2>source.length)throw Error("font.truncated");return view(source).getUint16(at);};
  const long=(source:Uint8Array,at:number)=>word(source,at)*65536+word(source,at+2);
  const flavor=long(bytes,0),outlines:FontOutlines|null=flavor===0x00010000||flavor===0x74727565?"truetype":flavor===0x4f54544f?"cff":null;
  if(outlines===null)throw Error("font.format");
  const count=word(bytes,4);
  if(count===0||count>MAX_TABLES)throw Error("font.tables");
  const table=(tag:string):Uint8Array|null=>{
    for(let index=0;index<count;index++){
      const record=12+index*16;
      if(record+16>bytes.length)throw Error("font.truncated");
      if(String.fromCharCode(...bytes.subarray(record,record+4))!==tag)continue;
      const offset=long(bytes,record+8),length=long(bytes,record+12);
      if(offset+length>bytes.length)throw Error("font.truncated");
      return bytes.subarray(offset,offset+length);
    }
    return null;
  };
  const required=(tag:string)=>{const found=table(tag);if(found===null)throw Error("font.tables");return found;};
  const names=required("name"),head=required("head"),glyphs=word(required("maxp"),4),records=word(names,2),storage=word(names,4);
  if(records>MAX_NAME_RECORDS)throw Error("font.tables");
  const chosen=new Map<number,{rank:number;text:string}>();
  for(let index=0;index<records;index++){
    const record=6+index*12,platform=word(names,record),encoding=word(names,record+2),language=word(names,record+4),id=word(names,record+6);
    if(id!==1&&id!==2&&id!==16&&id!==17)continue;
    const rank=platform===3&&(encoding===0||encoding===1||encoding===10)?(language===0x409?0:1):platform===0?2:platform===1&&encoding===0?3:null;
    if(rank===null||(chosen.get(id)?.rank??4)<=rank)continue;
    const length=word(names,record+8),offset=word(names,record+10);
    if(length>MAX_NAME_BYTES)continue;
    if(storage+offset+length>names.length)throw Error("font.truncated");
    const text=nameText(platform,names.subarray(storage+offset,storage+offset+length));
    if(text)chosen.set(id,{rank,text});
  }
  const family=chosen.get(16)?.text??chosen.get(1)?.text;
  if(family===undefined)throw Error("font.name-missing");
  const style=chosen.get(17)?.text??chosen.get(2)?.text??"Regular";
  let italic=(word(head,44)&2)!==0,weight=400,permission=0;
  const metrics=table("OS/2");
  if(metrics!==null){
    weight=Math.min(1000,word(metrics,4)||400);permission=word(metrics,8);italic||=(word(metrics,62)&1)!==0;
  }
  const embedding:FontEmbedding=permission&8?"editable":permission&4?"previewAndPrint":permission&2?"restricted":"installable";
  return{family,style,weight,italic,outlines,embedding,glyphs};
}
