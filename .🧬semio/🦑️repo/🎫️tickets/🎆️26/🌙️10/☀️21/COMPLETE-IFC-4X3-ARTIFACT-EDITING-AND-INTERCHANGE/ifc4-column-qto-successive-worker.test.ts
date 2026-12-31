/** 🔁 Proves successive authored column depths through the actual edition worker publication path. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {safeMillimetrePsets} from "./ifc-column-qto-regression-fixture.ts";
import {expectedMmQto} from "./ifc-r336-qto-regression-values.ts";

const messages:Record<string,any>[]=[],scope=globalThis as any;
scope.postMessage=(message:Record<string,any>)=>messages.push(message);
await import(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-worker.ts"));
const send=async(data:Record<string,unknown>)=>{
  messages.length=0;
  await scope.onmessage({data});
  const response=messages.filter(row=>row.kind!=="progress").at(-1);
  if(!response||response.kind==="error")throw Error(JSON.stringify({kind:data.kind,message:response?.message}));
  return response;
};

test("millimetre scalar edits publish native quantities and equivalent input preserves authored STEP",async()=>{
  const source=safeMillimetrePsets(),product=512n;
  const opened=await send({kind:"open",edition:"IFC4",source:new Blob([source]),preview:false,replay:[]});
  let revision=opened.state.revision;
  for(const [request,prior,value] of [["fraction","3000.","0.5"],["exponent","0.5","4.E0"]] as const){
    const inspection=await send({kind:"column-depth-inspection",revision,product,requestId:request});
    expect(inspection.value).toBe(prior);
    expect(inspection.editScope).toBe("quantities");
    const prepared=await send({kind:"prepare-column-depth",revision,product,value});
    expect(prepared.kind).toBe("column-depth-prepared");
    const result=await send({kind:"commit-column-depth",revision,token:prepared.token});
    expect(result.kind).toBe("edited");
    revision=result.state.revision;
    expect(await (await send({kind:"export",revision})).file.text()).toBe(expectedMmQto(source,value));
  }
  const equivalent=await send({kind:"prepare-column-depth",revision,product,value:"4."});
  expect(equivalent.kind).toBe("column-depth-prepared");
  expect(equivalent.unchanged).toBe(true);
  expect(equivalent.token).toBeUndefined();
  expect(await (await send({kind:"export",revision})).file.text()).toBe(expectedMmQto(source,"4.E0"));
  const undo=await send({kind:"prepare-column-depth-history",revision,direction:"undo"});
  const undone=await send({kind:"commit-column-depth",revision,token:undo.token});
  expect(await (await send({kind:"export",revision:undone.state.revision})).file.text()).toBe(expectedMmQto(source,"0.5"));
});
