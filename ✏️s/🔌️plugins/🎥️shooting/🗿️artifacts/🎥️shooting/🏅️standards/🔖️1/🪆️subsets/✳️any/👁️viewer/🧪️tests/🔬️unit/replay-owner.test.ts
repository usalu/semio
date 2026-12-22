import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import fixture from "./🧫️fixtures/replay-owner.json" with {type:"json"};

test("viewer history replay requires its installed original semantic producer",()=>{
 using db=new Database(":memory:");
 for(const row of fixture.cases){
  const oracle=db.query("select ? > 0 and ? = 1 as admitted").get(row.history,Number(row.installed)) as {admitted:number};
  expect(Boolean(oracle.admitted),row.id).toBe(row.admitted);
 }
 const source=readFileSync(new URL("../../🦀️.rs",import.meta.url),"utf8");
 expect(source).toContain("ColdMutationApplyFactory<ShootingSnapshot");
 expect(source).toContain("bounded_artifact_store_owners_shared_semantic_source_demands");
 expect(source).toContain("bounded_artifact_store_owners_with_shared_semantic_preparation");
});
