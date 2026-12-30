import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {makeFixture} from "./ifc-earlier-private-label-fixture.ts";
const workerPath=resolve(import.meta.dirname,"🗑️generated/ifc-earlier-property-final-a/edition-worker.js");
test("bundled worker inspects IFC4 and IFC2X3 without changing STEP",async()=>{
 const worker=new Worker(pathToFileURL(workerPath).href,{type:"module"});
 const request=(data:unknown)=>new Promise<any>((accept,reject)=>{
  const timer=setTimeout(()=>reject(Error("worker timeout")),5000);
  worker.onmessage=event=>{if(event.data.kind==="progress")return;clearTimeout(timer);accept(event.data);};
  worker.onerror=event=>{clearTimeout(timer);reject(Error(event.message));};worker.postMessage(data);
 });
 try{
  for(const edition of ["IFC4","IFC2X3"] as const){
   const source=await makeFixture(edition),product=edition==="IFC4"?30n:17n;
   const opened=await request({kind:"open",edition,source:new Blob([source]),preview:false,replay:[]});expect(opened.kind).toBe("opened");
   const revision=opened.state.revision,rows=await request({kind:"properties",revision,product,requestId:"q"});
   expect(rows.kind).toBe("properties");expect(rows.rows.find((row:any)=>row.property===9001n).value).toEqual({kind:"label",value:"Reference A"});
   expect((await request({kind:"properties",revision:"stale",product,requestId:"q"})).kind).toBe("error");
   const exported=await request({kind:"export",revision});expect(await exported.file.text()).toBe(source);
  }
 }finally{worker.terminate();}
},15000);

test("bundled worker clones the row boundary and refuses the next row",async()=>{
 const worker=new Worker(pathToFileURL(workerPath).href,{type:"module"});
 const request=(data:unknown)=>new Promise<any>((accept,reject)=>{
  const timer=setTimeout(()=>reject(Error("worker timeout")),5000);
  worker.onmessage=event=>{if(event.data.kind==="progress")return;clearTimeout(timer);accept(event.data);};
  worker.onerror=event=>{clearTimeout(timer);reject(Error(event.message));};worker.postMessage(data);
 });
 try{
  const base=await makeFixture("IFC4");
  for(const size of [4096,4097]){
   const end=base.lastIndexOf("ENDSEC;"),extras=Array.from({length:size-1},(_,i)=>`#${20000+i}=IFCPROPERTYSINGLEVALUE('p',$,IFCLABEL('v'),$);\n`).join(""),members=Array.from({length:size-1},(_,i)=>",#"+(20000+i)).join("");
   const source=(base.slice(0,end)+extras+base.slice(end)).replace("(#9001));",`(#9001${members}));`);
   const opened=await request({kind:"open",edition:"IFC4",source:new Blob([source]),preview:false,replay:[]});
   const result=await request({kind:"properties",revision:opened.state.revision,product:30n,requestId:"q"});
   if(size===4096){expect(result.kind).toBe("properties");expect(result.rows.length).toBe(size);expect(result.rows.every((row:any)=>!row.editable)).toBe(true);}
   else{expect(result.kind).toBe("error");expect(result.message).toBe("ifc.properties.limit");}
  }
 }finally{worker.terminate();}
},15000);
