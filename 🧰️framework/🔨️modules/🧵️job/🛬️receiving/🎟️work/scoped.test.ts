import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import cases from "./scoped.json";

test("typed Source operations use the scoped custody contract",()=>{
 const work=readFileSync(new URL("./🦀️.rs",import.meta.url),"utf8");
 const context=readFileSync(new URL("../../⏱️context/🛬️observed/🦀️.rs",import.meta.url),"utf8");
 const db=new Database(":memory:");
 expect(work).toContain("ReceiveScoped{");
 expect(work).toMatch(/is_typed\(&self\).*ReceiveScoped/);
 expect((context.match(/OriginalReceivingOperation::ReceiveScoped\s*\{/g)??[]).length).toBe(cases.length);
 for(const row of cases) expect(Boolean((db.query("select ? = 'observed' as observed").get(row.case) as {observed:number}).observed)).toBe(row.observed);
 db.close();
});
