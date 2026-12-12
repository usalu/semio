import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
import { Database } from "bun:sqlite";
import Ajv from "ajv/dist/2020";
import { project } from "./warden-supplement-link.mjs";
const { grantedWardenSubjectsV1 } = await import(process.cwd()+"/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts");
const read=name=>JSON.parse(readFileSync(new URL(name,import.meta.url),"utf8"));
const vectors=read("warden-supplement-link.vectors.json"),validate=new Ajv({strict:true}).compile(read("warden-supplement-link.schema.json"));
const db=new Database(":memory:"),oracle=db.query("SELECT (?1 AND ?2 AND ?3 AND ?4 AND ?5 AND ?6 AND ?7 AND ?8 AND ?9=?10 AND ?11>0) AS linked");
const booleans=["physicalDescendant","parentLive","childLive","sameBoot","parentStartMatches","childStartMatches","receiptCurrent","parentEligible"];
for(const row of vectors.cases){
 const input={...vectors.base,...row.change};assert.ok(validate(input),row.id);const actual=project(input),linked=Boolean(oracle.get(...booleans.map(k=>Number(input[k])),input.parentId,input.claimedParentId,input.parentReserved).linked);assert.equal(actual.linked,linked,row.id);assert.deepEqual(actual,{linked:row.linked,parent:row.parent,child:row.child},row.id);
 const rows=[{pid:20,parent:1,group:20,memoryKilobytes:300*1024,stopped:false,elapsedSeconds:50,start:"p",command:"parent"},{pid:30,parent:20,group:20,memoryKilobytes:1250*1024,stopped:false,elapsedSeconds:40,start:"c",command:"cargo"}];
 const subjects=[{id:"cargo",pid:30,parent:20,kind:"cargo",rank:1,elapsedSeconds:40,megabytes:1250,suspended:false,suspendedSeconds:0,canSuspend:true,canCancel:true}];
 const grants=[{id:"parent",pid:20,reservedMegabytes:input.parentReserved},{id:"child",pid:30,reservedMegabytes:input.growthReserved,...linked?{parentId:"parent"}:{}}];
 const observed=grantedWardenSubjectsV1(rows,subjects,grants,Date.now()),read=pid=>observed.find(x=>x.pid===pid)?.grantMegabytes??0;
 assert.equal(read(20),actual.parent,row.id);assert.equal(read(30),actual.child,row.id);
}
const multiRows=[20,30,40].map(pid=>({pid,parent:pid===20?1:20,group:20,memoryKilobytes:1,stopped:false,elapsedSeconds:1,start:String(pid),command:"x"}));
const multiSubjects=[30,40].map(pid=>({id:String(pid),pid,parent:20,kind:"cargo",rank:1,elapsedSeconds:1,megabytes:1,suspended:false,suspendedSeconds:0,canSuspend:true,canCancel:true}));
const multiGrants=[{id:"parent",pid:20,reservedMegabytes:1403},{id:"g1",pid:30,reservedMegabytes:512,parentId:"parent"},{id:"g2",pid:30,reservedMegabytes:256,parentId:"parent"},{id:"g3",pid:40,reservedMegabytes:128,parentId:"parent"}];
const multi=grantedWardenSubjectsV1(multiRows,multiSubjects,multiGrants,Date.now()),booked=pid=>multi.find(x=>x.pid===pid)?.grantMegabytes;assert.equal(booked(20),2299);assert.equal(booked(30),2171);assert.equal(booked(40),1531);
assert.equal(validate({...vectors.base,unexpected:true}),false);console.log(vectors.cases.length+" vectors, SQLite and live attribution projection agree");
