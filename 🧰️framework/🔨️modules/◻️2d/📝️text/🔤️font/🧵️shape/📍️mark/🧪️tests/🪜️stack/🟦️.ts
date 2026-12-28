/** 🪜️ A second mark sits on the first where the font's mark-to-mark anchors say. */
import {expect,test} from "bun:test";
import law from "./🧫️fixtures/🔣️.json";
import {FontCatalogAdmissionJob,loadBuiltinFontSources} from "../../../../📇️catalog/🟦️.ts";
import {FontOutlineRunJob} from "../../../../🧵️run/🟦️.ts";
import {UnicodeDataAdmissionJob,loadBuiltinUnicodeSource} from "../../../🌐️unicode/🟦️.ts";
import {fontTestWork} from "../../../../🧪️testing/🟦️.ts";

const limits={maxFontBytes:67108864,maxTables:128,maxGlyphs:65536,maxPoints:1048576,maxContours:65536,maxComponents:262144,maxDepth:32,maxSegments:65536,maxWork:1e9};
const read=async(source:{url:URL})=>new Uint8Array(await Bun.file(source.url).arrayBuffer());
const drive=(job:{advance(grant:number,work:ReturnType<typeof fontTestWork>):{done:boolean}})=>{while(!job.advance(4096,fontTestWork(4096)).done){}};

test("stacked marks follow the font's mark-to-mark anchors",async()=>{
  const unicode=new UnicodeDataAdmissionJob(await loadBuiltinUnicodeSource(read));drive(unicode);
  const catalog=new FontCatalogAdmissionJob(law.family,await loadBuiltinFontSources(law.family,read),limits);drive(catalog);
  for(const row of law.cases){
    const job=new FontOutlineRunJob(catalog.result(),{text:row.text,size:law.size,origin:[0,0],lineHeight:1.2,kerning:true,outlines:true},limits,unicode.result());drive(job);
    const[,under,over]=[...job.result().glyphs];
    expect([under!.glyph,over!.glyph],row.text).toEqual([row.under,row.over]);
    expect(over!.origin[0]-under!.origin[0],row.text).toBeCloseTo(row.attach[0]!*law.size/1000,6);
    expect(over!.origin[1]-under!.origin[1],row.text).toBeCloseTo(-row.attach[1]!*law.size/1000,6);
  }
},120000);
