import Ajv2020 from "ajv/dist/2020.js";
import {strict as assert} from "node:assert";
import {SelectedFileOperationsV1} from "./selected-file-operation-candidate";
import {startedTypedOperationV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏁️operation-settle/🟦️.ts";
const fixture=await Bun.file(new URL("./selected-file-operation.json",import.meta.url)).json();
const schema=await Bun.file(new URL("./selected-file-operation.schema.json",import.meta.url)).json();
const validate=new Ajv2020({strict:true}).compile(schema);assert.equal(validate(fixture),true,JSON.stringify(validate.errors));
const plugin={},foreign={},owner={entry:"exact"},admitted=startedTypedOperationV1({operationId:"19",generation:"7"})!;
for(const row of fixture.cases){
 const registry=new SelectedFileOperationsV1(4);const started=registry.begin(plugin,3,owner,()=>true)!;
 const promise=registry.claim(plugin,3,{operation:BigInt(row.operation),generation:BigInt(row.generation)});
 started.finish({operation:admitted.operation,generation:admitted.generationValue});
 assert.equal((await promise)===owner,row.claimed);assert.equal(await registry.claim(plugin,3,{operation:19n,generation:7n}),row.claimed?undefined:owner);
}
const pending=new SelectedFileOperationsV1(1);let current=true;const start=pending.begin(plugin,3,owner,()=>current)!;
assert.equal(pending.begin(plugin,3,owner,()=>true),undefined);assert.equal(await pending.claim(foreign,3,{operation:19n,generation:7n}),undefined);
const late=pending.claim(plugin,3,{operation:19n,generation:7n});current=false;start.finish({operation:19n,generation:7n});assert.equal(await late,undefined);
const ended=new SelectedFileOperationsV1(1);ended.begin(plugin,3,owner,()=>true)!.finish({operation:19n,generation:7n});ended.retire(plugin,3,19n);assert.equal(await ended.claim(plugin,3,{operation:19n,generation:7n}),undefined);
const duplicates=new SelectedFileOperationsV1(2);duplicates.begin(plugin,3,owner,()=>true)!.finish({operation:19n,generation:7n});duplicates.begin(plugin,3,{},()=>true)!.finish({operation:19n,generation:7n});assert.equal(await duplicates.claim(plugin,3,{operation:19n,generation:7n}),undefined);
console.log("schema, actual operation parser, reply race, exact owner, stale, limits, lifecycle and duplicate refusal passed");
