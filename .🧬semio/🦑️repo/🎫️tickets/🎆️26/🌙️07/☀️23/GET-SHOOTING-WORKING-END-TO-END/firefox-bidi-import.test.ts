import {expect,test} from "bun:test";
import Ajv from "ajv";
import vector from "./firefox-import-vectors.json";
import {fileSelectionV1,hasExactAppReadV1,importForestV1} from "./firefox-bidi-import.ts";
import {join} from "node:path";

test("picker routing uses only the requested context and an exact shared reference",()=>{
 const schema={type:"object",required:["context","file","events","expected"],properties:{context:{type:"string"},file:{type:"string"},events:{type:"array"},expected:{type:"object"}},additionalProperties:false};
 expect(new Ajv().validate(schema,vector)).toBe(true);
 expect(fileSelectionV1(vector.events,vector.context,vector.file)).toEqual(vector.expected);
 expect(fileSelectionV1(vector.events,"unknown",vector.file)).toBeNull();
 expect(fileSelectionV1([{method:"input.fileDialogOpened",params:{context:vector.context,multiple:true,element:{sharedId:"picker"}}}],vector.context,vector.file)).toBeNull();
});

test.each([false,true])("import checks the changed preview with native picker mode %s",async(useNativePicker)=>{
 const events:any[]=[],calls:{method:string;params:any}[]=[];
 let clicks=0;
 const browser={events,command:async(method:string,params:any)=>{
  calls.push({method,params});
  if(method==="input.performActions"&&++clicks===2&&!useNativePicker)events.push({method:"input.fileDialogOpened",params:{context:"shooting",element:{sharedId:"picker"},multiple:false}});
  if(method==="script.evaluate"){
   const expression:string=params.expression;
   let value:unknown={x:10,y:12};
   if(expression.includes("?.src"))value="original";
   if(expression.includes("file-array-buffer-load"))value=true;
   if(expression.includes("const asset="))value={asset:true,decoded:true};
   return {type:"success",result:{type:"string",value:JSON.stringify(value)}};
  }
  return {};
 }};
 const file=join(process.cwd(),"🧰️framework/🔨️modules/🖼️assets/🏚️abbau-aufbau/◀️hexagonal-cut-concrete-forest-left.glb");
 await importForestV1(browser,"shooting",file,useNativePicker);
 expect(calls.filter(call=>call.method==="input.performActions")).toHaveLength(useNativePicker?1:2);
 if(useNativePicker){
  expect(calls.some(call=>call.method==="session.subscribe"||call.method==="input.setFiles")).toBe(false);
  expect(calls.some(call=>call.params.expression?.includes("file-array-buffer-load"))).toBe(true);
  return;
 }
 expect(calls.find(call=>call.method==="input.setFiles")?.params).toEqual({context:"shooting",element:{sharedId:"picker"},files:[file]});
 expect(calls.findIndex(call=>call.method==="input.setFiles")).toBeGreaterThan(calls.findIndex(call=>call.method==="session.subscribe"));
});


test("interception selects the captured app input before checking exact bytes and rendered output",async()=>{
 const calls:{method:string;params:any}[]=[],events:any[]=[];
 const file=join(process.cwd(),"🧰️framework/🔨️modules/🖼️assets/🏚️abbau-aufbau/◀️hexagonal-cut-concrete-forest-left.glb");
 const browser={events,command:async(method:string,params:any)=>{
  calls.push({method,params});
  if(method!=="script.evaluate")return {};
  const expression:string=params.expression;
  if(expression.startsWith("document.querySelector"))return {type:"success",result:{type:"node",sharedId:"app-input"}};
  let value:unknown={x:10,y:12};
  if(expression.includes("?.src"))value="original";
  if(expression.includes("prototype.click"))value=true;
  if(expression.includes("file-array-buffer-sha256"))value=true;
  if(expression.includes("captured-picker-cancel"))value=[{kind:"captured-picker-change",detail:[{name:"◀️hexagonal-cut-concrete-forest-left.glb",size:86112}]}];
  if(expression.includes("const asset="))value={asset:true,decoded:true};
  return {type:"success",result:{type:"string",value:JSON.stringify(value)}};
 }};
 await importForestV1(browser,"shooting",file,"intercept");
 const reset=calls.findIndex(call=>call.params.expression?.includes("__semioImportDiagnostics.length=0"));
 const capture=calls.findIndex(call=>call.params.expression?.includes("prototype.click"));
 const click=calls.findIndex(call=>call.method==="input.performActions");
 const lookup=calls.findIndex(call=>call.params.expression?.startsWith("document.querySelector"));
 const selection=calls.findIndex(call=>call.method==="input.setFiles");
 expect(reset).toBeGreaterThanOrEqual(0);
 expect(reset).toBeLessThan(capture);
 expect(calls.filter(call=>call.method==="input.performActions")).toHaveLength(1);
 expect(capture).toBeLessThan(click);
 expect(click).toBeLessThan(lookup);
 expect(lookup).toBeLessThan(selection);
 expect(calls[selection].params).toEqual({context:"shooting",element:{sharedId:"app-input"},files:[file]});
 expect(calls.some(call=>call.method==="session.subscribe")).toBe(false);
 expect(calls.some(call=>call.params.expression?.includes("file-array-buffer-sha256"))).toBe(true);
 expect(calls.some(call=>call.params.expression?.includes("const asset="))).toBe(true);
});


test("the byte oracle requires the captured input change and the matching later Blob digest",()=>{
 const change={kind:"captured-picker-change",detail:[{name:vector.file,size:4}]};
 const digest={kind:"reader-array-buffer-sha256",detail:{bytes:4,sha256:"correct"}};
 expect(hasExactAppReadV1([change,digest],vector.file,4,"correct")).toBe(true);
 expect(hasExactAppReadV1([digest,change],vector.file,4,"correct")).toBe(false);
 expect(hasExactAppReadV1([change,digest],vector.file,4,"wrong")).toBe(false);
 expect(hasExactAppReadV1([change,{kind:"reader-load",detail:{bytes:4}}],vector.file,4,"correct")).toBe(false);
});
