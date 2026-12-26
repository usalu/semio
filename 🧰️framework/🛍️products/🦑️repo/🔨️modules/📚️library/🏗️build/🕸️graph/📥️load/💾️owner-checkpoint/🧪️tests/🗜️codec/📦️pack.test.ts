import {expect,test} from "bun:test";
import {mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {tmpdir} from "node:os";
import {gunzipSync} from "fflate";
import cases from "../🔣️.json";
import schema from "../../🧬️schema/🔣️.json";
import Ajv from "ajv";
import {openOwnerCheckpointV1} from "../../🟦️.ts";

test("compressed pack preserves independent owner records and refuses damaged data",async()=>{
 const directory=await mkdtemp(join(tmpdir(),"checkpoint-codec-"));
 try{
  const port={check:()=>{},yieldContinuation:async()=>{},publish:(_paths:readonly string[],_plan:unknown,write:()=>void)=>{write();return true as const;}};
  const question=cases.questions[0]!,suffix=question.owner+"\0"+JSON.stringify([question.targets,question.inputs]);
  const entry={facts:{project:{name:question.owner,targets:{}},files:["sample"],dependencies:[]},rows:[{kind:"exists",path:"/root/sample",fact:true}]};
  const writer=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port);
  writer.save(suffix,entry);expect(writer.flush()).toBe(true);
  const file=join(directory,"00.pack"),pack=await readFile(file),end=pack.indexOf(10),header=JSON.parse(pack.subarray(0,end).toString());
  expect(new Ajv({strict:false}).validate(schema,header)).toBe(true);
  expect(header.version).toBe(2);
  const previous=structuredClone(schema);previous.$defs.Header.properties.version.const=1;
  expect(new Ajv({strict:false}).validate(previous,header)).toBe(false);
  const plain=Buffer.from(gunzipSync(pack.subarray(end+1)));
  expect(plain.length).toBe(header.records[0].plainBytes);
  expect(JSON.parse(plain.toString()).facts.project.name).toBe(question.owner);
  const reopened=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port);
  expect(await reopened.read(suffix)).toEqual(entry);
  const payload=pack.subarray(end+1),versionOne={...header,version:1};
  await writeFile(file,Buffer.concat([Buffer.from(JSON.stringify(versionOne)+"\n"),payload]));
  expect(await (await openOwnerCheckpointV1(directory,cases.scope,cases.format,port)).read(suffix)).toBeUndefined();
  const oversized=structuredClone(header);oversized.records[0].plainBytes=schema.$defs.Limits.const.maximumPackBytes;
  expect(new Ajv({strict:false}).validate(schema,oversized)).toBe(true);
  await writeFile(file,Buffer.concat([Buffer.from(JSON.stringify(oversized)+"\n"),payload]));
  expect(await (await openOwnerCheckpointV1(directory,cases.scope,cases.format,port)).read(suffix)).toBeUndefined();
  pack[pack.length-1]^=1;await writeFile(file,pack);
  expect(await (await openOwnerCheckpointV1(directory,cases.scope,cases.format,port)).read(suffix)).toBeUndefined();
 }finally{await rm(directory,{recursive:true,force:true});}
});
