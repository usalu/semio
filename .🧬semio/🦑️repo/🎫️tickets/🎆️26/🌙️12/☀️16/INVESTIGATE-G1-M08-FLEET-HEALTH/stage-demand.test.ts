import {afterAll, expect, test} from "bun:test";
import {mkdirSync, rmSync} from "node:fs";
import {join} from "node:path";
import {makeFixtureWorkspaceV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests/🧫️fixtures/🟦️.ts";
import {startImplementationV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔣️.json";
import vectors from "./stage-demand-vectors.json";

const generated=join(import.meta.dir,"🗑️generated"),roots:string[]=[];
mkdirSync(generated,{recursive:true});
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

for(const vector of vectors)test(vector.name,async()=>{
 const root=makeFixtureWorkspaceV1("A",generated),demands:unknown[]=[];
 roots.push(root);
 const previousExit=process.exitCode;
 try{
  await startImplementationV1(root,["repo","cache","verify"],{SEMIO_REPO_SEAL:"sealed",...(vector.stage?{[policy.promotion.stage.environment]:policy.promotion.stage.value}:{})},{
   promotionCapacity:(environment,_say,signal,work)=>work(environment,signal??new AbortController().signal),
   promote:async(_root,_entry,_environment,_write,_stage,_generation,demand)=>{
    demands.push((demand as {waitForLeader?:boolean}|undefined)?.waitForLeader===true);
    return {status:"busy",pointer:{digest:"a".repeat(64)}};
   }
  });
  expect(demands.length).toBeGreaterThan(0);
  expect(demands.every(value=>value===vector.waitForLeader)).toBe(true);
 }finally{process.exitCode=previousExit??0;}
});
