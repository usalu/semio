import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {calmByPollingV1,COMMIT_CALM_TURNS_V1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🤫️commit-order/🟦️.ts";
import fixture from "./commit-order.json" with {type:"json"};

test("a busy reply resets the consecutive calm poll count",async()=>{
 const db=new Database(":memory:");
 try{
  const rows=db.query("select cast(key as integer)+1 as n from json_each(?1) where value = 0 and not exists (select 1 from json_each(?1) p where cast(p.key as integer) between cast(json_each.key as integer)-?2+1 and cast(json_each.key as integer) and p.value != 0) and cast(key as integer)+1>=?2 order by n limit 1").get(JSON.stringify(fixture.answers),fixture.calm) as {n:number};
  expect(rows.n).toBe(fixture.expectedPolls);expect(COMMIT_CALM_TURNS_V1).toBe(fixture.calm);
  let calls=0;const result=await calmByPollingV1({poll:async()=>({moreWork:fixture.answers[calls++]!}),now:()=>0,turn:async()=>{},wait:()=>new Promise(()=>{})},100);
  expect(result).toBe(true);expect(calls).toBe(rows.n);
 }finally{db.close()}
});
