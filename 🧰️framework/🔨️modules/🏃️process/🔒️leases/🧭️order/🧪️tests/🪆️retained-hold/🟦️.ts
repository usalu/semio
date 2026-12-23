import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {AsyncResource} from "node:async_hooks";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import cases from "./🔣️.json" with {type:"json"};
import {LeaseOrderErrorV1,beginLeaseOrderV1,currentLeaseLineageV1,resetLeaseLedgerV1,withLeaseTaskV1} from "../../🟦️.ts";

type Case=(typeof cases)[number];
const shape={type:"array",items:{type:"object",additionalProperties:false,required:["id","holder","holderMode","holderFinished","released","waiter","waiterMode","refused"],properties:{id:{type:"string"},holder:{enum:["child","grandchild"]},holderMode:{enum:["shared","exclusive"]},holderFinished:{type:"boolean"},released:{type:"boolean"},waiter:{enum:["parent","child","unrelated"]},waiterMode:{enum:["shared","exclusive"]},refused:{type:"boolean"}}}};
const oracle=(row:Case):boolean=>{
 const db=new Database(":memory:");
 try{
  db.exec("CREATE TABLE task(id TEXT PRIMARY KEY,parent TEXT,finished INTEGER)");
  const insert=db.query("INSERT INTO task VALUES(?,?,?)");
  insert.run("parent",null,0);insert.run("unrelated",null,0);insert.run("waiting",row.waiter==="child"?"parent":null,0);
  insert.run("child","parent",row.holderFinished?1:0);insert.run("grandchild","child",row.holderFinished?1:0);
  const waiter=row.waiter==="child"?"waiting":row.waiter;
  const owner=db.query<{id:string},[string]>("WITH RECURSIVE up(id,parent,finished,depth) AS(SELECT id,parent,finished,0 FROM task WHERE id=? UNION ALL SELECT t.id,t.parent,t.finished,up.depth+1 FROM task t JOIN up ON t.id=up.parent) SELECT id FROM up WHERE finished=0 ORDER BY depth LIMIT 1").get(row.holder)!.id;
  const own=db.query<{id:string},[string,string]>("WITH RECURSIVE up(id) AS(SELECT ? UNION ALL SELECT t.parent FROM task t JOIN up ON t.id=up.id WHERE t.parent IS NOT NULL) SELECT id FROM up WHERE id=?").all(waiter,owner).length>0;
  return !row.released&&row.holderMode==="exclusive"&&own;
 }finally{db.close();}
};
const play=async(row:Case,directory:string):Promise<boolean>=>{
 const outside=AsyncResource.bind((body:()=>Promise<boolean>)=>body()),lease={release(){}};
 const begin=(mode:"shared"|"exclusive")=>{const lineage=currentLeaseLineageV1()!;return beginLeaseOrderV1({directory,resource:"fixture:retained",mode,nonblocking:false,task:lineage[0]!,ancestors:lineage.slice(1),queued:true});};
 return withLeaseTaskV1(async()=>{
  let finish=()=>{},taken=()=>{};const gate=new Promise<void>(go=>{finish=go;}),held=new Promise<void>(go=>{taken=go;});
  const take=async()=>{begin(row.holderMode as "exclusive").hold(lease);taken();if(!row.holderFinished)await gate;};
  const holder=withLeaseTaskV1(()=>row.holder==="grandchild"?withLeaseTaskV1(take):take());
  await(row.holderFinished?holder:held);
  if(row.released)lease.release();
  const wait=async():Promise<boolean>=>{const guard=begin(row.waiterMode as "exclusive");try{await guard.contention(20000);return false;}catch(error){if(!(error instanceof LeaseOrderErrorV1)||error.violation.kind!=="self-deadlock")throw error;return true;}finally{guard.finish();}};
  try{return await(row.waiter==="parent"?wait():row.waiter==="child"?withLeaseTaskV1(wait):outside(()=>withLeaseTaskV1(wait)));}finally{finish();await holder;}
 });
};
test("the retained hold cases are closed",()=>{expect(new Ajv().validate(shape,cases)).toBe(true);});
for(const row of cases)test(`retained hold: ${row.id}`,async()=>{
 const directory=mkdtempSync(join(tmpdir(),"retained-hold-"));resetLeaseLedgerV1();
 try{expect(oracle(row)).toBe(row.refused);expect(await play(row,directory)).toBe(row.refused);}finally{resetLeaseLedgerV1();rmSync(directory,{recursive:true,force:true});}
});
