import {expect,test} from "bun:test";
import {mkdtempSync,readFileSync,rmSync,statSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import {collectorJournalPathV1,recordCollectorRemovalsV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const valid=()=>new Ajv({strict:false}).compile({...schema,$schema:undefined});
const rowsOf=(environment:Readonly<Record<string,string>>)=>readFileSync(collectorJournalPathV1(environment),"utf8").trim().split("\n").map(line=>JSON.parse(line));

test("every removal and every mass removal is one valid line beside the machine ledger",()=>{
 const ledger=mkdtempSync(join(tmpdir(),"collector-journal-")),environment={SEMIO_HOST_CAPACITY_DIRECTORY:ledger,SEMIO_AGENT:"agent-a"};
 try{
  recordCollectorRemovalsV1("/u/person/semio",[{path:"/u/person/.l/a",bytes:7,area:"store",why:"age"},{path:"b",bytes:null,area:"runs",why:"ended",count:3}],environment);
  expect(collectorJournalPathV1(environment)).toBe(join(ledger,"collector-journal.jsonl"));
  const rows=rowsOf(environment),check=valid();
  expect(rows.map(row=>check(row))).toEqual([true,true]);
  expect(rows.map(row=>[row.path,row.bytes,row.area,row.why,row.count,row.by,row.checkout])).toEqual([["/u/person/.l/a",7,"store","age",undefined,"agent-a","/u/person/semio"],["b",null,"runs","ended",3,"agent-a","/u/person/semio"]]);
 }finally{rmSync(ledger,{recursive:true,force:true});}
});

test("the journal stays within its bound and keeps the newest lines",()=>{
 const ledger=mkdtempSync(join(tmpdir(),"collector-journal-")),environment={SEMIO_HOST_CAPACITY_DIRECTORY:ledger},bounds={maximumBytes:4096,retainBytes:2048},policy=schema.$defs.Policy.const;
 try{
  for(let index=0;index<200;index++){
   recordCollectorRemovalsV1("/u/person/semio",[{path:"/u/person/.l/"+index,bytes:index,area:"store",why:"age"}],environment,bounds);
   expect(statSync(collectorJournalPathV1(environment)).size).toBeLessThanOrEqual(bounds.maximumBytes);
  }
  const rows=rowsOf(environment),check=valid();
  expect(rows.every(row=>check(row))).toBe(true);
  expect(rows.at(-1).bytes).toBe(199);
  expect(policy.retainBytes).toBeLessThan(policy.maximumBytes);
 }finally{rmSync(ledger,{recursive:true,force:true});}
});
