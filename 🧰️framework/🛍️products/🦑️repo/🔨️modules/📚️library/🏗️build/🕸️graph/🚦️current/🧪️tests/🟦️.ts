import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {pinnedGraphQueryV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("only reusable read-only graph queries use the pinned kernel",()=>{
 using database=new Database(":memory:");
 const select=database.query(`select coalesce(json_extract($row,'$.environment.SEMIO_BUILD_REUSE_GRAPH')='true' and (
  json_extract($row,'$.arguments[0]')='graph' or
  json_extract($row,'$.arguments[0]')='show' and (
   json_extract($row,'$.arguments[1]') in ('projects','targets') or
   json_extract($row,'$.arguments[1]')='project' and json_extract($row,'$.arguments[2]') not like '-%'
    and length(json_extract($row,'$.arguments[2]'))>0
  )),0) selected`);
 for(const row of fixture){
  expect(Boolean((select.get({$row:JSON.stringify(row)}) as {selected:number}).selected),row.id).toBe(row.expected);
  expect(pinnedGraphQueryV1(row.arguments,row.environment),row.id).toBe(row.expected);
 }
});
