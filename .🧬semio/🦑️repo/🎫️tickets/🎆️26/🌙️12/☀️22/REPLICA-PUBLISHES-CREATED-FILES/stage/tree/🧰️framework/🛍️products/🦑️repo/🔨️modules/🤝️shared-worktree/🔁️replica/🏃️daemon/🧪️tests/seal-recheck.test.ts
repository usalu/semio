/** 🔏️ The seal recheck of the native daemon: the vectors of `🔏️seal-recheck.json` are valid against `SealRecheck`, an independent SQLite query gives the same verdicts, and the loop asks the store again every turn through `SealRecheck` with the pace period while the start check stays the one that makes the daemon receive-only.
 * @see ../🧬️schema/🔣️.json `SealRecheck` */
import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import rows from "./🔏️seal-recheck.json";
import schema from "../🧬️schema/🔣️.json";
import texts from "../📖️texts/🔣️.json";

test("seal recheck agrees with the schema and independent SQLite",()=>{
 const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/SealRecheck"}),db=new Database(":memory:");
 try{
  expect(rows.length).toBeGreaterThanOrEqual(6);
  for(const row of rows){expect(validate(row),row.name).toBe(true);const result=db.query("select ?1 and ?2 and ?3 and ?4 >= ?5 due").get(Number(row.sealedOnly),Number(row.unsealed),Number(row.reachable),row.nowMs,row.dueMs) as {due:number};expect(Boolean(result.due),row.name).toBe(row.due);}
 }finally{db.close();}
});

test("the native loop rechecks the seal with the pace period and says the end of receive-only in both languages",()=>{
 const source=readFileSync(new URL("../🦀️.rs",import.meta.url),"utf8");
 expect(source).toContain('SealRecheck::new(wall_ms(), pace("sealRecheckMilliseconds")');
 expect(source).toContain("if seal.turn(options.sealed_only, &mut replica.unsealed, store_ok, now, &mut *emit) { clock.flush = now; }");
 expect(source).toContain('publish_ground() != "ok" { now + pace("heldPublishMilliseconds") }');
 expect(Number.isInteger(schema.definitions.Pace.const.heldPublishMilliseconds)).toBe(true);
 expect(Number.isInteger(schema.definitions.Pace.const.sealRecheckMilliseconds)).toBe(true);
 expect(schema.definitions.Notice.properties.event.enum).toContain("sealed");
 for(const language of ["en","de"] as const){expect(texts.messages["daemon.sealed"][language].length).toBeGreaterThan(20);expect(texts.messages["daemon.seal-unreadable"][language]).toContain("{reason}");}
});
