import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
const base="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🎛️simulation-plan/🚦️run-queue/🧪️tests/🧫️fixtures/";
const fixture=await Bun.file(base+"admission-boundary.json").json();
const schema=await Bun.file(base+"admission-boundary.schema.json").json();
test("rounds and plans match independent integer bounds",()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");
 for(const v of fixture.rounds){const n=BigInt(v.before)+1n;expect(n<=4294967295n?Number(n):null).toBe(v.after);const r=db.query("select case when ?1 < 4294967295 then ?1 + 1 else null end as next").get(v.before) as any;expect(r.next).toBe(v.after);}
 for(const v of fixture.plans){const r=db.query("select ?1 <= 16 and ?2 <= 3 as ok").get(v.runs,v.axes) as any;expect(Boolean(r.ok)).toBe(v.admitted);}db.close();
});
test("queue source contains guarded round and plan admission",async()=>{
 const source=await Bun.file(base+"../../🦀️.rs").text();
 expect(source).toContain("plan.len() > MAXIMUM_RUNS");
 expect(source).toContain("run.len() > MAXIMUM_AXES");
 expect(source).toContain("self.round.checked_add(1)");
 expect(source).toContain("QueueRefusal::RoundExhausted");
});

test("queue and native law parse", async()=>{
 const Parser=(await import("web-tree-sitter")).default;await Parser.init();const parser=new Parser();
 parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//,"")));
 for(const p of [base+"../../🦀️.rs",base+"../🔬️unit/🦀️.rs"]){const tree=parser.parse(await Bun.file(p).text());expect(tree.rootNode.hasError()).toBe(false);tree.delete();}parser.delete();
});
