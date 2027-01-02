import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "./timer-supersession-counterexample.schema.json";
import fixture from "./timer-supersession-counterexample.fixture.json";
const plugin="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/";
test("outbound ownership model exposes keyed replacement counterexample",()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");
 for(const row of fixture){const result=db.query("select ?1 and not ?2 as remaining").get(Number(row.queued),Number(row.instanceClosed)) as {remaining:number};expect(Boolean(result.remaining)).toBe(row.remaining)}
 db.close();
});
test("live source shows task replacement and timer wake do not discharge that arm",()=>{
 const lane=readFileSync(plugin+"⚛️reactor/⏲️tasks/🧵️task-lane/🦀️.rs","utf8");
 const replacement=lane.slice(lane.indexOf("if let Some(key) = &key"),lane.indexOf("let reservation = match"));
 expect(replacement).toContain("executor.detach(previous)"); expect(replacement).toContain("drop(detached)"); expect(replacement).not.toContain("cancel_instance");
 const events=readFileSync(plugin+"⚛️reactor/🔄️turn/📨️event-dispatch/🦀️.rs","utf8");
 const timer=events.slice(events.indexOf("Event::Timer { id } =>"),events.indexOf("Event::Wake =>"));
 expect(timer).toContain("timers.borrow_mut().remove(id);"); expect(timer).toContain("executor.wake(id)");
});
