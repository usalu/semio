import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};
import {snapshotSelectedCutV1} from "../🟦️.ts";
import schema from "../🔣️.json" with {type:"json"};
import policy from "../../../📜️manifest/🔣️.json" with {type:"json"};

const binary=process.env.SEMIO_TEST_SNAPSHOT_WORKER,artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;
test("public source selection includes requested hashes and independently enumerated lock and own-write paths",async()=>{
 if(!binary||!artifacts)throw Error("SEMIO_TEST_SNAPSHOT_WORKER (the repo binary built from this tree) and SEMIO_TEST_ARTIFACT_DIR are required; this test never skips silently");
 const dir=mkdtempSync(join(artifacts!,"source-selection-")),cut=join(dir,"cut.json");
 try{
  writeFileSync(cut,JSON.stringify({version:1,open:false,entries:fixture.entries}));
  const request={version:1,cut,paths:fixture.paths,ownNames:fixture.ownNames};
  const query=(args:unknown)=>spawnSync(binary!,[schema.definitions.Protocol.const.argument],{input:JSON.stringify(args),encoding:"utf8"});
  await expect(snapshotSelectedCutV1(cut,fixture.paths,fixture.ownNames,AbortSignal.abort(new Error("cancel selection")))).rejects.toThrow("cancel selection");
  const result=query(request);expect(result.status,result.stderr).toBe(0);
  const observed=JSON.parse(result.stdout),ajv=new Ajv({strict:false});
  expect(ajv.compile({...schema,$ref:"#/definitions/Result"})(observed)).toBe(true);
  const script="import json,sys; q=json.load(sys.stdin); r=json.load(open(q['cut']))['entries']; base=lambda p:p.rsplit('/',1)[-1]; print(json.dumps(dict(version=1,files=len(r),hashes={p:r[p][1] for p in q['paths'] if p in r},lockfiles={p:v[1] for p,v in r.items() if base(p) in q['locks']},owned=sorted(p for p in r if base(p) in q['ownNames']))))";
  const oracle=spawnSync("python3",["-I","-c",script],{input:JSON.stringify({...request,locks:policy.lockfiles}),encoding:"utf8"});
  expect(oracle.status,oracle.stderr).toBe(0);expect(observed).toEqual(JSON.parse(oracle.stdout));
  expect(query({...request,smuggled:true}).status).toBe(2);
  writeFileSync(cut,JSON.stringify({version:1,open:true,entries:{}}));expect(query(request).status).toBe(65);
 }finally{rmSync(dir,{recursive:true,force:true});}
});
