import {expect,test} from "bun:test";
import Ajv from "ajv";
import vector from "./firefox-import-vectors.json";
import {fileSelectionV1,importForestV1} from "./firefox-bidi-import.ts";
import {join} from "node:path";

test("picker routing uses only the requested context and an exact shared reference",()=>{
 const schema={type:"object",required:["context","file","events","expected"],properties:{context:{type:"string"},file:{type:"string"},events:{type:"array"},expected:{type:"object"}},additionalProperties:false};
 expect(new Ajv().validate(schema,vector)).toBe(true);
 expect(fileSelectionV1(vector.events,vector.context,vector.file)).toEqual(vector.expected);
 expect(fileSelectionV1(vector.events,"unknown",vector.file)).toBeNull();
 expect(fileSelectionV1([{method:"input.fileDialogOpened",params:{context:vector.context,multiple:true,element:{sharedId:"picker"}}}],vector.context,vector.file)).toBeNull();
});

test("import uses pointer actions and the browser-reported picker before checking the changed preview",async()=>{
 const events:any[]=[],calls:{method:string;params:any}[]=[];
 let clicks=0;
 const browser={events,command:async(method:string,params:any)=>{
  calls.push({method,params});
  if(method==="input.performActions"&&++clicks===2)events.push({method:"input.fileDialogOpened",params:{context:"shooting",element:{sharedId:"picker"},multiple:false}});
  if(method==="script.evaluate"){
   const expression:string=params.expression;
   const value=expression.includes("document.querySelector(\".semio-icon-render-host img\")?.src")?"original":expression.includes("const asset=")?{asset:true,decoded:true}:{x:10,y:12};
   return {type:"success",result:{type:"string",value:JSON.stringify(value)}};
  }
  return {};
 }};
 const file=join(process.cwd(),"🧰️framework/🔨️modules/🖼️assets/🏚️abbau-aufbau/◀️hexagonal-cut-concrete-forest-left.glb");
 await importForestV1(browser,"shooting",file);
 expect(calls.filter(call=>call.method==="input.performActions")).toHaveLength(3);
 expect(calls.find(call=>call.method==="input.setFiles")?.params).toEqual({context:"shooting",element:{sharedId:"picker"},files:[file]});
 expect(calls.findIndex(call=>call.method==="input.setFiles")).toBeGreaterThan(calls.findIndex(call=>call.method==="session.subscribe"));
});
