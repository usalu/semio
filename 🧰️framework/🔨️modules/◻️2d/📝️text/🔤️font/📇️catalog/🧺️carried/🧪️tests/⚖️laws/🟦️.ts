/** ⚖️ The comparisons behind the carried-font tests, free of a test runner so they also run by hand. */
import {FontCatalogAdmissionJob,loadBuiltinFontSources,builtinFontLocations} from "../../../🟦️.ts";
import {CarriedFontAdmissionJob} from "../../🟦️.ts";
import {FontParagraphJob} from "../../../../🧵️run/📄️paragraph/🟦️.ts";
import {UnicodeDataAdmissionJob,loadBuiltinUnicodeSource} from "../../../../🧵️shape/🌐️unicode/🟦️.ts";
import {LineBreakDataAdmissionJob,lineBreakSourceUrl} from "../../../../🧵️shape/🌐️unicode/↩️line-break/🟦️.ts";
import {fontTestWork} from "../../../../🧪️testing/🟦️.ts";
import {RetainedWorkBuffer} from "../../../../../../../🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts";

export type Law={families:{family:string;source:string}[];text:string;width:number;size:number;emoji:string;hostileFont:string};
export type Hostile={name:string;change:string;ends:string;bytes?:number;tag?:string;scalar?:string};
type Read=(url:URL)=>Promise<Uint8Array>;
const limits={maxFontBytes:67108864,maxTables:128,maxGlyphs:262144,maxPoints:1048576,maxContours:65536,maxComponents:262144,maxDepth:32,maxSegments:1048576,maxWork:1e9};

const drive=(job:{advance(grant:number,work:ReturnType<typeof fontTestWork>):{done:boolean}})=>{for(let turn=0;turn<1e7;turn++)if(job.advance(4096,fontTestWork(4096)).done)return;throw Error("font.test-did-not-end");};

async function layout(law:Law,faces:RetainedWorkBuffer<any>,read:Read){
  const unicode=new UnicodeDataAdmissionJob(await loadBuiltinUnicodeSource(source=>read(source.url)));drive(unicode);
  const lines=new LineBreakDataAdmissionJob(await read(lineBreakSourceUrl));drive(lines);
  const job=new FontParagraphJob(law.text,faces,{width:law.width,origin:[0,0],size:law.size,lineHeight:law.size*1.2,tracking:0,alignment:"left"},new RetainedWorkBuffer(40),limits,unicode.result(),lines.result());
  drive(job);
  const result=job.result();
  return{lines:[...result.lines].map(line=>[line.sourceStart,line.sourceEnd,line.width]),glyphs:[...result.glyphs].map(glyph=>[glyph.glyph,glyph.face,glyph.origin[0],glyph.origin[1],glyph.advance]),segments:[...result.segments]};
}
export async function compareCarried(law:Law,row:{family:string;source:string},framework:URL,read:Read){
  const sources=await loadBuiltinFontSources(row.family,source=>read(source.url)),catalog=new FontCatalogAdmissionJob(row.family,sources,limits);drive(catalog);
  const own=sources.find(source=>source.family===row.family&&source.id===row.source)!,copy=new CarriedFontAdmissionJob(own.bytes.slice(),sources.filter(source=>source.family!==row.family),limits);drive(copy);
  return{built:await layout(law,catalog.result(),read),carried:await layout(law,copy.result(),read)};
}
function hostile(row:Hostile,bytes:Uint8Array,glyph:number):Uint8Array{
  if(row.change==="none")return bytes.slice();
  if(row.change==="keep")return bytes.slice(0,row.bytes);
  if(row.change==="half")return bytes.slice(0,bytes.length>>1);
  const copy=bytes.slice(),view=new DataView(copy.buffer),tables=new Map<string,{record:number;offset:number}>();
  for(let index=0;index<view.getUint16(4);index++){const record=12+index*16;tables.set(String.fromCharCode(...copy.subarray(record,record+4)),{record,offset:view.getUint32(record+8)});}
  if(row.change==="length"){view.setUint32(tables.get(row.tag!)!.record+12,copy.length);return copy;}
  const long=view.getInt16(tables.get("head")!.offset+50)===1,loca=tables.get("loca")!.offset,at=tables.get("glyf")!.offset+(long?view.getUint32(loca+glyph*4):view.getUint16(loca+glyph*2)*2);
  view.setInt16(at,-1);view.setUint16(at+10,2);view.setUint16(at+12,glyph);view.setUint16(at+14,0);
  return copy;
}
export async function hostileEnds(law:Law&{hostileFont:string},row:Hostile,framework:URL,read:Read,glyphOf?:(bytes:Uint8Array,scalar:string)=>number):Promise<"refused"|"accepted">{
  const bytes=await read(new URL(law.hostileFont,framework));
  const glyph=row.scalar===undefined?0:(glyphOf??(await import("opentype.js").then(module=>(source:Uint8Array,scalar:string)=>module.default.parse(source.slice().buffer as ArrayBuffer).charToGlyphIndex(scalar))))(bytes,row.scalar);
  const emoji=builtinFontLocations(law.emoji),fallback=await Promise.all(emoji.map(async source=>({family:source.family,id:source.id,bytes:await read(source.url)})));
  try{
    const job=new CarriedFontAdmissionJob(hostile(row,bytes,glyph),fallback,limits);drive(job);
    await layout({...law,text:row.scalar??law.text},job.result(),read);
    return"accepted";
  }catch(error){
    if(String(error).includes("did-not-end"))throw error;
    return"refused";
  }
}
