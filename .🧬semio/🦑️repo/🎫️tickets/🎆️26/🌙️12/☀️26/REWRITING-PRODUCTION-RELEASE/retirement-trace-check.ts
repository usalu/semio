import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
const { markInstanceLifecycleTurnV1, markRetirementV1 } = await import(process.cwd()+"/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧺️handle-ui-intake/🔍️retirement-trace/🟦️.ts");
const rows = JSON.parse(await readFile(new URL("./retirement-trace-fixture.json",import.meta.url),"utf8"));
const validate = new Ajv().compile({type:"array",items:{type:"object",required:["flags","expected"],properties:{flags:{type:"object",additionalProperties:{type:"string"}},expected:{enum:[0,1]}}}});
assert.equal(validate(rows),true);
let entries=[],clears=0;
Object.defineProperty(globalThis,"performance",{configurable:true,value:{getEntriesByName:()=>entries,clearMarks:()=>{entries=[];clears++;},mark:(name, options)=>entries.push({name,detail:options.detail})}});
for(const row of rows){entries=[];Object.defineProperty(globalThis,"localStorage",{configurable:true,value:{getItem:key=>row.flags[key]??null}});markInstanceLifecycleTurnV1("plugin",7,3,"owner-close");assert.equal(entries.length,row.expected);if(row.expected)assert.deepEqual(entries[0],{name:"semio.instance.lifecycle.turn",detail:{pluginId:"plugin",instanceId:7,step:3,phase:"owner-close"}});}
Object.defineProperty(globalThis,"localStorage",{configurable:true,value:{getItem:()=> "1"}});entries=Array(128).fill({});markInstanceLifecycleTurnV1("plugin",7,4,"poll");assert.equal(clears,1);assert.equal(entries.length,1);
Object.defineProperty(globalThis,"localStorage",{configurable:true,get(){throw new Error("storage");}});assert.doesNotThrow(()=>markInstanceLifecycleTurnV1("plugin",7,0,"dispose"));
Object.defineProperty(globalThis,"localStorage",{configurable:true,value:{getItem:()=> "1"}});
for (const name of ["semio.instance.lifecycle.retired", "semio.session.predecessor.retiring"]) { entries=[]; markRetirementV1(name,"plugin",7); assert.deepEqual(entries,[{name,detail:{pluginId:"plugin",instanceId:7}}]); }
console.log(JSON.stringify({cases:rows.length+4,result:"passed"}));
