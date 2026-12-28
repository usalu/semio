/** 🔏️ One committed SHA-256 per PDF case and writer, split into header, objects and cross-reference tail so a change names its first object.
 * `SEMIO_RECORD_PDF_DIGESTS=1` adds missing records and never replaces one. The two writers keep separate records: their byte equality is not a contract. */
import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {readFileSync,writeFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import paints from "../🧫️fixtures/🖼️paints-masks-effects.json";
import geometry from "../🧫️fixtures/🔏️digest-cases.json";
import strokes from "../../../../../../../🧪️tests/🧫️fixtures/✒️stroke-operators/🔣️.json";
import {PdfWriteJob} from "../../🟦️.ts";
import {stock} from "../../../../../../../../../../🧬️schema/🎬️scene/🎨️paint/🧪️tests/🎟️funding/🟦️.ts";
import type {ScenePlanRead,ScenePlanNode} from "../../../../../../../../../../🧬️schema/🎬️scene/🗺️plan-model/🎟️owned/🟦️.ts";

type Part=[label:string,sha256:string];
type Digest={sha256:string;parts:Part[]};
type Records={writers:Record<"typescript"|"rust",Record<string,Digest>>};
type Case={key:string;source:ScenePlanRead;viewBox:[number,number,number,number];maxOutputBytes:number};
const file=fileURLToPath(new URL("../🧫️fixtures/🔏️digests.json",import.meta.url));
const recording=process.env.SEMIO_RECORD_PDF_DIGESTS==="1";
const records=():Records=>JSON.parse(readFileSync(file,"utf8"));
const sha256=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");

type Shapes={viewBox:number[];cases:any[]};
const shapes=(prefix:string,law:Shapes):Case[]=>law.cases.map((row:any):Case=>({key:`${prefix}/${row.name}`,viewBox:law.viewBox as [number,number,number,number],maxOutputBytes:4194304,source:{
 assets:row.assets.map((asset:any)=>({id:asset.id,image:{width:asset.width,height:asset.height,pixels:Uint8Array.from(asset.pixels)}})),
 nodes:row.nodes.map((node:any,index:number)=>({id:node.id,sourcePath:[index],lockedAncestors:0,groups:node.groups,transform:node.transform,visible:true,opacity:node.opacity,blendMode:node.blendMode,content:{kind:"path",segments:node.segments,fillRule:node.fillRule??"nonzero",fill:node.fill,stroke:node.stroke}}) as unknown as ScenePlanNode),
}}));

const cases:Case[]=[
 ...shapes("paints",paints),
 ...shapes("geometry",geometry),
 ...strokes.map((row:any):Case=>({key:`stroke/${row.name}`,viewBox:[0,0,2,1],maxOutputBytes:65536,source:{assets:[],nodes:[{id:"line",sourcePath:[0],lockedAncestors:0,groups:[],transform:[1,0,0,1,0,0],visible:true,opacity:1,blendMode:"normal",content:{kind:"path",segments:[{kind:"move",to:[0,0.5]},{kind:"line",to:[2,0.5]}],fillRule:"nonzero",fill:null,stroke:row.stroke}} as unknown as ScenePlanNode]}})),
];

function write({source,viewBox,maxOutputBytes}:Case):Buffer{
 const job=new PdfWriteJob(source,{viewBox,maxOutputBytes,maxWork:1e9});
 let done=false;for(let at=0;!done&&at<1e6;at++)done=job.advance(4096,stock(4096)).done;expect(done).toBe(true);
 const pages=job.result();return Buffer.concat(Array.from({length:pages.length},(_,index)=>Buffer.from(pages.at(index)!)));
}

/** 🧩️ Cuts one file at the offsets its own cross-reference table states. */
function split(bytes:Buffer):{label:string;bytes:Buffer}[]{
 const text=bytes.toString("latin1"),xref=Number(/startxref\n(\d+)\n%%EOF\n$/.exec(text)![1]),header=/^xref\n0 (\d+)\n/.exec(text.slice(xref))!,first=xref+header[0].length;
 const objects=Array.from({length:Number(header[1])},(_,id)=>({id,row:text.slice(first+id*20,first+id*20+20)})).filter(entry=>entry.row[17]==="n").map(entry=>({id:entry.id,at:Number(entry.row.slice(0,10))})).sort((a,b)=>a.at-b.at);
 return[{label:"header",bytes:bytes.subarray(0,objects[0]!.at)},...objects.map((object,index)=>({label:`object ${object.id}`,bytes:bytes.subarray(object.at,objects[index+1]?.at??xref)})),{label:"xref and trailer",bytes:bytes.subarray(xref)}];
}

test("PDF digest records name only existing cases",()=>{
 const known=new Set(cases.map(entry=>entry.key)),stored=records().writers.typescript;
 expect(Object.keys(stored).filter(key=>!known.has(key))).toEqual([]);
});

for(const entry of cases)test(`PDF bytes are unchanged: ${entry.key}`,()=>{
 const bytes=write(entry);expect(write(entry)).toEqual(bytes);
 const premise=geometry.cases.find(row=>`geometry/${row.name}`===entry.key);
 for(const wanted of premise?.contains??[])expect(bytes.toString("latin1")).toContain(wanted);
 for(const absent of premise?.absent??[])expect(bytes.toString("latin1")).not.toContain(absent);
 const pieces=split(bytes),actual:Digest={sha256:sha256(bytes),parts:pieces.map((piece):Part=>[piece.label,sha256(piece.bytes)])};
 for(const piece of pieces)expect(piece.bytes.toString("latin1").split("stream\n")[0]).not.toMatch(/\/(ID|Info|CreationDate|ModDate)\b/);
 const data=records(),stored=data.writers.typescript[entry.key];
 if(!stored){
  if(!recording)throw Error(`No PDF digest record for "${entry.key}". Record it once with SEMIO_RECORD_PDF_DIGESTS=1.`);
  data.writers.typescript[entry.key]=actual;writeFileSync(file,JSON.stringify(data,null,1)+"\n");console.log(`recorded PDF digest: ${entry.key}`);return;
 }
 const at=Array.from({length:Math.max(stored.parts.length,actual.parts.length)},(_,index)=>index).find(index=>stored.parts[index]?.[0]!==actual.parts[index]?.[0]||stored.parts[index]?.[1]!==actual.parts[index]?.[1]);
 if(at!==undefined)throw Error(`PDF bytes changed in "${entry.key}": first differing part is ${actual.parts[at]?.[0]??"missing"}, recorded as ${stored.parts[at]?.[0]??"absent"}.\n${pieces[at]?.bytes.subarray(0,400).toString("latin1")??""}`);
 expect(actual.sha256).toBe(stored.sha256);
},120000);
