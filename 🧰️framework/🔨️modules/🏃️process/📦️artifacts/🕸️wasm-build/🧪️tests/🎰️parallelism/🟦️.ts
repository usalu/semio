import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import corpus from "./🔣️.json" with {type:"json"};
import * as wasm from "../../🟦️.ts";

test("WASM Cargo ceiling restricts admission and effective jobs",()=>{
 const limit=Reflect.get(wasm,"wasmCargoParallelismV1"),db=new Database(":memory:");
 expect(typeof limit).toBe("function");
 try{for(const row of corpus.cases){
  const raw=("CARGO_BUILD_JOBS" in row.environment?row.environment.CARGO_BUILD_JOBS:null)??null;
  const valid=raw!==null&&/^[0-9]+$/u.test(raw)&&Number.isSafeInteger(Number(raw))&&Number(raw)>0;
  const oracle=db.query("select min(?1, ?2) as jobs").get(row.maximum,valid?Number(raw):row.maximum) as {jobs:number};
  expect(oracle.jobs).toBe(row.expected);expect(limit(row.maximum,row.environment)).toBe(oracle.jobs);
 }}finally{db.close();}
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8");
 expect(source).toContain("maximumParallelism:wasmCargoParallelismV1(");
 expect(source).toContain("wasmCargoParallelismV1(cargoJobsV1(capacity.parallelism,environment),environment)");
 expect(source).toContain("if(!environment.MAKEFLAGS&&!environment.CARGO_MAKEFLAGS)");
});
