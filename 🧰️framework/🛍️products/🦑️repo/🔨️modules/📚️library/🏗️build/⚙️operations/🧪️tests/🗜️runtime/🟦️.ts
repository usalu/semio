import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json" with {type:"json"};
import {CATALOGUE_RUNTIME_FILE_V1,CATALOGUE_RUNTIME_SOURCE_V1,catalogueRuntimeTextV1,catalogueRuntimeFromTextV1} from "../../🗜️runtime/🟦️.ts";

test("the checked-in compact catalogue is exactly what the generator writes",()=>{
 expect(readFileSync(CATALOGUE_RUNTIME_FILE_V1,"utf8")).toBe(catalogueRuntimeTextV1());
});

test("the compact catalogue parses to the authored catalogue, every text of every language included",()=>{
 const authored=JSON.parse(readFileSync(CATALOGUE_RUNTIME_SOURCE_V1,"utf8"));
 expect(JSON.parse(readFileSync(CATALOGUE_RUNTIME_FILE_V1,"utf8"))).toEqual(authored);
 expect(authored.languages).toEqual(["en","de"]);
});

test("frozen catalogue projection uses the supplied cut bytes",()=>{
 const db=new Database(":memory:");
 try{for(const row of fixture.cases){
  const oracle=db.query("select json(?1) compact").get(row.authored) as {compact:string};
  expect(catalogueRuntimeFromTextV1(row.authored),row.id).toBe(row.expected);
  expect(catalogueRuntimeFromTextV1(row.authored),row.id).toBe(oracle.compact+"\n");
  expect(catalogueRuntimeFromTextV1(row.live),row.id).not.toBe(row.expected);
 }}finally{db.close();}
 expect(()=>catalogueRuntimeFromTextV1("{" )).toThrow();
});
