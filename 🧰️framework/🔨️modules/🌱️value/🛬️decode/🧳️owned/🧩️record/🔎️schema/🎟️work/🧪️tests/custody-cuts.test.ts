import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import fixture from "./custody-cuts.json" with {type:"json"};
import schema from "./custody-cuts.schema.json" with {type:"json"};

test("metadata interruption law conserves the original funded turns",()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);using db=new Database(":memory:");for(const cut of fixture.cuts){const result=db.query("select ?1-2 as spent, ?2-?3 as remaining, ?4+(?2-?3) as totalPosts").get(cut.deniedQuote,fixture.totalWork,cut.spentWork,cut.acceptedPosts);expect(result).toEqual({spent:cut.spentWork,remaining:cut.remainingWork,totalPosts:fixture.totalPosts});}
 const source=readFileSync(new URL("./🦀️.rs",import.meta.url),"utf8"),start=source.indexOf("fn metadata_work_interruption_resumes_without_replaying_the_key"),end=source.indexOf("\n#[test]",start),testSource=source.slice(start,end);expect(start).toBeGreaterThan(0);expect(testSource).toContain("include_str!(\"custody-cuts.json\")");expect(testSource).toContain("wallet.fuel");expect(testSource).toContain("wallet.post_calls");expect(testSource).toContain("matcher.advance_pending()");expect(testSource).toContain("matcher.terminal_is_empty()");
});
