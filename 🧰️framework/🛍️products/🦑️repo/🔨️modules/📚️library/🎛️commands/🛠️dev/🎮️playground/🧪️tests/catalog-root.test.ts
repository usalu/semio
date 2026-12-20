import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {refuseDevV1} from "../../📖️texts/🟦️.ts";
import texts from "../../📖️texts/🔣️.json" with {type:"json"};
import {matchingCatalogRootIndexesV1} from "../🗂️catalog/🏭️provider/🟦️.ts";
import fixture from "./catalog-root.json" with {type:"json"};

test("the catalog root selection matches an independent oracle",()=>{
 const db=new Database(":memory:");
 try{
  for(const row of fixture.cases){
   const oracle=(db.query("select key from json_each(?1) where ?2 is null or value=?2 order by key").all(JSON.stringify(row.candidates),row.selected) as {key:number}[]).map(found=>found.key);
   expect(matchingCatalogRootIndexesV1(row.candidates,row.selected??undefined),row.id).toEqual(oracle);
   expect(oracle,row.id).toEqual(row.expected);
  }
 }finally{db.close();}
});

test("the refusal names the compared values in both languages",()=>{
 const error=refuseDevV1("failed","playground.select-one-declared-playground-catalog-publication-throu",fixture.refusal);
 expect(error.values).toEqual(fixture.refusal);
 for(const language of ["en","de"] as const){
  const text=(texts.messages as Record<string,Record<"en"|"de",string>>)["playground.select-one-declared-playground-catalog-publication-throu"][language];
  for(const key of Object.keys(fixture.refusal))expect(text,language+key).toContain("{"+key+"}");
 }
});
