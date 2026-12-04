import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🧫️fixtures/stale-manifest.json" with {type:"json"};
import {createNxFailureTailV1,nxFailureChurnV1,settleNxRunV1} from "../../../../🏗️build/🔧️tools/🧶️nx/🪵️failure-tail/🟦️.ts";

test("a moved live tree is no failure class of the Nx output",()=>{
 const database=new Database(":memory:");
 try{
  const oracle=database.query("SELECT NULL AS code").get() as {code:string|null},kept=createNxFailureTailV1(128);kept.push(fixture.nxOutput+"\n"+"x".repeat(256));
  for(const tail of [fixture.nxOutput,"> nx run x:y\n"+fixture.nxOutput,kept.text()])expect(nxFailureChurnV1(tail,"graph")?.message??null).toBe(oracle.code);
 }finally{database.close();}
});

test("Nx never restarts the command for the moved live tree",async()=>{
 let reruns=0;
 const failure=await settleNxRunV1({code:1,tail:fixture.nxOutput},"graph",async()=>{reruns++;return{code:0,tail:""};}).catch(error=>error);
 expect(failure?.code).not.toBe(fixture.code);expect(reruns).toBe(0);
});
