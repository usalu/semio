import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🧪️retirement-bind.json";
import {bindCreatorRetirementIdentitiesV1} from "./🟦️.ts";

test("creator retirement binds both identities across a consistent device rebound",()=>{
 using db=new Database(":memory:");
 for(const row of fixture.cases){
  const expected=db.query("select case when json_extract(?1, '$.directory.ino')=json_extract(?2, '$.directory.ino') and json_extract(?1, '$.root.ino')=json_extract(?2, '$.root.ino') and json_extract(?1, '$.directory.mode')=json_extract(?2, '$.directory.mode') and (json_extract(?1, '$.root.mode')=json_extract(?2, '$.root.mode') or (json_extract(?1, '$.root.mode') & ~146)=json_extract(?2, '$.root.mode')) and (json_extract(?1, '$.directory.dev')=json_extract(?1, '$.root.dev'))=(json_extract(?2, '$.directory.dev')=json_extract(?2, '$.root.dev')) then 1 else 0 end valid").get(JSON.stringify(fixture.recorded),JSON.stringify(row.current)) as {valid:number};
  expect(Boolean(expected.valid),row.name).toBe(row.valid);
  expect(bindCreatorRetirementIdentitiesV1(fixture.recorded,row.current),row.name).toBe(row.valid);
 }
});
