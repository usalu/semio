import assert from "node:assert/strict";
import {test} from "bun:test";
import {Database} from "bun:sqlite";
import {canonicalR2CandidatesV1,nativeR2SuccessorV1} from "./wait-for-r2-release";

test("the release admits only a completed canonical lock after the failed attempt",()=>{
 const command="repo stage lock ticket/lz";
 const row=(n:number,state:string,exitCode:number|undefined,startedAtMs:number,finishedAtMs?:number,argv=command)=>({
  id:"20261229T190000000Z-"+n+"-abcdef",command:argv,state,exitCode,startedAtMs,finishedAtMs,
 });
 const failed=row(1,"failed",1,5,20);
 const candidates=[
  row(2,"finished",0,10,40),
  row(3,"running",undefined,21),
  row(4,"failed",1,21,31),
  row(5,"finished",0,23,37,command+" --other"),
  row(6,"finished",0,22,44),
  row(7,"finished",0,26,38),
  row(8,"finished",0,39,26),
 ];
 const db=new Database(":memory:");
 try{
  db.run("CREATE TABLE runs (id TEXT, command TEXT, state TEXT, code INTEGER, started INTEGER, finished INTEGER)");
  for(const entry of candidates)db.run("INSERT INTO runs VALUES (?, ?, ?, ?, ?, ?)",[entry.id,entry.command,entry.state,entry.exitCode??null,entry.startedAtMs,entry.finishedAtMs??null]);
  const expected=db.query("SELECT id FROM runs WHERE command=? AND state='finished' AND code=0 AND started>=? AND finished>=started ORDER BY finished, id").all(command,20);
  assert.deepEqual(canonicalR2CandidatesV1(candidates,failed,command).map(({id})=>({id})),expected);
  const retry=db.query("SELECT id FROM runs WHERE command=? AND state='finished' AND code=0 AND started>=? AND finished>=started ORDER BY finished DESC, id DESC LIMIT 1").get(command,20) as {id:string};
  assert.equal(nativeR2SuccessorV1(candidates,{...failed,state:"abandoned"},command)?.id,retry.id);
  assert.equal(nativeR2SuccessorV1(candidates,{...failed,state:"cancelled",exitCode:130},command)?.id,retry.id);
  assert.throws(()=>nativeR2SuccessorV1(candidates,{...failed,state:"cancelled",exitCode:0},command));
  assert.throws(()=>nativeR2SuccessorV1(candidates,{...failed,state:"running"},command));
  assert.throws(()=>canonicalR2CandidatesV1(candidates,{...failed,exitCode:0},command));
 }finally{db.close()}
});
