/** 🧪️ A character cut at a chunk border stays whole, so that a path read from a child stream is never damaged. */
import {describe,expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {join} from "node:path";
import {PassThrough} from "node:stream";
import {finished} from "node:stream/promises";
import {testPythonV1} from "../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {onStreamTextV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "../🧪️vectors.json" with {type:"json"};

const read=async(chunks:readonly string[]):Promise<string>=>{
 const stream=new PassThrough();let text="";
 onStreamTextV1(stream,part=>{expect(part).not.toBe("");text+=part;});
 for(const chunk of chunks)stream.write(Buffer.from(chunk,"hex"));
 stream.end();await finished(stream);
 return text;
};

describe("stream text",()=>{
 test("the vectors obey their schema",()=>{
  expect(validateJsonSchemaSubset(schema.definitions.Vectors,vectors,schema)).toEqual([]);
 });

 test("reads each vector",async()=>{
  for(const row of vectors.cases)expect(await read(row.chunks),row.name).toBe(row.text);
 });

 test("the Python reading agrees",()=>{
  const ran=spawnSync(testPythonV1()!,["-I",join(import.meta.dir,"../🐍️.py")],{encoding:"utf8"});
  expect(ran.status,ran.stderr).toBe(0);
  expect(JSON.parse(ran.stdout)).toEqual(vectors.cases.map(row=>row.text));
 });

 test("a child that writes an emoji path byte by byte is read whole, its bytes stay bytes",async()=>{
  const path="✏️s/🧬️semio/a.json",script=`for(const byte of Buffer.from(${JSON.stringify(path)})){process.stdout.write(Buffer.from([byte]));await new Promise(done=>setTimeout(done,2));}`;
  const child=spawn(process.execPath,["-e",script],{stdio:["ignore","pipe","ignore"]});
  let text="";const bytes:Buffer[]=[];
  child.stdout.on("data",(chunk:Buffer)=>{bytes.push(chunk);});
  onStreamTextV1(child.stdout,part=>{text+=part;});
  await new Promise(done=>child.once("close",done));
  expect(text).toBe(path);
  expect(Buffer.concat(bytes).toString("utf8")).toBe(path);
 });

 test("a missing stream is nothing to read",()=>{
  expect(()=>onStreamTextV1(null,()=>{})).not.toThrow();
 });
});
