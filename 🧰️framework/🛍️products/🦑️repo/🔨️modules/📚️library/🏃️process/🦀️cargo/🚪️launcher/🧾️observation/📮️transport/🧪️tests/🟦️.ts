import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import {requireTestToolV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {CARGO_RECEIPT_REQUEST_ENV_V1,cargoReceiptLaunchV1,cargoReceiptRequestV1,cargoReceiptReplyV1,readCargoReceiptReplyV1,writeCargoReceiptReplyV1,publishProvisionalCargoReceiptV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

test("owned receipt handoff vectors match an independent oracle",()=>{
 const oracle=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const expected=JSON.parse(oracle.stdout) as Record<string,boolean>;
 for(const row of fixture.cases){
  let valid=true;try{const request=cargoReceiptRequestV1({version:1,token:row.request});cargoReceiptReplyV1(request,{version:1,token:row.reply,sha256:"a".repeat(64),receipt:{}},row.status);}catch{valid=false;}
  expect(valid,row.id).toBe(expected[row.id]);expect(valid,row.id).toBe(row.valid);
 }
});
test("request shape agrees with independent JSON Schema validation",()=>{
 const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Request"});
 for(const value of [{version:1,token:"a".repeat(32)},{version:1,token:"bad"},{version:1,token:"a".repeat(32),extra:true}]){let valid=true;try{cargoReceiptRequestV1(value);}catch{valid=false;}expect(valid).toBe(validate(value));}
});

test("only the requested successful child can transfer and retire its exact receipt",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"cargo-handoff-")),request=cargoReceiptRequestV1({version:1,token:"a".repeat(32)}),source=join(directory,"source.json"),target=join(directory,"cargo-receipt-"+request.token+".json");
 try{writeFileSync(source,JSON.stringify({command:"cargo",status:0}));await writeCargoReceiptReplyV1(request,directory,source);expect((await readCargoReceiptReplyV1(request,directory,0)).receipt).toEqual({command:"cargo",status:0});expect(existsSync(target)).toBe(false);await writeCargoReceiptReplyV1(request,directory,source);await expect(readCargoReceiptReplyV1(request,directory,1)).rejects.toThrow();expect(existsSync(target)).toBe(false);}finally{rmSync(directory,{recursive:true,force:true});}
});

test("actual launcher handoff scrubs the nonce and delivers its correlated reply",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"cargo-launch-")),request=cargoReceiptRequestV1({version:1,token:"c".repeat(32)}),source=join(directory,"receipt.json");
 try{writeFileSync(source,JSON.stringify({command:"cargo",status:0}));const launch=cargoReceiptLaunchV1({SEMIO_SCRIPT_PROCESS_INVOCATION:"owned",SEMIO_TEST_ARTIFACT_DIR:directory,[CARGO_RECEIPT_REQUEST_ENV_V1]:JSON.stringify(request)});expect(launch.environment[CARGO_RECEIPT_REQUEST_ENV_V1]).toBeUndefined();await launch.provenance!.consume(source);expect((await readCargoReceiptReplyV1(request,directory,0)).receipt).toEqual({command:"cargo",status:0});expect(()=>cargoReceiptLaunchV1({[CARGO_RECEIPT_REQUEST_ENV_V1]:JSON.stringify(request)})).toThrow();}finally{rmSync(directory,{recursive:true,force:true});}
});

test("provisional reference names and hashes the exact persisted observation",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"cargo-provisional-")),request=cargoReceiptRequestV1({version:1,token:"a".repeat(32)}),source=join(directory,"source.json");
 try{writeFileSync(source,JSON.stringify({command:"cargo",status:0}));await writeCargoReceiptReplyV1(request,directory,source);const reply=await readCargoReceiptReplyV1(request,directory,0),reference=await publishProvisionalCargoReceiptV1(request,directory,reply);expect(reference.token).toBe(request.token);expect(reference.sha256).toBe(reply.sha256);expect(JSON.parse(readFileSync(join(directory,reference.name),"utf8"))).toEqual(reply.receipt);await expect(publishProvisionalCargoReceiptV1({...request,token:"b".repeat(32)},directory,reply)).rejects.toThrow();}finally{rmSync(directory,{recursive:true,force:true});}
});
