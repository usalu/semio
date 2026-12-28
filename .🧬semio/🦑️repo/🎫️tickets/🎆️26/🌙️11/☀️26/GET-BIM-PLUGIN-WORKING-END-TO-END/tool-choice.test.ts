import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createToolChoiceV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧰️tool-choice/🟦️.ts";
import fixture from "./tool-choice.json" with {type:"json"};

test("later tool choices supersede only an older release for the same window",()=>{
 const owner=createToolChoiceV1(),db=new Database(":memory:");
 try{
  db.run("create table events(kind text, window text, tool text, ord integer)");
  owner.chose(fixture.window,fixture.before);db.run("insert into events values ('choice',?,?,1)",[fixture.window,fixture.before]);
  const mark=owner.released();db.run("insert into events values ('release',null,null,2)");owner.delivers(fixture.input,mark);
  expect(owner.meant()).toBe("");
  owner.chose(fixture.window,fixture.after);db.run("insert into events values ('choice',?,?,3)",[fixture.window,fixture.after]);
  const oracle=db.query("select exists(select 1 from events c, events r where c.kind='choice' and r.kind='release' and c.window=? and c.ord>r.ord and c.tool!=?) as stale");
  for(const tool of [fixture.before,fixture.after,fixture.other])expect(owner.outdated(fixture.window,tool,fixture.input)).toBe(Boolean((oracle.get(fixture.window,tool) as {stale:number}).stale));
  expect(owner.outdated("other",fixture.before,fixture.input)).toBe(false);expect(owner.outdated(fixture.window,fixture.before,999)).toBe(false);expect(owner.meant()).toBe(fixture.after);
 }finally{db.close()}
});
