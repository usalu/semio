import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import cases from "./🧫️head.json";
import {waitForHubAdvanceV1} from "./🗄️head.ts";

test("Hub advance waits for a newer numeric sequence",async()=>{
 const schema={type:"array",minItems:4,items:{type:"object",required:["before","readings","result"],properties:{before:{type:"number"},readings:{type:"array"},result:{type:["number","null"]}}}};
 expect(new Ajv().validate(schema,cases)).toBe(true);
 const db=new Database(":memory:");const q=db.query("SELECT value FROM json_each(?1) WHERE type='integer' AND value>?2 ORDER BY key LIMIT 1");
 try{for(const row of cases){const oracle=q.get(JSON.stringify(row.readings),row.before) as {value:number}|null;expect(oracle?.value??null).toBe(row.result);let i=0;const actual=await waitForHubAdvanceV1(async()=>row.readings[i++]??null,row.before,new AbortController().signal,row.readings.length,0);expect(actual).toBe(row.result);}}finally{db.close();}
});


test("Hub advance respects cancellation",async()=>{
 const controller=new AbortController();let reads=0;
 const waiting=waitForHubAdvanceV1(async()=>{reads++;return 1},1,controller.signal,40,1000);
 controller.abort(Error("cancelled"));
 await expect(waiting).rejects.toThrow("cancelled");
 expect(reads).toBe(1);
});

test("Process reconnect uses its pinned Add Step command",async()=>{
 const pins=await import("../../🧫️fixtures/🧮️program-matrix.json");
 expect(pins.pluginVerbs.process).toBe("addStep");
 expect(pins.commandVerbs["process.addStep"]).toBe(true);
});
