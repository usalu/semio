import {test,expect} from "bun:test";
import Ajv from "ajv";
import schema from "./🧬️.json" with {type:"json"};
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json" with {type:"json"};
import {buildInputSourceRoleV1} from "../../../../🚪️admission/🟦️.ts";
import {playgroundReleaseSourceScopeV1} from "../../🎯️release-source.mjs";

test("release source scope keeps foreign variants out of compile seeds",()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");
 try{for(const row of fixture.cases){
  const scope=playgroundReleaseSourceScopeV1(row.contribution??undefined,row.rendererRoot===null?undefined:row.rendererRoot??"framework/dev");
  const entries=(scope.metadata.semio.runtimeSourceEntries??[]).map((value:string)=>value.replace("{workspaceRoot}/",""));
  expect(scope.metadata.semio.sourceInputObservation==="freshness",row.id).toBe(row.freshness);
  expect(entries,row.id).toEqual(row.entries);
  const sql=db.query("select exists(select 1 from json_each(?1) where value=?2) present").get(JSON.stringify(entries),row.foreign) as {present:number};
  expect(sql.present,row.id).toBe(0);
  expect(scope.inputs).toContain("viteBundleSources");
  expect(buildInputSourceRoleV1(true,false,[scope.metadata.semio.sourceInputObservation]),row.id).toBe(row.freshness?"freshness":"compile");
 }}finally{db.close();}
});
