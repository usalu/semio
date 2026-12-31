import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { appendUpgradeResultV1,sameUpgradeWallsV1 } from "./upgrade-wall.mjs";
import vectors from "./upgrade-wall-vectors.json";

test("upgrade compares native wall identities and axes, independently of counts",()=>{
 using db=new Database(":memory:");
 const q=db.query("select count(*) as n from json_each(?1,'$.walls') old where not exists (select 1 from json_each(?2,'$.walls') now where now.key=old.key and json_extract(now.value,'$.axis')=json_extract(old.value,'$.axis'))");
 for(const row of vectors.cases){
  const next={walls:row.walls},actual=sameUpgradeWallsV1(vectors.before,next);
  expect(actual).toBe(row.same);
  expect((q.get(JSON.stringify(vectors.before),JSON.stringify(next)) as {n:number}).n===0).toBe(row.same);
 }
 const extra={walls:{...vectors.before.walls,extra:vectors.before.walls.a}};
 expect(sameUpgradeWallsV1(vectors.before,extra)).toBe(false);
 expect(sameUpgradeWallsV1(vectors.before,extra,true)).toBe(true);
 expect(sameUpgradeWallsV1({walls:{}},{walls:{}})).toBe(false);
 expect(sameUpgradeWallsV1(vectors.before,{walls:{a:{},b:{}}})).toBe(false);
});

test("completed language records retain exact asset and ordered checks",()=>{
 const results:any[]=[],asset={path:"/old/a",sha256:"a".repeat(64),bytes:16,rangeSha256:"b".repeat(64)},checks=[{name:"wall",pass:true}];
 appendUpgradeResultV1(results,"en",asset,checks);appendUpgradeResultV1(results,"de",asset,checks);
 expect(results).toEqual([{language:"en",asset,checks},{language:"de",asset,checks}]);
});
