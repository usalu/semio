import {readFile,writeFile} from "node:fs/promises";
import {pathToFileURL} from "node:url";
import {resolve} from "node:path";
import assert from "node:assert/strict";
const load=path=>import(pathToFileURL(resolve(path)));
const {prepareExport}=await load("inspection.ts");
const {prepareSiaBid}=await load("formats/sia-offer.ts");
const {verifyIssue}=await load("issued.ts");
const {verifyBid,assembleBid}=await load("bid-exchange.ts");
const {openArchive}=await load("formats/archive.ts");
const {totals}=await load("model.ts");
const generated=resolve(process.env.T,"🗑️generated");
const doc=JSON.parse(await readFile("🧪️tests/cases.json","utf8")).document;
const template=doc.items[1];
const rates=[0,2.6,8.1];
doc.items=Array.from({length:10000},(_,i)=>({...template,id:"row"+i,code:String(i+1),title:"Test "+i,tax:rates[i%3],price:i%100}));
const {data}=await prepareExport(doc,"siaSet",false,false,undefined,false,undefined,"keepRates");
const request=await verifyIssue(doc,data,undefined,"siaSet");
const issued={format:"siaSet",base:doc,request,source:{name:"R.sia.zip",bytes:data}};
const offer=openArchive(await prepareSiaBid(doc,"sia.zip"));
const parts=[];
for(const rate of rates){
 const original=await offer.readBytes("vat-"+rate.toFixed(2)+".crbx");
 const bytes=rate===2.6?await openArchive(original).readBytes("SIAFILE.e1s"):original;
 const name=rate===2.6?"Glas.e1s":"Bündner.crbx";
 parts.push({bytes,name,rate});
 await writeFile(resolve(generated,rate+"-"+name),bytes);
}
const start=performance.now();
const progress=[];
const bid=await assembleBid(doc,"Andermatt",parts,issued,(n,m)=>progress.push([n,m]));
const finish=performance.now();
assert.deepEqual(progress,[[1,3],[2,3],[3,3]]);
assert.deepEqual(bid.doc,doc);
assert.equal(bid.grossCents,totals(doc).grossCents);
console.log("ms",Math.round(finish-start),"bytes",bid.bytes.length,"amount",bid.grossCents);
await writeFile(resolve(generated,"out.bid.zip"),bid.bytes);
if(process.argv.includes("--verify")){
 const input=await readFile(resolve(generated,"python.bid.zip"));
 const checked=await verifyBid(doc,{name:"python.bid.zip",bytes:input},issued);
 assert.deepEqual(checked.doc,doc);
 console.log("Independent ZIP passed");
}
