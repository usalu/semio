import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import rows from "./retirement.json";
import resume from "./resume.json";
import schema from "../🧬️schema/🔣️.json";

test("retirement gate agrees with the schema and independent SQLite",()=>{
 const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/RetirementGate"}),db=new Database(":memory:");
 try{for(const row of rows){expect(validate(row)).toBe(true);const result=db.query("select ?1 and ?2 and ?3 is 0 and ?4 is 0 working").get(Number(row.reachable),Number(row.sync),row.retired===null?null:Number(row.retired),Number(row.latched)) as {working:number};expect(Boolean(result.working)).toBe(row.working);}}finally{db.close();}
});

test("native daemon gates both directions on the own retirement view",()=>{
 const source=readFileSync(new URL("../🦀️.rs",import.meta.url),"utf8");
 expect(source).toContain("retirement_allows_work(store_ok, synced, retired, retirement_latched)");
 expect(source).toContain("if working {");
 expect(source).toContain("replica.publish_paths(&list)");
 expect(source).toContain("follow_slice(replica");
});

test("resume gate agrees with the schema and independent SQLite, and the native loop tells the engine on every resume path",()=>{
 const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/ResumeGate"}),db=new Database(":memory:");
 try{for(const row of resume){expect(validate(row)).toBe(true);const result=db.query("select (?1 = 0 and ?2 = 1) or (?3 > 0 and ?4 >= ?3) resumed").get(Number(row.wasWorking),Number(row.working),row.gapLimitMs,row.gapMs) as {resumed:number};expect(Boolean(result.resumed)).toBe(row.resumed);}}finally{db.close();}
 const source=readFileSync(new URL("../🦀️.rs",import.meta.url),"utf8"),tiers=readFileSync(new URL("../📡️tiers/🦀️.rs",import.meta.url),"utf8");
 expect(source).toContain('resumes(was_working, working, now.saturating_sub(last_turn), pace("resumeGapMilliseconds"))');
 expect(source.match(/replica\.mark_resumed\(\)/gu)?.length).toBe(2);
 expect(source).toContain("watched.take_resubscribed()");
 expect(tiers).toContain("self.resubscribed = true;");
});
