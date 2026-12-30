import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const step=await import(pathToFileURL(resolve(root,"🚪️io/step.ts")).href),geometry=await import(pathToFileURL(resolve(root,"🚪️io/geometry.ts")).href);
const fixture=resolve(root,"🧪️fixtures/official/grid-placement.ifc");
test("private read preserves real parser and capture budget decisions",async()=>{
 const text=await Bun.file(fixture).text();
 const controls=[...([1,8,16,32,64,128,256,512,1024].map(maxValues=>({maxValues}))),...([1,2,3,4,8,16].map(maxDepth=>({maxDepth}))),...([1,4,16,64].map(maxEntities=>({maxEntities})))];
 const result=async(fn:()=>Promise<any>)=>{try{const x=await fn();return{ok:true,geometry:x}}catch(error){return{ok:false,code:(error as {code?:string})?.code}}};
 for(const control of controls){
  const before=await result(async()=>geometry.extractIfc4x3Triangles(await step.parseIfc4x3Step(text,control),control));
  const after=await result(async()=>(await geometry.readIfc4x3StepGeometry(text,control)).geometry);
  expect(after).toEqual(before);
 }
},30000);
