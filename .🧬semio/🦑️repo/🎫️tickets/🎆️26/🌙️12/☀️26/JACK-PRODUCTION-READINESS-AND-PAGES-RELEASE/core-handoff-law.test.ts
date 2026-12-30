import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./core-handoff-law.json";
import {ShardCoreModules} from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🧊️core-modules/🟦️.ts";

test("the actual module holder shares only the same version and memory grant",async()=>{
 const db=new Database(":memory:");
 try{for(const row of fixture){
  let resolve!:()=>void;const gate=new Promise<void>(r=>resolve=r),calls:string[]=[];
  const modules=new ShardCoreModules<string>(async(url,grant)=>{calls.push(`${grant}:${url}`);await gate;return `${grant}:${url}`});
  const url="https://site.invalid/core?h=one",next=row.sameUrl?url:"https://site.invalid/core?h=two";
  const first=modules.acquire("provisional",url,undefined,row.firstGrant),second=modules.acquire("activation",next,undefined,row.secondGrant);
  modules.release("provisional");expect(modules.holders(next,row.secondGrant)).toBe(row.transferredHolds);
  const oracle=db.query("SELECT CASE WHEN ? = ? AND ? = ? THEN 1 ELSE 2 END AS loads").get(url,next,row.firstGrant,row.secondGrant) as {loads:number};
  expect(calls.length).toBe(oracle.loads);expect(calls.length).toBe(row.loads);resolve();await Promise.all([first,second]);modules.release("activation");expect(modules.entries.size).toBe(0);
 }}finally{db.close()}
});
