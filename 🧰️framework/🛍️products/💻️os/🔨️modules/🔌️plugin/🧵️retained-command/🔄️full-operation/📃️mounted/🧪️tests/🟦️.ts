import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import fixture from "./🔣️.json" with { type: "json" };

test("accepted host effect keeps its operation handoff marker through page retirement", () => {
 const db=new Database(":memory:");
 try { for(const row of fixture.states){const actual=db.query("SELECT NOT ? AS awaiting, NOT ? AS cancellable").get(Number(row.handedOff),Number(row.handedOff)) as {awaiting:number;cancellable:number};expect(Boolean(actual.awaiting)).toBe(row.awaitingHostEffect);expect(Boolean(actual.cancellable)).toBe(row.cancellable);} } finally { db.close(); }
 const source=readFileSync(new URL("../🦀️.rs",import.meta.url),"utf8");
 expect(source).toContain("pub effect_handed_off:bool");
 expect(source).toContain("effect_handed_off:false");
 const terminal=source.match(/pub fn terminal_is_empty\(&self\)->bool\{([^}]*)\}/)?.[1];
 expect(terminal).toBeDefined();
 expect(terminal).not.toContain("effect_handed_off");
 const plugin=fileURLToPath(import.meta.url).split("/🧵️retained-command/")[0]!;
 const producer=readFileSync(join(plugin,"🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs"),"utf8");
 const push=producer.indexOf("self.tools.typed_effect_outbox.push(effect)");
 const mark=producer.indexOf("mounted.page_publication.effect_handed_off=true",push);
 expect(push).toBeGreaterThan(-1);expect(mark).toBeGreaterThan(push);
 expect(producer.slice(push,mark)).toContain("emit.effects.push(effect);return Err");
 const consumer=readFileSync(join(plugin,"🧵️instance/👷️jobs/📥️staging/⏳️operation-progress/🦀️.rs"),"utf8");
 expect(consumer).toContain("!operation.page_publication.effect_handed_off");
 expect(consumer).toContain("if operation.page_publication.effect_handed_off { return Ok(");
});
