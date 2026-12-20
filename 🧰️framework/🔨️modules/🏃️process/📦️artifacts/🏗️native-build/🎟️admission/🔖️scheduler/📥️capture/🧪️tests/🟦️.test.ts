import {expect,test} from "bun:test";
import {Readable} from "node:stream";
import {resolve} from "node:path";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {captureSchedulerOutputV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const stream=(lines:readonly string[])=>{const bytes=Buffer.from(lines.join("\n"));return Readable.from(Array.from({length:Math.ceil(bytes.length/7)},(_,i)=>bytes.subarray(i*7,i*7+7)));};
test("scheduler capture drains bounded Cargo records and rejects ambiguous executables",async()=>{
 expect(new Ajv().validate(schema.definitions.Fixture,fixture)).toBe(true);const db=new Database(":memory:");
 try{for(const row of fixture.cases){
  const stdout=row.stdout.map(line=>{try{const value=JSON.parse(line);if(typeof value.executable==="string")value.executable=resolve(".","fixture",value.executable.slice(1));return JSON.stringify(value);}catch{return line;}}),expected=Object.fromEntries(Object.entries(row.executables).map(([name,path])=>[name,resolve(".","fixture",path.slice(1))]));
  const actual=await captureSchedulerOutputV1(stream(stdout),stream(row.stderr));
  const oracle=db.query("select json_extract(value,'$.target.name') name, json_extract(value,'$.executable') path from json_each(?) where json_valid(value) and json_extract(value,'$.reason')='compiler-artifact' and json_type(value,'$.executable')='text' group by name order by min(cast(key as integer))").all(JSON.stringify(stdout)) as {name:string;path:string}[];
  expect(Object.fromEntries(actual.executables)).toEqual(expected);expect(Object.fromEntries(oracle.map(item=>[item.name,item.path]))).toEqual(expected);expect(actual.executableLimitExceeded).toBe(row.overflow);
 }}finally{db.close();}
});
test("scheduler capture refuses excessive lines and bounds executable roster",async()=>{
 const rows=Array.from({length:17},(_,i)=>JSON.stringify({reason:"compiler-artifact",target:{name:`tool${i}`},executable:resolve(".","fixture",`tool${i}`)}));const actual=await captureSchedulerOutputV1(stream(rows),stream([]));expect(actual.executables.size).toBe(16);expect(actual.executableLimitExceeded).toBe(true);
 await expect(captureSchedulerOutputV1(Readable.from([Buffer.alloc(schema.definitions.Protocol.const.maximumLineBytes+1,65)]),stream([]))).rejects.toThrow();
});
test("scheduler capture retains partial diagnostics and propagates stream errors",async()=>{
 const actual=await captureSchedulerOutputV1(stream(["not json"]),stream(["last line"]));expect(actual.diagnostics.split("\n").sort()).toEqual(["last line","not json"]);
 const failure=Error("stream stopped");async function* broken():AsyncGenerator<Buffer>{throw failure;}
 await expect(captureSchedulerOutputV1(broken(),stream([]))).rejects.toBe(failure);
});
