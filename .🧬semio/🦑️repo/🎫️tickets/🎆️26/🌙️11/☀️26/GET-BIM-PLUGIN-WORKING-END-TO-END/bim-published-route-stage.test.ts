import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import ts from "typescript";
import {JSDOM} from "jsdom";
import {publishedModuleUrl} from "@semio-tech/framework/assets/published-page";

const g=join(import.meta.dirname,"🗑️generated"),hash=(b:Uint8Array)=>Bun.SHA256.hash(b,"hex");
const cases=[
 ["bim-route-ifc-499845748a8eb4148687.json","499845748a8eb4148687d2d286bd5443135972824f93a1158f5c9f9d35f7dea7","bim-release-review-r09-ifc-9b1f5bbd5b0c32e7c70e.json",110],
 ["bim-route-lturn-5a6ca2777def51351f38.json","5a6ca2777def51351f383296cdfb613d4e170d5a6d3969baac9f5021219087ee","bim-unselected-lturn-storey-a40ad4caaac7f3a36cb4.json",117],
] as const;

test("both unselected compositions retain their parent and contain the six exact parseable objects",async()=>{
 for(const [file,pin,parent,count] of cases){
  const bytes=await readFile(join(g,file));expect(hash(bytes)).toBe(pin);
  const review=JSON.parse(bytes.toString()),base=JSON.parse((await readFile(join(g,parent))).toString());
  expect(review.changes.slice(0,count)).toEqual(base.changes);expect(review.changes.length).toBe(count+6);
  for(const row of review.changes.slice(count)){
   const content=await readFile(join(g,"sheet-objects",row.after));expect(hash(content)).toBe(row.after);
   const result=ts.transpileModule(content.toString(),{reportDiagnostics:true,compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext}});
   expect((result.diagnostics??[]).filter(d=>d.category===ts.DiagnosticCategory.Error)).toEqual([]);
  }
  const texts=await Promise.all(review.changes.slice(count).map(async (row:any)=>(await readFile(join(g,"sheet-objects",row.after))).toString()));
  expect(texts[3]).toContain("publishedModuleUrl(provided.moduleUrl(pluginId))");
  expect(texts[3]).toContain("publishedModuleUrl(provided.extensionModuleUrl(pluginId))");
  expect(texts[4]).toContain("moduleUrl: publishedModuleUrl(moduleUrl)");
  expect(texts[5]).toContain("moduleUrl = publishedModuleUrl(moduleUrl)");
 }
});

test("root deployment and external-origin modules retain their absolute identity",()=>{
 const page=new JSDOM('<meta name="semio-runtime-base" content="/"><meta name="semio-runtime-assets" content=\'["/plugins/"]\'>',{url:"https://preview.example/"}).window;
 const saved=new Map(["document","location"].map(key=>[key,Object.getOwnPropertyDescriptor(globalThis,key)]));
 try{
  Object.defineProperty(globalThis,"document",{configurable:true,value:page.document});Object.defineProperty(globalThis,"location",{configurable:true,value:page.location});
  for(const url of ["https://preview.example/plugins/bim.mjs?rev=2","https://elsewhere.example/plugins/bim.mjs"])expect(publishedModuleUrl(url)).toBe(url);
 }finally{for(const [key,d] of saved){if(d)Object.defineProperty(globalThis,key,d);else Reflect.deleteProperty(globalThis,key)}page.close()}
});

test("staged frozen Shell catalog propagates scoped plugin and extension URLs into its planner",async()=>{
 const bytes=await readFile(join(g,"sheet-objects","4b1f4d1373c37c1f1e3e4e4d501de6ff46167ae1ab69c226a778f26212982bcd"));
 const compiled=ts.transpileModule(bytes.toString(),{compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.CommonJS}}).outputText;
 const exports:Record<string,any>={},seen:string[]=[];
 class Planner {constructor(c:any){seen.push(c.moduleUrl("x"),c.extensionModuleUrl("y"))}finish(){return {plugins:[{}],dependencyErrors:[]}}}
 const require=(name:string)=>name==="@semio-tech/framework/assets/published-page"?{publishedModuleUrl}:name==="@semio-tech/framework"?{PlaygroundBootPlanner:Planner}:({});
 new Function("require","exports",compiled)(require,exports);
 const page=new JSDOM("",{url:"https://preview.example/"}).window;
 for(const [name,content] of [["semio-runtime-base","/release/"],["semio-runtime-assets",JSON.stringify(["/plugins/"])]]){const meta=page.document.createElement("meta");meta.name=name;meta.content=content;page.document.head.append(meta)}
 const saved=new Map(["document","location"].map(key=>[key,Object.getOwnPropertyDescriptor(globalThis,key)]));
 try{
  Object.defineProperty(globalThis,"document",{configurable:true,value:page.document});Object.defineProperty(globalThis,"location",{configurable:true,value:page.location});
  const provided={moduleUrl:()=>"https://preview.example/plugins/x.mjs",extensionModuleUrl:()=>"https://cdn.example/plugins/y.mjs"};
  const result=exports.resolveFrameworkOsCatalogConfigurationV1({admit:()=>({targets:[{}]}),catalogOf:()=>provided},{},undefined,{});
  expect(seen).toEqual(["https://preview.example/release/plugins/x.mjs","https://cdn.example/plugins/y.mjs"]);
  expect(result.catalog.moduleUrl("x")).toBe(seen[0]);
 }finally{for(const [key,d] of saved){if(d)Object.defineProperty(globalThis,key,d);else Reflect.deleteProperty(globalThis,key)}page.close()}
});
