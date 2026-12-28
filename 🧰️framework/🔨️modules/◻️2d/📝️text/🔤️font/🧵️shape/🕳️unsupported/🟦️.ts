/** 🕳️ The default features of a font whose lookups the shaper leaves out, read from its layout tables so the interface can name them. */
const DEFAULTS={GSUB:["ccmp","rlig","liga","clig","calt"],GPOS:["kern","mark","mkmk"]} as const;
const APPLIED={GSUB:[1,2,4,5,6],GPOS:[2,4]} as const;
const EXTENSION={GSUB:7,GPOS:9} as const;
export const UNSUPPORTED_FONT_FEATURES={en:"This font uses features that are not supported yet",de:"Diese Schrift nutzt Funktionen, die noch nicht unterstützt werden"};

/** 🔎️ Feature tags, sorted, with at least one unapplied lookup; a table out of bounds ends its reading. */
export function unsupportedFontFeatures(bytes:Uint8Array):string[]{
  const view=new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength),word=(at:number)=>view.getUint16(at),found=new Set<string>();
  const tag=(at:number)=>String.fromCharCode(view.getUint8(at),view.getUint8(at+1),view.getUint8(at+2),view.getUint8(at+3));
  try{
    for(let index=0;index<Math.min(128,word(4));index++){
      const table=tag(12+index*16);
      if(table!=="GSUB"&&table!=="GPOS")continue;
      const start=view.getUint32(20+index*16),features=start+word(start+6),lookups=start+word(start+8);
      for(let feature=0;feature<Math.min(512,word(features));feature++){
        const record=features+2+feature*6,name=tag(record);
        if(!(DEFAULTS[table] as readonly string[]).includes(name))continue;
        const body=features+word(record+4);
        for(let at=0;at<Math.min(128,word(body+2));at++){
          const lookup=word(body+4+at*2);
          if(lookup>=word(lookups))continue;
          const offset=lookups+word(lookups+2+lookup*2);
          let kind=word(offset);
          if(kind===EXTENSION[table]&&word(offset+4)>0)kind=word(offset+word(offset+6)+2);
          if(!(APPLIED[table] as readonly number[]).includes(kind))found.add(name);
        }
      }
    }
  }catch(error){if(!(error instanceof RangeError))throw error;}
  return [...found].sort();
}
