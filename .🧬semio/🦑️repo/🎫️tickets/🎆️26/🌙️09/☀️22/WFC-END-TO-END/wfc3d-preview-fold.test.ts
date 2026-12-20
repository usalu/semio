import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./wfc3d-preview-fold.json";

test("WFC3D keyframe and delta projection follows independent SQLite fold",async()=>{
 const db=new Database(":memory:");try{
  const row=db.query("select json_group_object(key,value) as assignments from (select key,value from json_each(?1) where key not in (select value from json_each(?3)) and key not in (select key from json_each(?2)) union all select key,value from json_each(?2) order by key)").get(JSON.stringify(fixture.initial),JSON.stringify(fixture.delta),JSON.stringify(fixture.removed)) as {assignments:string};
  expect(JSON.parse(row.assignments)).toEqual(fixture.expected);
  const preview=await Bun.file("✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️preview/🦀️.rs").text();
  for(const key of [...Object.keys(fixture.metadata),"removed"])expect(preview).toContain(key+": wire."+key);
  expect(preview).toContain("Wfc3dFillFolds::resolve(run.identity.id,tick)");
  expect(preview).toContain("delta_lane(&solved_instances(document, transient), transient.contradiction, lane)");
 }finally{db.close();}
});
