import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const {parseIfc4x3Step}=await import(pathToFileURL(resolve(root,"🚪️io/step.ts")).href);
test("observer can change an already-emitted parser record before a later graph freeze",async()=>{
 const text=await Bun.file(resolve(root,"🧪️fixtures/official/grid-placement.ifc")).text();
 const originalPush=Array.prototype.push;let leaked:any,armed=false,mutated=false;
 const progress=(event:{phase:string})=>{
  if(event.phase==="parse"&&!armed){armed=true;Array.prototype.push=function(...items:any[]){for(const item of items)if(!leaked&&item&&typeof item==="object"&&item.name==="IFCEXTRUDEDAREASOLID"&&typeof item.id==="bigint")leaked=item;return Reflect.apply(originalPush,this,items)}}
  if(leaked&&!mutated&&event.phase==="parse-values"){mutated=true;leaked.args[3]={kind:"real",value:{bits:0x4014000000000000n}}}
 };
 try{
  const snapshot=await parseIfc4x3Step(text,{batchSize:1,progress});
  expect(mutated).toBe(true);
  const target=snapshot.entities.find((e:any)=>e.id===leaked.id);
  expect(target.args[3].value.bits).toBe(0x4014000000000000n);
  expect(target).toBe(leaked);
 }finally{Array.prototype.push=originalPush}
},30000);
