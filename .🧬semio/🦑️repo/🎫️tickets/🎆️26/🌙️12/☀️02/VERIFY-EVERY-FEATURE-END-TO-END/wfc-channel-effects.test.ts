import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧪️tests/🧫️fixtures/channel-host-effects.json";
import * as runtime from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🏁️operation-completion/🟦️.ts";

test("channel replies retain only the host effects their callers consume",()=>{
 const db=new Database(":memory:");
 try{
  for(const row of fixture.cases){
   const effects=row.tags.map(tag=>({tag}));
   const sql=db.query("select value as tag, case when ?2 or (?3 and value = 'load-document') or value in ('typed-operation-pending-output','typed-operation-terminal-output','typed-operation-terminal-seen') then 'reply' else 'ambient' end as owner from json_each(?1) order by key").all(JSON.stringify(row.tags),Number(row.invocation),Number(row.media)) as {tag:string,owner:string}[];
   expect(sql.filter(effect=>effect.owner==="reply").map(effect=>effect.tag)).toEqual(row.reply);
   expect(sql.filter(effect=>effect.owner==="ambient").map(effect=>effect.tag)).toEqual(row.ambient);
   const result=runtime.partitionChannelHostEffectsV1(effects,row.invocation,row.media);
   expect(result.reply.map(effect=>effect.tag)).toEqual(row.reply);
   expect(result.unsolicited.map(effect=>effect.tag)).toEqual(row.ambient);
  }
  const lane=runtime.createUnsolicitedHostEffectsV1();
  const first: unknown[]=[];
  const second: unknown[]=[];
  const effect={dispatchAction:{req:1,action:"complete"}};
  lane.publish(1,[effect]);
  const rejected: unknown[]=[];
  const duplicate: unknown[]=[];
  const releaseRejected=lane.subscribe(1,batch=>{rejected.push(...batch);return false;});
  const release=lane.subscribe(1,batch=>{first.push(...batch);return true;});
  const releaseDuplicate=lane.subscribe(1,batch=>{duplicate.push(...batch);return true;});
  lane.subscribe(2,batch=>{second.push(...batch);return true;});
  expect(first).toEqual([effect]);
  expect(second).toEqual([]);
  expect(rejected).toEqual([effect,effect]);
  lane.publish(1,[effect]);
  expect(first).toEqual([effect,effect]);
  expect(duplicate).toEqual([]);
  lane.publish(2,[effect]);
  expect(second).toEqual([effect]);
  release();
  releaseRejected();
  releaseDuplicate();
  lane.publish(1,[effect]);
  lane.retire(1);
  lane.subscribe(1,batch=>{first.push(...batch);return true;});
  expect(first).toEqual([effect,effect]);
 }finally{db.close();}
});
