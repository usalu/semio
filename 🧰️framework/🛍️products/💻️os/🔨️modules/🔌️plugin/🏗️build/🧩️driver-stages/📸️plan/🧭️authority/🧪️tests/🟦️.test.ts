import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {requireComponentSourceV1,requireRetainedComponentBuildV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("component source authorities are exclusive and reject forged proofs",()=>{
 const db=new Database(":memory:");
 try{for(const row of fixture.cases){
  const oracle=db.query("select case when ?1=1 and ?2=1 then 'exclusive' when ?1=1 or ?2=1 then 'forged' else 'live' end verdict").get(Number(row.prepared),Number(row.retained)) as {verdict:string};
  expect(oracle.verdict,row.id).toBe(row.expected);
  const input={...row.prepared?{preparedCut:{}}:{},...row.retained?{retainedClaim:{}}:{}};
  if(row.expected==="live")expect(requireComponentSourceV1(input as never,{} as never,{} as never)).toBeUndefined();
  else expect(()=>requireComponentSourceV1(input as never,{} as never,{} as never)).toThrow(row.expected==="exclusive"?"One component source authority required":"");
 }}finally{db.close();}
});

test("retained builds require release model and the paired private emitter",()=>{
 const db=new Database(":memory:");try{for(const row of fixture.build){const oracle=db.query("select (not ?1 and not ?2) or (?1 and ?2 and ?3='release' and ?4='model' and not ?5 and not ?6) accepted").get(Number(row.retained),Number(row.emitter),row.mode,row.facet,Number(row.emitterHeld),Number(row.emitterPin)) as {accepted:number};expect(Boolean(oracle.accepted)).toBe(row.accepted);if(row.accepted)expect(()=>requireRetainedComponentBuildV1(row)).not.toThrow();else expect(()=>requireRetainedComponentBuildV1(row)).toThrow();}}finally{db.close();}
});
