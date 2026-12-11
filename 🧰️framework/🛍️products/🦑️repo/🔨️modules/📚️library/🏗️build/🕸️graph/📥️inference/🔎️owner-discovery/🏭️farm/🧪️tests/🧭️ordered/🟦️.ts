/** 🧭️ Contract: an owner is answered by the first place that can, in the order giant pool when its prior rows are giant, farm, giant pool once after the farm child ended on it, parent; an abort is never swallowed.
 * @see ../../🟨️.mjs */
import {expect,test} from "bun:test";
import {discoverOwnerOrderedV1} from "../../🟨️.mjs";
const run=(input:{priorRows:number;heavy?:"ok"|"fail";farm?:"ok"|"fail";aborted?:boolean})=>{
 const calls:string[]=[],events:string[]=[];
 const answer=(name:string,mode:"ok"|"fail"|undefined)=>mode===undefined?undefined:async()=>{calls.push(name);if(mode==="fail")throw new Error(name+" ended");return name;};
 const heavy=input.heavy===undefined?undefined:async(why:string)=>{calls.push("heavy:"+why);if(input.heavy==="fail")throw new Error("heavy ended");return "heavy";};
 return discoverOwnerOrderedV1({priorRows:input.priorRows,heavyRows:50000,heavy:heavy as never,farm:answer("farm",input.farm) as never,parent:async()=>{calls.push("parent");return "parent";},aborted:()=>input.aborted===true,report:event=>events.push(event.place)}).then(value=>({value,calls,events}),error=>({error:String(error.message),calls,events}));
};
test("a giant owner goes to the giant pool first and to nobody else when it answers",async()=>{expect(await run({priorRows:60000,heavy:"ok",farm:"ok"})).toEqual({value:"heavy",calls:["heavy:rows"],events:[]});});
test("a regular owner goes to the farm",async()=>{expect(await run({priorRows:10,heavy:"ok",farm:"ok"})).toEqual({value:"farm",calls:["farm"],events:[]});});
test("an owner the farm child ended on goes to the giant pool before the parent, once",async()=>{expect(await run({priorRows:0,heavy:"ok",farm:"fail"})).toEqual({value:"heavy",calls:["farm","heavy:farm-ended"],events:["farm"]});});
test("a giant owner whose giant child failed is not retried there after the farm failed too",async()=>{expect(await run({priorRows:60000,heavy:"fail",farm:"fail"})).toEqual({value:"parent",calls:["heavy:rows","farm","parent"],events:["heavy","farm"]});});
test("without a farm and without a giant pool the parent answers",async()=>{expect(await run({priorRows:0})).toEqual({value:"parent",calls:["parent"],events:[]});});
test("an abort is rethrown, not passed on",async()=>{expect(await run({priorRows:0,heavy:"ok",farm:"fail",aborted:true})).toEqual({error:"farm ended",calls:["farm"],events:[]});});
