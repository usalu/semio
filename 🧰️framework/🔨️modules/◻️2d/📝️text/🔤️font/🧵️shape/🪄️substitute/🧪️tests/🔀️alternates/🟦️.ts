/** 🔀️ An alternate set yields its first entry, as an independent writer and reader of the table state it. */
import {expect,test} from "bun:test";
import opentype from "opentype.js";
import law from "./🧫️fixtures/🔣️.json";
import {FontFaceAdmissionJob} from "../../../../🟦️.ts";
import {FontLookupPlanJob} from "../../../🟦️.ts";
import {FontSubstitutionJob} from "../../🟦️.ts";
import {fontTestWork} from "../../../../🧪️testing/🟦️.ts";

const limits={maxFontBytes:67108864,maxTables:128,maxGlyphs:65536,maxPoints:1048576,maxContours:65536,maxComponents:262144,maxDepth:32,maxSegments:65536,maxWork:1e9};
const drive=(job:{advance(grant:number,work:ReturnType<typeof fontTestWork>):{done:boolean}})=>{while(!job.advance(4096,fontTestWork(4096)).done){}};
function written():Uint8Array{
  const path=new opentype.Path();path.moveTo(0,0);path.lineTo(500,0);path.lineTo(250,500);path.close();
  const glyphs=[".notdef",...law.glyphs].map((name,index)=>new opentype.Glyph({name,unicode:index?name.codePointAt(0)!:0,advanceWidth:600,path}));
  const font=new opentype.Font({familyName:"Alternates",styleName:"Regular",unitsPerEm:1000,ascender:800,descender:-200,glyphs});
  for(const row of law.alternates)(font as any).substitution.addAlternate("salt",{sub:row.glyph,by:row.set},"latn","dflt");
  return new Uint8Array(font.toArrayBuffer());
}

test("an alternate lookup takes the first entry of its set",()=>{
  const bytes=written(),oracle=opentype.parse(bytes.slice().buffer) as any;
  const admission=new FontFaceAdmissionJob(bytes,limits);drive(admission);const face=admission.result();
  const plan=new FontLookupPlanJob(face,"substitution","latn",["salt"],limits.maxWork);drive(plan);
  const lookups=[...plan.result()];expect(lookups.map(lookup=>lookup.kind)).toEqual([3]);
  const read=(glyph:number)=>{const job=new FontSubstitutionJob(face,lookups[0]!,glyph,limits.maxWork);drive(job);const output=job.result();return output===null?null:[...output];};
  const listed=oracle.substitution.getAlternates("salt","latn","dflt") as {sub:number;by:number[]}[];
  for(const row of law.alternates){expect(listed.find(entry=>entry.sub===row.glyph)!.by).toEqual(row.set);expect(read(row.glyph)).toEqual(row.takes);}
  for(const glyph of law.untouched)expect(read(glyph)).toBeNull();
});
