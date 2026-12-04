import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import cases from "./📋️cases.json" with {type:"json"};

test("each component Cargo pass receives its admitted job count",()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),initializer=/const cargoJobs: Readonly<Record<string, string>> = ([^;]+);/u.exec(source)?.[1];
 expect(initializer).toBeDefined();expect(source).toContain("...cargoJobs, ...inherited, RUSTC_WRAPPER");const select=Function("tokens","fleetRemote","options","cargoJobsV1","return "+initializer);
 const cargoJobsV1=(local:number,environment:Record<string,string>)=>local+Number(environment.SEMIO_UNIT_CACHE_LIGHT_SLOTS??0);
 const db=new Database(":memory:");try{for(const row of cases){const oracle=db.query("SELECT ?1 + CASE WHEN ?2 > 0 THEN CAST(?3 AS INTEGER) ELSE 0 END AS jobs").get(row.tokens,row.remote,row.light??"0") as {jobs:number};expect(oracle.jobs).toBe(row.jobs);expect(select(row.tokens,row.remote,{environment:{SEMIO_UNIT_CACHE_LIGHT_SLOTS:row.light??undefined}},cargoJobsV1)).toEqual({CARGO_BUILD_JOBS:String(oracle.jobs)});}}finally{db.close();}
});
