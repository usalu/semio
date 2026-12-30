import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {relayCompilerOutputV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

/** 🚰️ Contract: what Cargo reads does not depend on where the output of the compiler is cut into blocks; the TypeScript relay, the fixture and an independent Python model agree.
 * @see ./🐍️.py */
type Part=string|{hex:string};
const octets=(parts:readonly Part[]):Buffer=>Buffer.concat(parts.map(part=>typeof part==="string"?Buffer.from(part,"utf8"):Buffer.from(part.hex,"hex")));
const relay=async(blocks:readonly Buffer[],announce:boolean,announced:readonly string[])=>{
 const written:Buffer[]=[],kept:Buffer[]=[],paths:string[]=[],early:string[]=[];
 const stream=(async function*(){for(const block of blocks)yield new Uint8Array(block);})();
 await relayCompilerOutputV1(stream,kept,{write:data=>{const bytes=Buffer.from(data);for(const path of announced)if(bytes.includes(path)&&!paths.includes(path))early.push(path);written.push(bytes);}},announce?path=>{paths.push(path);}:undefined);
 return{written:Buffer.concat(written).toString("hex"),kept:Buffer.concat(kept).toString("hex"),paths,early};
};

test("every vector is well formed",()=>{
 const ajv=new Ajv({strict:false});ajv.addSchema(schema);
 const validate=ajv.getSchema(`${schema.$id}#/definitions/RelayFixture`)!;
 expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true);
});
test("a block border after byte 1, 2 or 3 of a character, at any other place or after every byte changes nothing that is passed on or announced",async()=>{
 for(const row of fixture.vectors){
  const data=octets(row.input),expected={written:octets(row.written).toString("hex"),kept:data.toString("hex"),paths:row.paths,early:[]};
  const inside=row.cut===undefined?[]:[1,2,3].map(after=>data.indexOf(row.cut!)+after);
  if(row.cut!==undefined)expect(data.indexOf(row.cut),row.name).toBeGreaterThanOrEqual(0);
  for(const at of[...inside,...data.keys()])expect(await relay([data.subarray(0,at),data.subarray(at)],row.announce,row.paths),row.name+" @"+at).toEqual(expected);
  expect(await relay([...data.keys()].map(at=>data.subarray(at,at+1)),row.announce,row.paths),row.name+" bytewise").toEqual(expected);
 }
});
test("an independent Python model passes on the same bytes",()=>{
 const run=spawnSync(testPythonV1()??"python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(fixture.vectors.map(row=>octets(row.written).toString("hex")));
});
test("both wrappers pass the output of the compiler through this relay",()=>{
 for(const name of["📜️script.ts","📜️core.ts"]){
  const text=readFileSync(join(import.meta.dir,"../../..",name),"utf8");
  expect(text,name).toContain("await relayCompilerOutputV1(");
  expect(text,name).not.toContain("sink.write(");
 }
});
