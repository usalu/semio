import assert from 'node:assert/strict';
import {pathToFileURL} from 'node:url';
import {readFile} from 'node:fs/promises';
const local=pathToFileURL(process.cwd()+'/');
const {sourceIndex}=await import(new URL('commercial-source.ts',local));
const {commercialRows}=await import(new URL('commercial-print.ts',local));
const {commercialXml}=await import(new URL('formats/commercial-xml.ts',local));
const {commercialPdf}=await import(new URL('formats/commercial-pdf.ts',local));
const {readPdfFiles}=await import(new URL('formats/pdf-files.ts',local));
const {writeXml}=await import(new URL('formats/xml.ts',local));
const bill=JSON.parse(await readFile('🧪️tests/cases.json','utf8')).document;
const item=bill.items[1];
bill.items=Array.from({length:10000},(_,i)=>({...item,id:'i'+i,title:'Position '+i,code:String(i+1).padStart(5,"0")}));
const xml=writeXml(bill,'gaeb','82');
const file={name:"groß.x82",bytes:new TextEncoder().encode(xml)};
const begin=performance.now();
const report=commercialXml(xml),indexed=performance.now();
const filter=sourceIndex(report,true),ready=performance.now();
const result=filter('item','money','10000');
assert.ok(result.length);
const found=performance.now();
const rows=commercialRows(report,true);
const prepared=performance.now();
assert.equal(rows.rows.length,report.fields.length);
const pdf=commercialPdf(report,true,file),printed=performance.now();
const [input]=await readPdfFiles(pdf);
assert.deepEqual(input.bytes,file.bytes);
console.log({fields:report.fields.length,parse:indexed-begin,index:ready-indexed,filter:found-ready,prepare:prepared-found,print:printed-prepared,bytes:pdf.length});
const {publishTerms}=await import(new URL('formats/commercial-output.ts',local));
const {readCommercialLayout}=await import(new URL('formats/commercial-layout.ts',local));

const {createServer}=await import("node:http");
const {join,basename}=await import("node:path");
const {spawn}=await import("node:child_process");
const {ROOT,T}=process.env;
async function check(){
 try{
 const {openPdf}=await import("./pdf-renderer.js");
 const response=await fetch("./source.pdf");
 const signal=new AbortController().signal;
 const data=await openPdf(new Uint8Array(await response.arrayBuffer()),signal);
 void fetch("./opened-"+data.pages+"-"+document.visibilityState);requestAnimationFrame(()=>fetch("./frame")); const canvas=document.createElement("canvas");document.body.appendChild(canvas);
 const text=await data.render(data.pages,canvas,528,0,signal);
 const values=[data.pages,canvas.width,canvas.height,text.includes("9999")];
 void fetch("./rendered");await data.close();
 webkit.messageHandlers.result.postMessage(values);
 }catch(e){webkit.messageHandlers.result.postMessage([String(e)])}
}
const server=createServer(async(req,res)=>{
 const file=basename(req.url);
 console.log(req.url);
 if(!file)return res.writeHead(200,{"content-type":"text/html"}).end('<script src="run.js"></script>');
 if(file==="source.pdf")return res.writeHead(200,{"content-type":"application/pdf"}).end(pdf);
 if(file==="run.js")return res.writeHead(200,{"content-type":"text/javascript"}).end("("+check.toString()+")()");
 if(file.startsWith("opened")||file==="frame"||file==="rendered")return res.writeHead(204).end();if(!["pdf-renderer.js","pdf-worker.js"].includes(file))return res.writeHead(404).end();
 res.writeHead(200,{"content-type":"text/javascript"}).end(await readFile(join(ROOT,"../tender.semio-tech.com",file)));
});
await new Promise(r=>server.listen(0,"127.0.0.1",r));
const proc=spawn("swift",[join(T,"verify-commercial-webkit.swift"),"http://127.0.0.1:"+server.address().port+"/"],{stdio:['ignore','pipe','inherit']});
let output='';for await(const chunk of proc.stdout)output+=chunk;
server.close();console.log(output);
if(!output.startsWith("["))throw Error("No WebKit renderer result");const [pages,width,height,last]=JSON.parse(output);
assert.ok(pages>1000&&width>0&&height>0&&last);
