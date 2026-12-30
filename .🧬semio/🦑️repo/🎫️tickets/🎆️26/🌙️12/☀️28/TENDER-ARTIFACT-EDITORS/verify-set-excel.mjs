import { readFile,writeFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
const load=path=>import(pathToFileURL(resolve(path)));
const {prepareExport}=await load("inspection.ts");
const {prepareSiaBid}=await load("formats/sia-offer.ts");
const {verifyIssue}=await load("issued.ts");
const {verifyBid}=await load("bid-exchange.ts");
const {bidReport}=await load("formats/bid-report.ts");
const doc=JSON.parse(await readFile("🧪️tests/cases.json","utf8")).document;
const sample=JSON.parse(await readFile("🧪️tests/sia-set-comparison.json","utf8"));
doc.items.filter(r=>r.kind==="item").forEach((r,i)=>r.tax=sample.rates[i]);
const {data}=await prepareExport(doc,"siaSet",false,false,undefined,false,undefined,"keepRates");
const request=await verifyIssue(doc,data,undefined,"siaSet");
const quoted=structuredClone(doc);
quoted.items.filter(r=>r.kind==="item").forEach((r,i)=>r.price=sample.prices[i]);
const bytes=await prepareSiaBid(quoted,"sia.zip");
const offer=await verifyBid(doc,{name:sample.response,bytes},{format:"siaSet",base:doc,request,source:{name:sample.request,bytes:data}});
for (const de of [true,false]){
 const book=bidReport(doc,[offer],de,{format:"siaSet",title:"Wallis",request},12);
 await writeFile(resolve(process.env.T,"🗑️generated",de?"de.xlsx":"en.xlsx"),book);
}
