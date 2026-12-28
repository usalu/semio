import { expect,test } from "bun:test";
import Ajv from "ajv/dist/2020";
import { readFile,writeFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import vectors from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-source-cases.json";
import schema from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-source.schema.json";
const requested=process.env.IFC_EDITION_HARNESS_DIR,sessionPin=process.env.IFC_EDITION_SESSION_SHA256,workerPin=process.env.IFC_EDITION_WORKER_SHA256;
if(!requested||!sessionPin||!workerPin||![sessionPin,workerPin].every(pin=>/^[0-9a-f]{64}$/.test(pin))) throw Error("Explicit IFC_EDITION_HARNESS_DIR, IFC_EDITION_SESSION_SHA256 and IFC_EDITION_WORKER_SHA256 are required");
const directory=resolve(requested);
for(const [file,pin] of [["edition-session.js",sessionPin],["edition-worker.js",workerPin]] as const) {
 const digest=createHash("sha256").update(await readFile(resolve(directory,file))).digest("hex");
 if(digest!==pin) throw Error("Harness pin mismatch: "+file);
}
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
test("earlier-edition source preservation vectors are closed",()=>expect(new Ajv({strict:true}).compile(schema)(vectors)).toBe(true));
for(const row of vectors.cases)test(row.edition+" preserves BOM, CRLF and comments across name/title history and recovery",async()=>{
 const raw=await readFile(row.fixture,"utf8"),pattern=new RegExp("^#"+row.id+"=.+$","m");
 const source="\uFEFF"+raw.replace(/\r?\n/g,"\r\n").replace(pattern,line=>line.replace("'"+row.originalName+"'","/* keep this comment */ '"+row.originalName+"'"));
 const replaceName=(text:string,value:string)=>text.replace(pattern,line=>line.replace("'"+row.originalName+"'",value));
 const nameOnly=replaceName(source,"'Renamed ''east'''"),both=nameOnly.replace("'"+row.originalTitle+"'","'"+vectors.title+"'"),unset=replaceName(source,"$").replace("'"+row.originalTitle+"'","'"+vectors.title+"'");
 const {server,origin}=await serveStaticSite(directory),browser=await chromium.launch();
 try {
  const page=await browser.newPage();await page.goto(origin+"/404.html");
  const result=await page.evaluate(async({edition,source,id,name,title,originalName})=>{
   const {EditionSession}=await import("./edition-session.js");
   const original=new Blob([source],{type:"application/x-ifc"}),session=new EditionSession(edition,original);
   const bytes=async()=>[...new Uint8Array(await (await session.save({})).arrayBuffer())];
   try {
    await session.open({});
    await session.edit({kind:"set",id:BigInt(id),value:originalName},{});
    const same=await bytes();await session.edit({kind:"undo"},{});
    await session.edit({kind:"set",id:BigInt(id),value:name},{});
    await session.edit({kind:"setFileName",value:title},{});
    const edited=await bytes();
    await session.edit({kind:"undo"},{});const undoTitle=await bytes();
    await session.edit({kind:"undo"},{});const undoAll=await bytes();
    await session.edit({kind:"redo"},{});await session.edit({kind:"redo"},{});const redone=await bytes();
    const controller=new AbortController();let sawProgress=false;
    const aborted=await session.readSpatial({signal:controller.signal,progress:event=>{if(event.phase==="spatial-entities"){sawProgress=true;controller.abort();}}}).then(()=>false,()=>true);
    const recovered=await bytes();
    const exportController=new AbortController();let sawExportProgress=false;
    const exportAborted=await session.save({signal:exportController.signal,progress:event=>{if(event.phase==="edition-source-plan"){sawExportProgress=true;exportController.abort();}}}).then(()=>false,()=>true);
    const exportRecovered=await bytes();
    await session.edit({kind:"set",id:BigInt(id),value:null},{});const unset=await bytes();
    await session.edit({kind:"undo"},{});const unsetUndo=await bytes();
    return{same,edited,undoTitle,undoAll,redone,aborted,sawProgress,recovered,exportAborted,sawExportProgress,exportRecovered,unset,unsetUndo};
   } finally {session.close();}
  },{edition:row.edition,source,id:row.id,name:vectors.newName,title:vectors.title,originalName:row.originalName});
  const bytes=(value:string)=>Buffer.from(value,"utf8");
  expect(Buffer.from(result.same)).toEqual(bytes(source));
  expect(Buffer.from(result.edited)).toEqual(bytes(both));
  expect(Buffer.from(result.undoTitle)).toEqual(bytes(nameOnly));
  expect(Buffer.from(result.undoAll)).toEqual(bytes(source));
  expect(Buffer.from(result.redone)).toEqual(bytes(both));
  expect(result.aborted).toBe(true);expect(result.sawProgress).toBe(true);
  expect(Buffer.from(result.recovered)).toEqual(bytes(both));
  expect(result.exportAborted).toBe(true);expect(result.sawExportProgress).toBe(true);
  expect(Buffer.from(result.exportRecovered)).toEqual(bytes(both));
  expect(Buffer.from(result.unset)).toEqual(bytes(unset));
  expect(Buffer.from(result.unsetUndo)).toEqual(bytes(both));
  await writeFile(resolve(import.meta.dirname,"🗑️generated/edition-source-"+row.edition+".ifc"),Buffer.from(result.edited));
 }finally{await browser.close();await closeStaticSite(server);}
},120000);

test("worker refuses malformed UTF-8 on open",async()=>{
 const row=vectors.cases.find(row=>row.edition==="IFC2X3")!,raw=(await readFile(row.fixture,"utf8")).replace("HEADER;","HEADER; /* invalid-byte */"),plain=Buffer.from(raw),at=plain.indexOf("invalid-byte")+3,input=Buffer.concat([plain.subarray(0,at),Buffer.from([255]),plain.subarray(at)]);
 const {server,origin}=await serveStaticSite(directory),browser=await chromium.launch();
 try{
  const page=await browser.newPage();await page.goto(origin+"/404.html");
  const result=await page.evaluate(async({data})=>{
   const {EditionSession}=await import("./edition-session.js"),original=new Blob([new Uint8Array(data)]),session=new EditionSession("IFC2X3",original);
   try{
    return await session.open({}).then(()=>({refused:false,name:""}),failure=>({refused:true,name:failure instanceof Error?failure.name:"unknown"}));
   }finally{session.close();}
  },{data:[...input]});
  expect(result.refused).toBe(true);expect(result.name).toBe("IfcUtf8Error");
 }finally{await browser.close();await closeStaticSite(server);}
},120000);
