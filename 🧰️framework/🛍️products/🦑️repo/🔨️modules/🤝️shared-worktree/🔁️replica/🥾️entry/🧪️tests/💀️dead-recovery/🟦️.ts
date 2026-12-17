import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {deadRecoveryVerdictV1,settleDeadRecoveryV1} from "../../🟨️.mjs";
import {sourceDirectory} from "../🧰️support.ts";

type Case={name:string;state:string;atMs:number;deadlineMs:number|null;nowMs:number;nativeSealedRun:boolean;expected:"keep"|"abandon"};

/** 💀️ The language-agnostic vectors of the dead recovery, played by the Rust twin and the Python oracle too. */
test("the verdict plays the fixture vectors",()=>{
 const {deadRecovery}=JSON.parse(readFileSync(join(sourceDirectory,"🧪️tests","🧫️fixtures","🔣️.json"),"utf8")) as {deadRecovery:Case[]};
 expect(deadRecovery.length).toBeGreaterThan(5);
 for(const row of deadRecovery)expect(deadRecoveryVerdictV1({state:row.state,atMs:row.atMs,deadlineMs:row.deadlineMs},row.nowMs,row.nativeSealedRun),row.name).toBe(row.expected);
});

function box(record:Record<string,unknown>,request:boolean){
 const root=mkdtempSync(join(tmpdir(),"dead-recovery-")),store=join(root,"store"),cache=join(root,".cache","f");
 mkdirSync(join(cache,"boot"),{recursive:true});mkdirSync(join(store,"v1","origins","g1-x"),{recursive:true});
 writeFileSync(join(cache,"newer-code.json"),JSON.stringify(record));
 if(request)writeFileSync(join(cache,"boot","sealed-run.json"),JSON.stringify({version:1,digest:"a".repeat(64),wallMs:1}));
 return {root,store,local:join(cache,"newer-code.json"),remote:join(store,"v1","origins","g1-x","newer-code.json"),request:join(cache,"boot","sealed-run.json")};
}
const stuck={version:1,originId:"g1-x",state:"recovering",attempt:1,step:"restart",reason:"snapshot-upgrade: a -> b",error:null,atMs:1000,nextMs:null,snapshot:"b",deadlineMs:61_000};

test("a native engine behind a waiting sealed request ends the stuck recovery at once and removes the request",()=>{
 const b=box(stuck,true);
 try{
  expect(settleDeadRecoveryV1(b.root,b.store,true,2000)).toBe("abandon");
  for(const file of [b.local,b.remote])expect(JSON.parse(readFileSync(file,"utf8"))).toMatchObject({state:"exhausted",step:"restart",attempt:1,atMs:2000,nextMs:null,deadlineMs:null});
  expect(existsSync(b.request)).toBe(false);
 }finally{rmSync(b.root,{recursive:true,force:true});}
});

test("a recovery past its deadline and grace is ended without touching a request the script engine consumes",()=>{
 const b=box(stuck,true);
 try{
  expect(settleDeadRecoveryV1(b.root,b.store,false,100_000)).toBe("keep");
  expect(JSON.parse(readFileSync(b.local,"utf8")).state).toBe("recovering");
  expect(settleDeadRecoveryV1(b.root,b.store,false,121_000)).toBe("abandon");
  expect(JSON.parse(readFileSync(b.local,"utf8")).state).toBe("exhausted");
  expect(existsSync(b.request)).toBe(true);
 }finally{rmSync(b.root,{recursive:true,force:true});}
});

test("no record, a foreign shape and a finished record stay as they are",()=>{
 const b=box({...stuck,state:"recovered"},false);
 try{
  expect(settleDeadRecoveryV1(b.root,b.store,true,9_999_999)).toBe("keep");
  expect(JSON.parse(readFileSync(b.local,"utf8")).state).toBe("recovered");
  rmSync(b.local);
  expect(settleDeadRecoveryV1(b.root,b.store,true,9_999_999)).toBe("keep");
  expect(existsSync(b.local)).toBe(false);
 }finally{rmSync(b.root,{recursive:true,force:true});}
});
