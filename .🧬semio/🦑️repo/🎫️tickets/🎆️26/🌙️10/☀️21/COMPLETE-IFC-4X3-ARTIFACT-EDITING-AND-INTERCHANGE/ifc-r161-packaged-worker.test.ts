import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { makeFixture } from "./ifc-earlier-private-label-fixture.ts";

const workerPath=process.env.IFC_PACKAGED_WORKER;
const workerPin=process.env.IFC_PACKAGED_WORKER_SHA256;
if(!!workerPath!==!!workerPin)throw Error("Provide both a packaged worker and its inventory hash");
const path=resolve(workerPath??resolve(import.meta.dirname,"🗑️generated/ifc-earlier-text-r161-a/edition-worker.js"));
const pinned=workerPin??"a775aa9f8f2a8477421b85aeaf7e0ec36ff15712eef07c7006ada2b12bf19428";
const sha=(v:Uint8Array)=>createHash("sha256").update(v).digest("hex");

for(const edition of ["IFC4","IFC2X3"] as const) test(`pinned packaged worker ${edition}`,async()=>{
 expect(sha(await Bun.file(path).bytes())).toBe(pinned);
 const worker=new Worker(pathToFileURL(path).href,{type:"module"});
 const send=(data:unknown)=>new Promise<any>((accept,reject)=>{
  const timer=setTimeout(()=>reject(Error("worker timeout")),15000);
  worker.onmessage=e=>{if(e.data.kind==="progress")return;clearTimeout(timer);accept(e.data);};
  worker.onerror=e=>{clearTimeout(timer);reject(Error(e.message));};worker.postMessage(data);
 });
 try{
  const product=edition==="IFC4"?30n:17n,tuple={product,set:9002n,relation:9003n,property:9001n};
  const base=(await makeFixture(edition)).replace("IFCLABEL('Reference A')","IFCTEXT('Before')");
  const extra="#9021=IFCPROPERTYSINGLEVALUE('Label',$,IFCLABEL('Old'),$);\n#9022=IFCPROPERTYSINGLEVALUE('Bool',$,IFCBOOLEAN(.F.),$);\n#9023=IFCPROPERTYSINGLEVALUE('Int',$,IFCINTEGER(3),$);\n";
  const i=base.lastIndexOf("ENDSEC;"),source=(base.slice(0,i)+extra+base.slice(i)).replace("(#9001));","(#9001,#9021,#9022,#9023));"),blob=new Blob([source]);
  let opened=await send({kind:"open",edition,source:blob,preview:false,replay:[]});expect(opened.kind).toBe("opened");let revision=opened.state.revision;
  const edits=[{kind:"setPrivateLabel",...tuple,property:9021n,value:"Changed"},{kind:"setPrivateScalar",...tuple,property:9022n,value:{kind:"boolean",value:true}},{kind:"setPrivateScalar",...tuple,property:9023n,value:{kind:"integer",value:"9007199254740993"}},{kind:"setPrivateScalar",...tuple,value:{kind:"text",value:"Line 1\nO'Brien 😃"}}];
  for(const edit of edits){const r=await send({kind:"edit",revision,edit});expect(r.kind).toBe("edited");revision=r.state.revision;}
  const exportAt=async(rev:string)=>await (await send({kind:"export",revision:rev})).file.text();
  const expected=source.replace("IFCLABEL('Old')","IFCLABEL('Changed')").replace("IFCBOOLEAN(.F.)","IFCBOOLEAN(.T.)").replace("IFCINTEGER(3)","IFCINTEGER(9007199254740993)").replace("IFCTEXT('Before')","IFCTEXT('Line 1\\X2\\000A\\X0\\O''Brien \\X4\\0001F603\\X0\\')");
  expect(await exportAt(revision)).toBe(expected);
  opened=await send({kind:"open",edition,source:blob,preview:false,replay:edits});expect(opened.kind).toBe("opened");revision=opened.state.revision;expect(await exportAt(revision)).toBe(expected);
  for(let n=0;n<edits.length;n++){const r=await send({kind:"edit",revision,edit:{kind:"undo"}});expect(r.kind).toBe("edited");revision=r.state.revision;}expect(await exportAt(revision)).toBe(source);
  for(let n=0;n<edits.length;n++){const r=await send({kind:"edit",revision,edit:{kind:"redo"}});expect(r.kind).toBe("edited");revision=r.state.revision;}expect(await exportAt(revision)).toBe(expected);
  const text=(value:string)=>({kind:"setPrivateScalar",...tuple,value:{kind:"text",value}});
  const r=await send({kind:"edit",revision,edit:text("x".repeat(32767))});expect(r.kind).toBe("edited");revision=r.state.revision;const boundary=await exportAt(revision);expect(boundary).toBe(expected.replace("IFCTEXT('Line 1\\X2\\000A\\X0\\O''Brien \\X4\\0001F603\\X0\\')",`IFCTEXT('${"x".repeat(32767)}')`));
  for(const value of ["x".repeat(32768),"'".repeat(16384)]){expect((await send({kind:"edit",revision,edit:text(value)})).kind).toBe("error");expect(await exportAt(revision)).toBe(boundary);}
  const shared=(await makeFixture(edition,"property-shared")).replace("IFCLABEL('Reference A')","IFCTEXT('Before')");opened=await send({kind:"open",edition,source:new Blob([shared]),preview:false,replay:[]});expect(opened.kind).toBe("opened");revision=opened.state.revision;expect((await send({kind:"edit",revision,edit:text("No")})).kind).toBe("error");expect(await exportAt(revision)).toBe(shared);
 }finally{worker.terminate();}
},90000);
