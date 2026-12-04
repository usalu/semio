import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import {snapshotDigestV1} from "../../🟦️.ts";
import {snapshotSealedDigestV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const worker=():string=>{const path=process.env.SEMIO_TEST_SNAPSHOT_WORKER;if(!path)throw Error("SEMIO_TEST_SNAPSHOT_WORKER must name the repo binary built from this tree; this test never skips silently");return path;};
const python=()=>spawnSync("python3",["-I","-c","import json,sys,hashlib; rows=json.load(sys.stdin); print('sha256:'+hashlib.sha256(b''.join(p.encode()+bytes([0])+rows[p].encode()+bytes([10]) for p in sorted(rows))).hexdigest())"],{input:JSON.stringify(fixture.hashes),encoding:"utf8"}).stdout.trim();

test("the public snapshot digest follows canonical UTF-8 ordering",()=>{
 expect(snapshotDigestV1(new Map(Object.entries(fixture.hashes)))).toBe(python());
});

test("native and local digests bind executable classification without replacing content hashes",async()=>{
 const entries={"run.sh":["18:0:1:x:","0".repeat(64)] as [string,string]};
 const program="import hashlib,sys; print('sha256:'+hashlib.sha256(b'run.sh'+bytes([0])+sys.argv[1].encode()+bytes([0])+b'x'+bytes([10])).hexdigest())";
 const expected=spawnSync("python3",["-I","-c",program,entries["run.sh"][1]],{encoding:"utf8"});
 expect(expected.status,expected.stderr).toBe(0);
 const root=mkdtempSync(join(tmpdir(),"snapshot-execute-digest-")),cut=join(root,"cut");
 try{
  writeFileSync(cut,JSON.stringify({version:1,open:false,entries}));
  const argument=schema.definitions.Protocol.const.argument,version=schema.definitions.Request.properties.version.const;
  const native=spawnSync(worker(),[argument],{input:JSON.stringify({version,cut}),encoding:"utf8"});
  expect(native.status,native.stderr).toBe(0);
  expect(JSON.parse(native.stdout).digest).toBe(expected.stdout.trim());
  expect(snapshotDigestV1(new Map([["run.sh",entries["run.sh"][1]]]),new Map([["run.sh",entries["run.sh"][0]]]))).toBe(expected.stdout.trim());
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the public binary digests only closed fully hashed cuts",async()=>{
 const root=mkdtempSync(join(tmpdir(),"snapshot-digest-")),cut=join(root,"cut"),entries=Object.fromEntries(Object.entries(fixture.hashes).map(([name,value])=>[name,["identity",value]]));
 const run=(open:boolean,rows:Record<string,unknown>)=>{
  writeFileSync(cut,JSON.stringify({version:1,open,entries:rows}));
  return spawnSync(worker(),[schema.definitions.Protocol.const.argument],{input:JSON.stringify({version:schema.definitions.Request.properties.version.const,cut}),encoding:"utf8"});
 };
 try{
  const reply=run(false,entries);expect(reply.status,reply.stderr).toBe(0);
  const result=JSON.parse(reply.stdout);
  expect(new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Result"})(result)).toBe(true);
  expect(result).toEqual({version:1,digest:python(),files:Object.keys(entries).length});
  expect(run(true,entries).status).toBe(65);
  expect(run(false,{missing:["identity",null]}).status).toBe(65);
  if(process.env.SEMIO_TOOL_SOURCE_SNAPSHOT===process.env.SEMIO_TEST_SNAPSHOT_WORKER){
   await expect(snapshotSealedDigestV1(cut,{})).rejects.toMatchObject({code:65});
   await expect(snapshotSealedDigestV1(cut,{},AbortSignal.abort(new Error("cancelled")))).rejects.toThrow("cancelled");
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});
