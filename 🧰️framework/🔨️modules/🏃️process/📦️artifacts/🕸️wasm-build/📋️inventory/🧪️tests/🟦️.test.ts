import {test} from "bun:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {captureWasmPackageInventoryV1} from "../🟦️.ts";

const fixture=JSON.parse(readFileSync(new URL("./🔣️.json",import.meta.url),"utf8"));
const control={signal:new AbortController().signal,remainingMilliseconds:()=>60000,publish:async()=>{},yieldContinuation:async()=>{}};

test("canonical output inventory has stable order and an independent Python digest",async()=>{
 const result=await captureWasmPackageInventoryV1(fixture.files,control);
 const script="import json,hashlib,sys\nx=json.loads(sys.stdin.read())\nx['files'].sort(key=lambda row:row['name'].encode('utf-8'))\nprint(hashlib.sha256(json.dumps(x,ensure_ascii=False,separators=(',',':')).encode()).hexdigest())";
 const oracle=spawnSync(process.platform==="win32"?"python":"python3",["-I","-c",script],{input:JSON.stringify(fixture),encoding:"utf8"});assert.equal(oracle.status,0,oracle.stderr);assert.equal(result.sha256,oracle.stdout.trim());
 assert.deepEqual(await captureWasmPackageInventoryV1([...fixture.files].reverse(),control),result);
 assert.notEqual((await captureWasmPackageInventoryV1(fixture.files.map((row:any,index:number)=>index?row:{...row,bytes:18}),control)).sha256,result.sha256);
 assert.ok(Object.isFrozen(result.files)&&result.files.every(Object.isFrozen));
});

test("inventory refuses missing, unsafe, duplicate and malformed output facts",async()=>{
 for(const rows of [[],[fixture.files[0],fixture.files[0]],[{...fixture.files[0],name:"../out"}],[{...fixture.files[0],sha256:"x"}],[{...fixture.files[0],bytes:-1}]])await assert.rejects(captureWasmPackageInventoryV1(rows,control));
 const cancelled=new AbortController();cancelled.abort(Error("cancelled"));await assert.rejects(captureWasmPackageInventoryV1(fixture.files,{...control,signal:cancelled.signal}),/cancelled/);
});
