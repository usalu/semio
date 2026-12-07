import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {snapshotReceiptSetV1,snapshotTerminalIssueV1,publishSnapshotTerminalV1,writeSnapshotChildV1,reserveSnapshotTerminalV1} from "../🟦️.ts";
import {publishProvisionalCargoReceiptV1} from "../../../../🏃️process/🦀️cargo/🚪️launcher/🧾️observation/📮️transport/🟦️.ts";
import {snapshotRunV1} from "../../🟦️.ts";
import {snapshotTestRepoV1} from "../../🧪️tests/🚪️gate/🟦️.ts";
import {snapshotDoorV1} from "../../🚪️door/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import heldVectors from "./held-vectors.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

test("terminal snapshot vectors match the independent oracle, a live drift never withdraws a result bound to its snapshot",()=>{
 const oracle=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});expect(oracle.status,oracle.stderr).toBe(0);
 const parsed=JSON.parse(oracle.stdout) as {cases:Record<string,boolean>;receipts:string},expected=parsed.cases,validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Terminal"}),token="a".repeat(32),digest="sha256:"+"b".repeat(64);
 const reference={version:1,token,sha256:"b".repeat(64),name:"cargo-provisional-"+token+"-"+"b".repeat(12)+".json"};
 expect(snapshotReceiptSetV1({version:1,token},JSON.stringify({status:"passed",files:[{file:"test.rs",provisionalCargoReceipt:reference}]})).receiptsDigest).toBe(parsed.receipts);
 for(const row of fixture.cases){
  const child={version:1,token:row.sameToken?token:"c".repeat(32),snapshotDigest:row.sameDigest?digest:"sha256:"+"d".repeat(64),resultSha256:"e".repeat(64),receiptsDigest:"f".repeat(64),receiptCount:1};
  let result:unknown;try{result=snapshotTerminalIssueV1({version:1,token},{mode:row.mode,consistent:row.consistent,digest},child,row.exit);}catch{}
  expect(result!==undefined,row.id).toBe(expected[row.id]);expect(expected[row.id],row.id).toBe(row.valid);if(result)expect(validate(result),row.id).toBe(true);
 }
});

test("terminal file is published only after the parent accepts the child",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"snapshot-terminal-")),request={version:1 as const,token:"a".repeat(32)},snapshot={mode:"root",consistent:true,digest:"sha256:"+"b".repeat(64)},path=join(directory,"snapshot-terminal-"+request.token+".json");
 try{await writeSnapshotChildV1(request,directory,snapshot.digest,JSON.stringify({status:"passed",files:[{file:"test.rs",provisionalCargoReceipt:{version:1,token:request.token,sha256:"b".repeat(64),name:"cargo-provisional-"+request.token+"-"+"b".repeat(12)+".json"}}]}));await expect(publishSnapshotTerminalV1(request,directory,{...snapshot,consistent:false},0)).rejects.toThrow();expect(existsSync(path)).toBe(false);await writeSnapshotChildV1(request,directory,snapshot.digest,JSON.stringify({status:"passed",files:[{file:"test.rs",provisionalCargoReceipt:{version:1,token:request.token,sha256:"b".repeat(64),name:"cargo-provisional-"+request.token+"-"+"b".repeat(12)+".json"}}]}));const result=await publishSnapshotTerminalV1(request,directory,snapshot,0);expect(JSON.parse(readFileSync(path,"utf8"))).toEqual(result);}finally{rmSync(directory,{recursive:true,force:true});}
});

test("the real snapshot door refuses an explicit live or digest route",async()=>{
 const request=JSON.stringify({version:1,token:"a".repeat(32)}),base={SEMIO_SNAPSHOT_TERMINAL_REQUEST:request,SEMIO_TEST_ARTIFACT_DIR:"/tmp"};
 for(const mode of ["off","digest"])await expect(snapshotDoorV1(".",["test-file"],["test-file"],{...base,SEMIO_SOURCE_SNAPSHOT_MODE:mode})).rejects.toThrow();
});

test("actual snapshot owner seals only a matching child acknowledgment, and an edit of the live tree meanwhile leaves the terminal bound to the snapshot digest",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"snapshot-owner-")),root=join(directory,"live"),artifact=join(directory,"artifacts"),entry=join(root,"entry.mjs"),token="e".repeat(32);mkdirSync(root);mkdirSync(artifact);
 const child=`import {writeFileSync} from "node:fs"; import {join} from "node:path"; const request=JSON.parse(process.env.SEMIO_SNAPSHOT_TERMINAL_REQUEST); const token=process.env.WRONG_TOKEN ? "f".repeat(32) : request.token; if(process.env.DRIFT)writeFileSync(join(process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT,"source.txt"),"changed"); writeFileSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR,"snapshot-child-"+request.token+".json"),JSON.stringify({version:1,token,snapshotDigest:process.env.SEMIO_SOURCE_SNAPSHOT,resultSha256:"b".repeat(64),receiptsDigest:"c".repeat(64),receiptCount:1}));`;writeFileSync(entry,child);writeFileSync(join(root,"source.txt"),"original");
  const environment:NodeJS.ProcessEnv={...process.env,SEMIO_LANGUAGE:"en",SEMIO_SNAPSHOT_TERMINAL_REQUEST:JSON.stringify({version:1,token}),SEMIO_TEST_ARTIFACT_DIR:artifact};delete environment.SEMIO_SOURCE_SNAPSHOT;
 const request={root,cwd:root,operation:["test-file"],mode:"root" as const,entry,arguments:[],environment,lane:"owner"};
 const ports={base:join(directory,"base"),heavyMembers:[],repoCommand:snapshotTestRepoV1,link:async()=>{},sleep:async()=>{},notice:()=>{}};
 try{const terminal=join(artifact,"snapshot-terminal-"+token+".json"),result=await snapshotRunV1(request,ports);expect(result.kind).toBe("spawned");expect(existsSync(terminal)).toBe(true);rmSync(terminal);await expect(snapshotRunV1({...request,environment:{...request.environment,WRONG_TOKEN:"1"}},ports)).rejects.toThrow();expect(existsSync(terminal)).toBe(false);const drifted=await snapshotRunV1({...request,environment:{...request.environment,DRIFT:"1"}},ports);expect(drifted.kind).toBe("spawned");expect(JSON.parse(readFileSync(terminal,"utf8")).snapshotDigest).toBe((drifted as {receipt:{digest:string}}).receipt.digest);}finally{rmSync(directory,{recursive:true,force:true});}
});

test("terminal result binds the exact persisted provisional Cargo observation",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"snapshot-linked-")),request={version:1 as const,token:"a".repeat(32)},snapshot={mode:"root",consistent:true,digest:"sha256:"+"b".repeat(64)},receipt={command:"cargo",status:0},text=JSON.stringify(receipt),sha256=createHash("sha256").update(text).digest("hex");
 try{const reference=await publishProvisionalCargoReceiptV1(request,directory,{version:1,token:request.token,sha256,receipt}),result=JSON.stringify({status:"passed",files:[{file:"test.rs",provisionalCargoReceipt:reference}]});await writeSnapshotChildV1(request,directory,snapshot.digest,result);const terminal=await publishSnapshotTerminalV1(request,directory,snapshot,0);expect(terminal.token).toBe(request.token);expect(terminal.resultSha256).toBe(createHash("sha256").update(result).digest("hex"));expect(terminal.receiptCount).toBe(1);expect(createHash("sha256").update(readFileSync(join(directory,reference.name))).digest("hex")).toBe(reference.sha256);expect(terminal.receiptsDigest).toBe(snapshotReceiptSetV1(request,result).receiptsDigest);}finally{rmSync(directory,{recursive:true,force:true});}
});

test("the real snapshot door refuses a reused token without touching prior receipts",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"snapshot-token-")),token="a".repeat(32),existing=join(directory,"cargo-provisional-"+token+"-"+"b".repeat(12)+".json");writeFileSync(existing,"prior");
 try{await expect(snapshotDoorV1(".",["test-file"],["test-file"],{SEMIO_SNAPSHOT_TERMINAL_REQUEST:JSON.stringify({version:1,token}),SEMIO_TEST_ARTIFACT_DIR:directory})).rejects.toThrow();expect(readFileSync(existing,"utf8")).toBe("prior");expect(existsSync(join(directory,"snapshot-owner-"+token+".json"))).toBe(false);}finally{rmSync(directory,{recursive:true,force:true});}
});


test("held-only terminal admits one successful local Cargo result without a provisional compiler receipt",async()=>{
 const oracle=spawnSync(requireTestToolV1("python"),["-I","-c",`import json,sys
v=json.load(sys.stdin)
print(json.dumps([r["status"]=="passed" and r["mode"]=="cargo" and r["pass"]>0 and r["fail"]==0 and not r.get("shared",False) for r in v["cases"]]))`],{input:JSON.stringify(heldVectors),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);const expected=JSON.parse(oracle.stdout),directory=mkdtempSync(join(tmpdir(),"snapshot-held-")),request={version:1 as const,token:"a".repeat(32),scope:"held" as const},snapshot={mode:"root",consistent:true,digest:"sha256:"+"b".repeat(64)},validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Terminal"});
 try{for(const [index,row] of heldVectors.cases.entries()){
  const result=JSON.stringify({status:row.status,files:[{file:"test.rs",mode:row.mode,status:row.status,pass:row.pass,fail:row.fail,...row.shared?{shared:true}:{}}]});let terminal:unknown;
  try{await writeSnapshotChildV1(request as never,directory,snapshot.digest,result);terminal=await publishSnapshotTerminalV1(request as never,directory,snapshot,0);rmSync(join(directory,"snapshot-terminal-"+request.token+".json"));}catch{}
  expect(Boolean(terminal),row.id).toBe(row.valid);expect(expected[index],row.id).toBe(row.valid);if(terminal)expect(validate(terminal),row.id).toBe(true);
 }}finally{rmSync(directory,{recursive:true,force:true});}
});


test("held native source is measured before and after the same snapshot child",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"snapshot-native-")),root=join(directory,"live"),artifact=join(directory,"artifacts"),entry=join(root,"entry.mjs"),resultFile=join(artifact,"result.json"),token="e".repeat(32),source={version:1,algorithm:"sha256-path-content-v1",digest:"a".repeat(64),files:1},nativeSource={version:1,source,platform:process.platform,arch:process.arch};mkdirSync(root);mkdirSync(artifact);
 const tool="🧰️framework/probe/check.sh";
 mkdirSync(join(root,"🧰️framework/probe"),{recursive:true});
 writeFileSync(join(root,tool),"#!/bin/sh\nexit 0\n",{mode:0o755});
 const child=`import {statSync,writeFileSync} from "node:fs";import {join} from "node:path";import {createHash} from "node:crypto";if(process.platform!=="win32" && !(statSync(${JSON.stringify(tool)}).mode&0o111)) throw Error("executable missing from held source");const request=JSON.parse(process.env.SEMIO_SNAPSHOT_TERMINAL_REQUEST),result=JSON.stringify({status:"passed",files:[{file:"test.rs",mode:"cargo",status:"passed",pass:1,fail:0}]});writeFileSync(process.env.SEMIO_TEST_FILE_RESULT,result);writeFileSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR,"snapshot-child-"+request.token+".json"),JSON.stringify({version:1,token:request.token,snapshotDigest:process.env.SEMIO_SOURCE_SNAPSHOT,resultSha256:createHash("sha256").update(result).digest("hex")}));`;writeFileSync(entry,child);writeFileSync(join(root,"test.rs"),"source");let measured=0;
  const environment:NodeJS.ProcessEnv={...process.env,SEMIO_LANGUAGE:"en",SEMIO_SNAPSHOT_TERMINAL_REQUEST:JSON.stringify({version:1,token,scope:"held"}),SEMIO_NATIVE_SOURCE_REQUEST:JSON.stringify(nativeSource),SEMIO_TEST_ARTIFACT_DIR:artifact,SEMIO_TEST_FILE_RESULT:resultFile};delete environment.SEMIO_SOURCE_SNAPSHOT;
 const request={root,cwd:root,operation:["test-file"],mode:"root" as const,entry,arguments:["repo","test-file","--json","test.rs"],environment,lane:"native"};
 const ports={base:join(directory,"base"),heavyMembers:[],repoCommand:snapshotTestRepoV1,link:async()=>{},sleep:async()=>{},notice:()=>{},nativeSourceMeasure:async()=>{measured++;return source;}};
 try{const run=await snapshotRunV1(request,ports as never);expect(run.kind).toBe("spawned");expect(measured).toBe(2);const evidence=JSON.parse(readFileSync(join(artifact,"snapshot-native-"+token+".json"),"utf8"));expect(evidence.source).toEqual(source);expect(evidence.terminal.token).toBe(token);rmSync(join(artifact,"snapshot-native-"+token+".json"));rmSync(join(artifact,"snapshot-terminal-"+token+".json"));measured=0;const changed={...ports,nativeSourceMeasure:async()=>({...source,digest:(++measured===1?"a":"b").repeat(64)})};await expect(snapshotRunV1(request,changed as never)).rejects.toThrow();expect(existsSync(join(artifact,"snapshot-native-"+token+".json"))).toBe(false);expect(existsSync(join(artifact,"snapshot-terminal-"+token+".json"))).toBe(false);}finally{rmSync(directory,{recursive:true,force:true});}
});


test("held native token reservation refuses an existing native receipt",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"snapshot-native-token-")),token="a".repeat(32),existing=join(directory,"snapshot-native-"+token+".json");writeFileSync(existing,"prior");
 try{await expect(reserveSnapshotTerminalV1({version:1,token,scope:"held"},directory)).rejects.toThrow();expect(readFileSync(existing,"utf8")).toBe("prior");}finally{rmSync(directory,{recursive:true,force:true});}
});
