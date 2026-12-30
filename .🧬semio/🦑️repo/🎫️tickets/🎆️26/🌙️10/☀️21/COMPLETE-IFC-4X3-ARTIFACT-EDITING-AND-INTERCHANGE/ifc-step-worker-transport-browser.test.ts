import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
const dir=resolve(process.env.IFC_POC_TEST_DIR!),pin=process.env.IFC_POC_TEST_MANIFEST!;
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const {parseIfc4x3Step}=await import(root+"/🚪️io/step.ts"),{extractIfc4x3Triangles}=await import(root+"/🚪️io/geometry.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const hash=(text:string)=>createHash("sha256").update(text).digest("hex"),encode=(value:any)=>JSON.stringify(value,(_key,v)=>typeof v==="bigint"?v.toString()+"n":v);

test("native edition worker owns the parsed graph through preview and returns an independent clone",async()=>{
 expect((await inspectStandaloneIfcPages(dir)).sha256).toBe(pin);
 const text=await Bun.file(resolve(root,"🧪️fixtures/official/grid-placement.ifc")).text(),snapshot=await parseIfc4x3Step(text);
 const baseline={snapshot,geometry:await extractIfc4x3Triangles(snapshot)};
 const {server,origin}=await serveStaticSite(dir),browser=await chromium.launch();
 try{
  const page=await browser.newPage();await page.goto(origin);
  const actual=await page.evaluate(async(source:string)=>{
   const push=Array.prototype.push;let leaked=0;
   Array.prototype.push=function(...items:any[]){for(const item of items)if(item&&typeof item==="object"&&item.name==="IFCEXTRUDEDAREASOLID"&&typeof item.id==="bigint")leaked++;return Reflect.apply(push,this,items)};
   const worker=new Worker(new URL("./edition-worker.js?v=transport-audit",location.href),{type:"module"}),phases:string[]=[];
   const start=performance.now();let readyMs=0;
   try{return await new Promise<any>((resolve,reject)=>{
    const timer=setTimeout(()=>reject(Error("worker timeout")),20000);
    worker.onerror=e=>{clearTimeout(timer);reject(Error(e.message))};
    worker.onmessage=({data})=>{
     if(data.kind==="detect-ready"){readyMs=performance.now()-start;worker.postMessage({kind:"ifc4x3-preview",source});return}
     if(data.kind==="progress"){phases.push(data.phase);return}
     if(data.kind==="ifc4x3-error"||data.kind==="error"){clearTimeout(timer);reject(Error(data.message));return}
     if(data.kind!=="ifc4x3-preview"){clearTimeout(timer);reject(Error("unexpected worker response"));return}
     clearTimeout(timer);
     const result=JSON.stringify({snapshot:data.snapshot,geometry:data.geometry},(_key,value)=>typeof value==="bigint"?value.toString()+"n":value);
     resolve({encoded:result,leaked,phases,readyMs,totalMs:performance.now()-start,entities:data.snapshot.entities.length,meshes:data.geometry.artifact?.length??0});
    };
    worker.postMessage({kind:"detect-ready"});
   })}finally{worker.terminate();Array.prototype.push=push}
  },text);
  expect(actual.entities).toBe(snapshot.entities.length);expect(actual.meshes).toBeGreaterThan(0);
  expect(actual.leaked).toBe(0);expect(actual.phases).toContain("parse");expect(actual.phases).toContain("native-shape");
  expect(hash(actual.encoded)).toBe(hash(encode(baseline)));
  console.log(JSON.stringify({entities:actual.entities,meshes:actual.meshes,leaked:actual.leaked,phases:[...new Set(actual.phases)],readyMs:actual.readyMs,totalMs:actual.totalMs,resultBytes:Buffer.byteLength(actual.encoded),resultSha256:hash(actual.encoded)}));
 }finally{await browser.close();await closeStaticSite(server)}
},60000);
