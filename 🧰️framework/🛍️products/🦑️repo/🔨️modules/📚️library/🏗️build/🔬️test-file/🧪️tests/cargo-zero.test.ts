import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "./cargo-zero.schema.json" with {type:"json"};
import cases from "./cargo-zero.json" with {type:"json"};
import {testFileRanNothingV1} from "../🟦️.ts";
import {testFileCargoCountsV1} from "../🧭️runner/🟦️.ts";

test("cargo zero-test verdict follows observed results",()=>{
 expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true);
 const db=new Database(":memory:");
 try{for(const row of cases){
  const counts=testFileCargoCountsV1(row.output),oracle=db.query("SELECT ?1 IS NOT NULL AND ?1 + ?2 = 0 AS refused").get(counts?.pass??null,counts?.fail??null) as {refused:number};
  expect(testFileRanNothingV1("cargo",counts,"#[test] fn selected() {}"),row.output).toBe(row.refuse);
  expect(Boolean(oracle.refused)).toBe(row.refuse);
 }}finally{db.close();}
});
