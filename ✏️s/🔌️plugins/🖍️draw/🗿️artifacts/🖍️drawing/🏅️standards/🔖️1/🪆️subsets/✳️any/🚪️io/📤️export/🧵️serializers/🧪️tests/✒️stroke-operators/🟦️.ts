/** 🧪️ Stroke operator bytes derived from PDF 1.4 and SVG 1.1 semantics, with PDFium and Sharp agreeing on the dash phase. */
import {test,expect} from "bun:test";
import sharp from "sharp";
import rows from "../🧫️fixtures/✒️stroke-operators/🔣️.json";
import {PdfWriteJob} from "../../🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🧵️write/🟦️.ts";
import {pdfPixels} from "../../🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🧵️write/🧪️tests/🔮️oracle/🟦️.ts";
import {SvgWriteJob} from "../../🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🧵️write/🟦️.ts";
import type {ScenePlanRead,ScenePlanNode} from "../../../../../🧬️schema/🎬️scene/🗺️plan-model/🎟️owned/🟦️.ts";
import {bank,close as closeOwner,conserved} from "../../../../../🧬️schema/🎬️scene/🗺️plan-model/🎟️owned/🧪️tests/owned.test.ts";

const limits={viewBox:[0,0,2,1] as [number,number,number,number],maxOutputBytes:65536,maxWork:1e9};
const plan=(stroke:unknown):ScenePlanRead=>({assets:[],nodes:[{id:"line",sourcePath:[0],lockedAncestors:0,groups:[],transform:[1,0,0,1,0,0],visible:true,opacity:1,blendMode:"normal",content:{kind:"path",segments:[{kind:"move",to:[0,0.5]},{kind:"line",to:[2,0.5]}],fillRule:"nonzero",fill:null,stroke}} as unknown as ScenePlanNode]});
function write(job:PdfWriteJob|SvgWriteJob):Buffer{
 const wallet=bank();let done=false;for(let at=0;!done&&at<1e6;at++)done=wallet.run(job as PdfWriteJob,ledger=>(job as PdfWriteJob).advance(4096,ledger),4096).result.done;
 const pages=job.result(),bytes=Buffer.concat(Array.from({length:pages.length},(_,index)=>Buffer.from(pages.at(index)!)));
 const moved=job.intoRetirement();closeOwner(moved.job,wallet);if(moved.output!==null)closeOwner(moved.output,wallet);conserved(wallet);return bytes;
}
for(const row of rows)test(`stroke operators: ${row.name}`,async()=>{
 const pdf=write(new PdfWriteJob(plan(row.stroke),limits)),svg=write(new SvgWriteJob(plan(row.stroke),limits)).toString("utf8");
 expect(pdf.toString("latin1")).toContain(row.pdf);
 expect(svg).toContain(row.svg);
 for(const absent of row.svgAbsent)expect(svg).not.toContain(absent);
 const[actual]=await pdfPixels([pdf]),reference=await sharp(Buffer.from(svg)).resize(2,1).flatten({background:"white"}).ensureAlpha().raw().toBuffer();
 expect([...actual!]).toEqual(row.pixels);
 expect([...reference]).toEqual(row.pixels);
},120000);
