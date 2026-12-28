/** ⚖️ Runs one glyph through the class cursor of a font, free of a test runner so it also runs by hand. */
import {FontFaceAdmissionJob} from "../../../../../🟦️.ts";
import {FontGlyphClassCursor} from "../../../🟦️.ts";
import {fontTestWork} from "../../../../../🧪️testing/🟦️.ts";

export type ClassCase={glyph:number;flags:number;set:number;minor?:number|null};
const limits={maxFontBytes:67108864,maxTables:128,maxGlyphs:262144,maxPoints:1048576,maxContours:65536,maxComponents:262144,maxDepth:32,maxSegments:1048576,maxWork:1e9};
export function classify(bytes:Uint8Array,row:ClassCase):{class:number;skipped:boolean}{
  const copy=bytes.slice();
  if(row.minor!==undefined&&row.minor!==null){
    const view=new DataView(copy.buffer);
    for(let index=0;index<view.getUint16(4);index++)if(String.fromCharCode(...copy.subarray(12+index*16,16+index*16))==="GDEF")view.setUint16(view.getUint32(20+index*16)+2,row.minor);
  }
  const admission=new FontFaceAdmissionJob(copy,limits);
  while(!admission.advance(4096,fontTestWork(4096)).done){}
  const cursor=new FontGlyphClassCursor(admission.result(),row.glyph,row.flags,row.set);
  for(let turn=0;turn<100000;turn++)if(cursor.step(fontTestWork(4096)))return{class:cursor.result(),skipped:cursor.skipped()};
  throw Error("font.test-did-not-end");
}
