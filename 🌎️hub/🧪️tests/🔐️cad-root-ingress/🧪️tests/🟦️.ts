import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import schema from "../🧬️schema/🔣️.json";
import policy from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧬️schema/🔣️.json";
import {CAD_ROOT_COMPLETION_MARKER_V1,requireCadRootCompletionV1} from "../../../🧪️testing/🎛️run/🧾️completion/🟦️.ts";

test("CAD root ingress cases satisfy their schema and the protocol marker",()=>{
 const validate=new Ajv({strict:true}).compile(schema.definitions.Cases);
 expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true);
 expect(schema.definitions.Protocol.const.completionMarker).toBe(CAD_ROOT_COMPLETION_MARKER_V1);
});

test("CAD root ingress accepts exactly one terminal marker line, matching a SQL oracle",()=>{
 using db=new Database(":memory:");
 const query=db.query("SELECT count(*)=1 AS accepted FROM (WITH RECURSIVE s(line,rest) AS (SELECT '', replace(?1,char(13),'')||char(10) UNION ALL SELECT substr(rest,1,instr(rest,char(10))-1),substr(rest,instr(rest,char(10))+1) FROM s WHERE rest<>'') SELECT line FROM s WHERE line=?2)");
 for(const row of fixture.cases){
  const oracle=query.get(row.output,CAD_ROOT_COMPLETION_MARKER_V1) as {accepted:number};
  let actual=true;try{requireCadRootCompletionV1(row.output);}catch{actual=false;}
  expect(Boolean(oracle.accepted),row.output).toBe(row.accepted);
  expect(actual,row.output).toBe(row.accepted);
 }
});

test("CAD root ingress project names follow the test-file project grammar",()=>{
 const validate=new Ajv({strict:false}).compile(policy.definitions.Table.properties.project);
 const pattern=new RegExp(policy.definitions.Table.properties.project.pattern,"u");
 for(const row of fixture.projects){
  expect(validate(row.value),row.value).toBe(row.accepted);
  expect(pattern.test(row.value),row.value).toBe(row.accepted);
 }
});
