import assert from "node:assert/strict";
import {test} from "bun:test";
import {Database} from "bun:sqlite";
import {requireCommittedPreparationBatchV1} from "./release-run-cut";
import fixture from "./committed-preparation-cases.json" with {type:"json"};

const digest=(n:number)=>n.toString(16).padStart(64,"0");
for(const row of fixture)test("preparation custody "+row.case,()=>{
 const stageIds=["mm","nn","mp",row.case==="exact-replacement"?"r2":"r","ne"];
 const expected=stageIds.map((id,index)=>({id,entries:[{path:"path-"+index,op:"write",base:digest(index+1),after:digest(index+20)}]}));
 const report={version:1,status:"landed",landed:stageIds,left:[],results:expected.map(({id,entries})=>({
  id,entries:structuredClone(entries),status:"landed",mode:"land",root:"runtime",landings:true,rollback:"rollback-record",unpublished:[],
 }))};
 const worker=report.results[3]!,guide=report.results[0]!;
 if(row.case==="uncommitted-member")worker.landings=false;
 if(row.case==="stale-worker")worker.entries[0]!.after=digest(99);
 if(row.case==="nonworker-drift")guide.entries[0]!.base=digest(99);
 if(row.case==="missing-file")worker.entries=[];
 if(row.case==="duplicate-entry")worker.entries.push(structuredClone(worker.entries[0]!));
 if(row.case==="missing-rollback")worker.rollback="";
 const db=new Database(":memory:");
 try{
  db.run("CREATE TABLE expected (member TEXT, path TEXT, op TEXT, base TEXT, after TEXT)");
  db.run("CREATE TABLE actual (member TEXT, path TEXT, op TEXT, base TEXT, after TEXT)");
  for(const [name,stages] of [["expected",expected],["actual",report.results]] as const)
   for(const stage of stages)for(const e of stage.entries)db.run("INSERT INTO "+name+" VALUES (?,?,?,?,?)",[stage.id,e.path,e.op,e.base,e.after]);
  const project=(name:string)=>db.query("SELECT * FROM "+name+" ORDER BY member,path").all();
  let matches=true;
  try{assert.deepEqual(project("actual"),project("expected"))}catch{matches=false}
  assert.equal(matches&&report.results.every(result=>result.landings&&!!result.rollback),row.accepted);
 }finally{db.close()}
 const verify=()=>requireCommittedPreparationBatchV1(JSON.stringify(report,null,2),expected);
 if(row.accepted)assert.deepEqual(verify(),stageIds);
 else assert.throws(verify);
});
