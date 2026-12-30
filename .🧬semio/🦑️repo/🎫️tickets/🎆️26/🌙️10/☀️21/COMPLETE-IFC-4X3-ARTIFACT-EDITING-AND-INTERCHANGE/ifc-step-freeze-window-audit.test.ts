import {expect,test} from "bun:test";
import {resolve} from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),step=await import(root+"/🚪️io/step.ts"),geometry=await import(root+"/🚪️io/geometry.ts");
test("a cooperative post-parse freeze can yield before a leaked nested record is immutable",async()=>{
 const text=await Bun.file(resolve(root,"🧪️fixtures/official/grid-placement.ifc")).text(),before=await geometry.extractIfc4x3Triangles(await step.parseIfc4x3Step(text));
 const push=Array.prototype.push;let leaked:any,armed=false,mutated=false;
 const progress=(event:{phase:string;completed:number;total:number})=>{
  if(event.phase==="parse"&&!armed){armed=true;Array.prototype.push=function(...items:any[]){for(const item of items)if(!leaked&&item&&typeof item==="object"&&item.name==="IFCEXTRUDEDAREASOLID"&&typeof item.id==="bigint")leaked=item;return Reflect.apply(push,this,items)}}
  if(event.phase==="parse"&&event.completed===event.total&&event.total>0)Array.prototype.push=push;
  if(event.phase==="audit-freeze"&&!mutated&&leaked){mutated=true;leaked.args[3]={kind:"real",value:{bits:0x4014000000000000n}}}
 };
 try{
  const after=await geometry.readIfc4x3StepGeometry(text,{progress});
  expect(mutated).toBe(true);
  expect(Object.isFrozen(leaked)).toBe(true);
  expect(after.geometry).toEqual(before);
 }finally{Array.prototype.push=push}
},30000);
