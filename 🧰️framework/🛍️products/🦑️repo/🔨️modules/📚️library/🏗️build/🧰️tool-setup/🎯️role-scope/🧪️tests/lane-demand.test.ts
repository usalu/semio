/** 🪢️ Law: only the dependency commands, the cache collection and the build commands that prepare Cargo in the compiler partition may birth the case-sensitive Darwin compiler lane; the answer matches an independent SQLite decision. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import rows from "./lane-demand.json" with {type:"json"};
import {isCompilerLaneDemandV1} from "../🟦️.ts";

test("compiler lane demand admits exactly the dependency sync and ensure commands, the cache collection and the build commands",()=>{
 const db=new Database(":memory:");
 const decide=db.query("SELECT (json_extract(?1,'$[0]')='dependencies' AND json_extract(?1,'$[1]') IN ('sync','ensure')) OR (json_extract(?1,'$[0]')='cache' AND json_extract(?1,'$[1]')='gc') OR json_extract(?1,'$[0]') IN ('run','run-many','test','cargo') AS demand");
 for(const row of rows){
  expect(isCompilerLaneDemandV1(row.args)).toBe(row.demand);
  expect(Boolean((decide.get(JSON.stringify(row.args)) as {demand:number|null}).demand)).toBe(row.demand);
 }
 db.close();
});
