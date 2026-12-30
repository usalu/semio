import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";

const root="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations";
const sources=[
 ["🌬️air-loop/🥀️delete","air_loop_id"], ["🎚️setpoint/🍄️delete","setpoint_manager_id"],
 ...["🕐️fixed-schedule/📍️delete","🕒️day-schedule/🌓️delete","🗓️week-schedule/🕖️delete","📆️year-schedule/📕️delete","📈️time-series/🎞️delete"].map(path=>[path,"availability_schedule_id"]),
];
test("referenced central-air dependencies cannot be removed",()=>{
 const db=new Database(":memory:");
 try {
  db.exec("PRAGMA foreign_keys=ON; CREATE TABLE parent(id INTEGER PRIMARY KEY); CREATE TABLE design(id INTEGER PRIMARY KEY, ref INTEGER REFERENCES parent(id) ON DELETE RESTRICT); INSERT INTO parent VALUES (7), (8); INSERT INTO design VALUES (1, 7)");
  for(const [path,field] of sources){
   const schema=JSON.parse(readFileSync(`${root}/${path}/🧬️schema/🔣️.json`,"utf8"));
   const restriction=schema["x-semio-energy-operation"].restriction;
   const guards=restriction.kind==="all"?restriction.sources:[restriction];
   expect(guards.some((guard:any)=>guard.collection==="air_system_designs"&&guard.field===field&&guard.storage==="direct")).toBe(true);
   expect(()=>db.query("DELETE FROM parent WHERE id=7").run()).toThrow();
  }
  db.query("DELETE FROM parent WHERE id=8").run();
  expect(db.query("SELECT id FROM parent").all()).toEqual([{id:7}]);
 } finally {db.close()}
});
