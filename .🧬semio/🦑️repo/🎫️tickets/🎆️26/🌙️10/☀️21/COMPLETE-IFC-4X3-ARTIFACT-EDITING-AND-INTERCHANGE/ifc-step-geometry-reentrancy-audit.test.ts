import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const step=await import(pathToFileURL(resolve(root,"🚪️io/step.ts")).href),geometry=await import(pathToFileURL(resolve(root,"🚪️io/geometry.ts")).href);
const fixture=resolve(root,"🧪️fixtures/official/grid-placement.ifc");

test("observer cannot alter the graph used by in-flight geometry via leaked parse references",async()=>{
 const text=await Bun.file(fixture).text();
 const originalPush=Array.prototype.push;
 let leaked:any,armed=false,mutated=false;
 const progress=(event:{phase:string;completed:number;total:number})=>{
  if(event.phase==="parse"&&!armed){
   armed=true;
   Array.prototype.push=function(...items:any[]){
    for(const item of items)if(!leaked&&item&&typeof item==="object"&&item.name==="IFCEXTRUDEDAREASOLID"&&typeof item.id==="bigint")leaked=item;
    return Reflect.apply(originalPush,this,items);
   };
  }
  if(event.phase==="parse"&&event.completed===event.total&&event.total>0)Array.prototype.push=originalPush;
  if(event.phase==="index-entities"&&!mutated&&leaked){
   mutated=true;
   leaked.args[3]={kind:"real",value:{bits:0x4014000000000000n}};
  }
 };
 try{
  const snapshot=await step.parseIfc4x3Step(text);
  const reference=await geometry.extractIfc4x3Triangles(snapshot);
  const oldSnapshot=await step.parseIfc4x3Step(text,{progress});
  const old=await geometry.extractIfc4x3Triangles(oldSnapshot,{progress});
  expect(mutated).toBe(true);
  expect(old).toEqual(reference);
  leaked=undefined;armed=false;mutated=false;
  const next=await geometry.readIfc4x3StepGeometry(text,{progress});
  expect(mutated).toBe(true);
  expect(next.geometry).toEqual(reference);
 }finally{Array.prototype.push=originalPush}
},30000);
