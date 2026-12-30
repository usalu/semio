import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,mkdirSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import schema from "../📋️diagnostics/🔣️schema.json" with {type:"json"};
import {createCasGuardV1} from "../🟦️.ts";
import fixture from "./🔣️collection-diagnostics.json" with {type:"json"};
import {casGuardDiagnosticV1} from "../📋️diagnostics/🟦️.ts";

test("collection diagnostic preserves measured quote and target",()=>{
 const f=fixture,actual=casGuardDiagnosticV1({atMs:1,trigger:"cap-exceeded",action:"collect-now",role:"builder",incomingBytes:f.incomingBytes,usedBytes:f.usedBytes,capBytes:f.capBytes,freeBytes:f.freeBytes,reserveBytes:f.reserveBytes,targetBytes:f.targetBytes,automatic:false});
 expect(new Ajv({strict:true,allowUnionTypes:true}).compile(schema)(actual)).toBe(true);
 const db=new Database(":memory:");try{const oracle=db.query("SELECT max(0,?1+?2-?3) AS capShortfall,max(0,?4+?1-?5) AS reserveShortfall").get(f.incomingBytes,f.usedBytes,f.capBytes,f.reserveBytes,f.freeBytes);expect(oracle).toEqual(f.expected);expect(actual).toMatchObject({incomingBytes:f.incomingBytes,usedBytes:f.usedBytes,capBytes:f.capBytes,freeBytes:f.freeBytes,reserveBytes:f.reserveBytes,targetBytes:f.targetBytes,trigger:"cap-exceeded",role:"builder"});}finally{db.close();}
});

test("guard records its actual quote and collector target",async()=>{
 const root=mkdtempSync(join(tmpdir(),"cas-quote-"));mkdirSync(join(root,"v1"));
 try{const totals={totalBytes:100,protectedBytes:0,candidateBytes:100,plannedBytes:30,keptBytes:70,shortfallBytes:0,capShortfallBytes:30,partitionShortfallBytes:0,needBytes:30};const guard=createCasGuardV1({root,partition:()=>({partition:"/fixture",totalBytes:1000000000000,freeBytes:100000000000,role:"builder"}),usage:async()=>96,collect:async()=>({status:"collected",partial:false,dryRun:false,scanned:1,evicted:1,freedBytes:30,busy:0,skipped:0,totals,byReason:{} as never})});await guard.remeasure();await guard.enforce();const row=JSON.parse(readFileSync(join(root,"v1","guard-collections.jsonl"),"utf8"));expect(new Ajv({strict:true,allowUnionTypes:true}).compile(schema)(row)).toBe(true);expect(row).toMatchObject({role:"builder",usedBytes:96,incomingBytes:0,targetBytes:30,status:"collected",freedBytes:30,automatic:false});}finally{rmSync(root,{recursive:true,force:true});}
});

test("failed collection records its quote without changing guard failure handling",async()=>{
 const root=mkdtempSync(join(tmpdir(),"cas-failed-"));mkdirSync(join(root,"v1"));
 try{const guard=createCasGuardV1({root,usage:async()=>96,collect:async()=>{throw Error("collection failed");}});await guard.remeasure();expect(await guard.enforce()).toBeUndefined();const row=JSON.parse(readFileSync(join(root,"v1","guard-collections.jsonl"),"utf8"));expect(row).toMatchObject({status:"failed",targetBytes:null,usedBytes:96,automatic:false});}finally{rmSync(root,{recursive:true,force:true});}
});

test("a sweep that removed content says so in the same log, one that removed nothing says nothing",async()=>{
 const root=mkdtempSync(join(tmpdir(),"cas-sweep-row-"));mkdirSync(join(root,"v1"));
 try{
  let freed=0;const guard=createCasGuardV1({root,partition:()=>({partition:"/v",totalBytes:1000000000000,freeBytes:500000000000}),usage:async()=>96,sweeper:async()=>({status:"collected",partial:false,dryRun:false,scanned:5,evicted:freed?3:0,freedBytes:freed,busy:0,skipped:0}) as never});
  await guard.sweep();expect(()=>readFileSync(join(root,"v1","guard-collections.jsonl"))).toThrow();
  freed=4096;await guard.sweep();
  const rows=readFileSync(join(root,"v1","guard-collections.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line));
  expect(rows.map(row=>[row.action,row.trigger,row.status,row.freedBytes,row.evictedEntries])).toEqual([["sweep","unreferenced","collected",4096,3]]);
  expect(new Ajv({strict:true,allowUnionTypes:true}).compile(schema)(rows[0])).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});
