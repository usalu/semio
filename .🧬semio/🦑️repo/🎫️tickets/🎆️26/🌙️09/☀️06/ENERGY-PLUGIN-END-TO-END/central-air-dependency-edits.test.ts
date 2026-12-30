import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";

test("terminal mutations explicitly opt in to the bounded design guard",()=>{
 const root="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🌬️air-loop";
 for(const path of ["🪺️add-terminal-zone","🪹️remove-terminal-zone"]){const schema=JSON.parse(readFileSync(`${root}/${path}/🧬️schema/🔣️.json`,"utf8"));expect(schema["x-semio-energy-operation"].guardAirDesign).toBe(true);expect(schema["x-semio-energy-operation"].diagnostics.referenced.code).toBe("mutation.target-referenced")}
});
test("scalar mutations use the appropriate original loop key",()=>{
 const root="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations";
 for(const [path,key] of [["🌬️air-loop/🍥️change-design-supply-air-flow","loop-id"],["🍃️outdoor-air/💰️change-economizer-enabled","outdoor-loop-id"],["🍃️outdoor-air/🦋️change-min-oa-flow","outdoor-min-oa-flow"],["🍃️outdoor-air/⛓️change-air-loop","outdoor-old-and-new-loop"]]){const op=JSON.parse(readFileSync(`${root}/${path}/🧬️schema/🔣️.json`,"utf8"))["x-semio-energy-operation"];expect(op.guardAirDesign).toBe(key);expect(op.diagnostics.referenced.code).toBe("mutation.target-referenced")}
});
test("configured minimum outdoor flow respects the supply-flow boundary",()=>{
 const db=new Database(":memory:");
 try{
  db.exec("CREATE TABLE loop(id INTEGER PRIMARY KEY, supply REAL); CREATE TABLE outdoor(loop_id INTEGER, minimum REAL); INSERT INTO loop VALUES(1,1.0); INSERT INTO outdoor VALUES(1,0.2); CREATE TRIGGER minimum_limit BEFORE UPDATE OF minimum ON outdoor WHEN NEW.minimum<0 OR NEW.minimum>(SELECT supply FROM loop WHERE id=NEW.loop_id) BEGIN SELECT RAISE(ABORT, 'minimum exceeds supply'); END");
  for(const flow of [0,0.5,1.0]){db.query("UPDATE outdoor SET minimum=? WHERE loop_id=1").run(flow);expect(db.query("SELECT minimum FROM outdoor").get()).toEqual({minimum:flow})}
  expect(()=>db.query("UPDATE outdoor SET minimum=? WHERE loop_id=1").run(1.01)).toThrow();
  expect(db.query("SELECT minimum FROM outdoor").get()).toEqual({minimum:1});
 }finally{db.close()}
});
test("outdoor-air deletion opts in to the loop-design restriction",()=>{
 const path="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🍃️outdoor-air/🍂️delete/🧬️schema/🔣️.json";
 const op=JSON.parse(readFileSync(path,"utf8"))["x-semio-energy-operation"];
 expect(op.restriction.kind).toBe("outdoor-air-design");expect(op.diagnostics.referenced.code).toBe("mutation.target-referenced");
});
test("outdoor creation refuses configured or already served loops",()=>{
 const path="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🍃️outdoor-air/🌲️create/🧬️schema/🔣️.json";
 const op=JSON.parse(readFileSync(path,"utf8"))["x-semio-energy-operation"];
 expect(op.rules.some((rule:any)=>rule.kind==="absent-air-loop-dependencies"&&rule.input==="air_loop_id")).toBe(true);
 const db=new Database(":memory:");
 try{
  db.exec("CREATE TABLE designs(loop_id INTEGER); CREATE TABLE outdoor(loop_id INTEGER UNIQUE); INSERT INTO designs VALUES (1); INSERT INTO outdoor VALUES (2)");
  const allowed=(loop:number)=>Number((db.query("SELECT (NOT EXISTS(SELECT 1 FROM designs WHERE loop_id=?) AND NOT EXISTS(SELECT 1 FROM outdoor WHERE loop_id=?)) AS allowed").get(loop,loop) as {allowed:number}).allowed)===1;
  expect(allowed(1)).toBe(false);expect(allowed(2)).toBe(false);expect(allowed(3)).toBe(true);
  db.query("INSERT INTO outdoor VALUES (?)").run(3);expect(allowed(3)).toBe(false);
 }finally{db.close()}
});
test("outdoor reassociation preserves no-op and rejects an occupied destination",()=>{
 const path="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🍃️outdoor-air/⛓️change-air-loop/🧬️schema/🔣️.json";
 const op=JSON.parse(readFileSync(path,"utf8"))["x-semio-energy-operation"];
 expect(op.guardAirDesign).toBe("outdoor-old-and-new-loop");expect(op.diagnostics.duplicate.code).toBe("mutation.duplicate-id");
 const db=new Database(":memory:");
 try{
  db.exec("CREATE TABLE outdoor(id INTEGER PRIMARY KEY, loop_id INTEGER UNIQUE); INSERT INTO outdoor VALUES(11,1),(12,2)");
  db.query("UPDATE outdoor SET loop_id=? WHERE id=?").run(1,11);
  expect(()=>db.query("UPDATE outdoor SET loop_id=? WHERE id=?").run(2,11)).toThrow();
  db.query("UPDATE outdoor SET loop_id=? WHERE id=?").run(3,11);
  expect(db.query("SELECT loop_id FROM outdoor WHERE id=11").get()).toEqual({loop_id:3});
 }finally{db.close()}
});

test("air design remains consistent across dependency edits",()=>{
 const db=new Database(":memory:");
 try {
  db.exec("CREATE TABLE loop(id INTEGER PRIMARY KEY, flow REAL); CREATE TABLE terminal(loop_id INTEGER, zone INTEGER, flow REAL); CREATE TABLE design(loop_id INTEGER, economizer INTEGER, recovery INTEGER); CREATE TABLE outdoor(loop_id INTEGER, economizer INTEGER, minimum REAL); INSERT INTO loop VALUES (1, 1.0), (2, 1.0); INSERT INTO terminal VALUES (1, 3, 1.0); INSERT INTO design VALUES (1, 1, 1); INSERT INTO outdoor VALUES (1, 1, 0.2)");
  const valid=()=>Number((db.query("SELECT COUNT(*) AS n FROM design d JOIN loop l ON l.id=d.loop_id WHERE ABS(l.flow-COALESCE((SELECT SUM(flow) FROM terminal t WHERE t.loop_id=d.loop_id),0))>0.000001*l.flow OR (SELECT COUNT(*) FROM outdoor o WHERE o.loop_id=d.loop_id)<>1 OR NOT EXISTS(SELECT 1 FROM outdoor o WHERE o.loop_id=d.loop_id AND o.economizer=d.economizer AND o.minimum<=l.flow)").get() as {n:number}).n)===0;
  expect(valid()).toBe(true);
  for(const sql of ["DELETE FROM terminal WHERE loop_id=1","UPDATE loop SET flow=2 WHERE id=1","UPDATE outdoor SET economizer=0 WHERE loop_id=1","DELETE FROM outdoor WHERE loop_id=1","UPDATE outdoor SET loop_id=2 WHERE loop_id=1","UPDATE outdoor SET minimum=2 WHERE loop_id=1","INSERT INTO outdoor VALUES (1,1,0.2)"]){db.exec("SAVEPOINT edit");db.exec(sql);expect(valid()).toBe(false);db.exec("ROLLBACK TO edit; RELEASE edit")}
  db.exec("UPDATE loop SET flow=2 WHERE id=2");expect(valid()).toBe(true);
 } finally {db.close()}
});
