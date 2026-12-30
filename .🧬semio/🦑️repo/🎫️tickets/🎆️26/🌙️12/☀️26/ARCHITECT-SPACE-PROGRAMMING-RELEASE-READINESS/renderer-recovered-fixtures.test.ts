import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import late from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🧭️navigator-camera/late-poll.json";
import menu from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🧪️tests/🧫️fixtures/window-menu.json";

test("recovered renderer neutral fixtures match independent SQLite decisions",()=>{
 const db=new Database(":memory:");try{
  const query=db.query(`with recursive ticks(i,deadline,due,at) as (select 0,750,0,0 union all select i+1,case when json_extract(?1,'$['||i||']')>=deadline then json_extract(?1,'$['||i||']')+750 else deadline end,case when json_extract(?1,'$['||i||']')>=deadline then 1 else 0 end,json_extract(?1,'$['||i||']') from ticks where i<json_array_length(?1)) select at from ticks where due=1 order by i`);
  expect(query.all(JSON.stringify(late.pollTimes)).map((row:any)=>row.at)).toEqual(late.resyncTimes);
  const merged=db.query("select json_set(json(?1),'$.surfaceId','surface') as result").get(JSON.stringify(menu.supplied)) as {result:string};
  expect(JSON.parse(merged.result)).toEqual(menu.expected);
  expect(menu.current).not.toBe(menu.obsolete);expect(menu.opening).not.toEqual(menu.next);
 }finally{db.close()}
});
