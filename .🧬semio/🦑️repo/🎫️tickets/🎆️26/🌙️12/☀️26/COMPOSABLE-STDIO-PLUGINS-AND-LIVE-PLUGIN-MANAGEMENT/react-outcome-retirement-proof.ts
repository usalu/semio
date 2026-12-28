import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
const relative="../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts";
const source=await readFile(new URL(relative,import.meta.url),"utf8");
const first=source.indexOf("    dispose: () => {",source.indexOf("function createKernelHandle("));
const last=source.indexOf("\n    },",first);
assert(first>0&&last>first);
const member=source.slice(first,last+"\n    }".length);
const js=new Bun.Transpiler({loader:"ts"}).transformSync("return ({"+member+"}).dispose;");
const create=new Function("state","actorIdByInstance","handle","retireRequestActor","turnOutcomes",js);
for(const refuse of [false,true]){
 const error=Error("synthetic retirement refusal");
 let requested=0,settled=0,completed=0;
 const dispose=create({},new Map([[1,"actor"]]),{destroyApp:async()=>{settled++;if(refuse)throw error}},async()=>{requested++},{complete(){completed++;}});
 const result=dispose();
 assert.equal(dispose(),result);
 if(refuse)await assert.rejects(result,reason=>reason instanceof AggregateError&&reason.errors[0]===error);
 else await result;
 assert.equal(requested,1);
 assert.equal(settled,1);
 assert.equal(completed,1);
}
console.log("Passed successful and rejected disposal against the actual React kernel handle body.");
