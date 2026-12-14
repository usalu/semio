import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import corpus from "./diagnostics.json" with {type:"json"};
import corpusSchema from "./diagnostics.schema.json" with {type:"json"};
import {safeSignedJourneyFailureV1,closeSignedJourneyBrowserV1} from "../diagnostics.mjs";

test("signed browser failure and close errors never expose credential-bearing diagnostics",async()=>{
 const token="test-private-token",underlying=new Error("socket "+token,{cause:new Error("bearer "+token)});underlying.stack="stack "+token;
 expect(new Ajv({strict:true}).validate(corpusSchema,corpus)).toBe(true);const db=new Database(":memory:");try{for(const row of corpus.cases){const oracle=db.query("select case when ? then 'Signed Layout browser journey cancelled' else 'Signed Layout browser journey failed' end as message").get(row.aborted?1:0) as {message:string};const safe=safeSignedJourneyFailureV1(new Error(row.message),row.aborted);expect(safe.message).toBe(row.expected);expect(oracle.message).toBe(row.expected);expect(safe.message).not.toContain(row.message);expect(safe.cause).toBeUndefined();}}finally{db.close();}
 for(const aborted of [false,true]){const safe=safeSignedJourneyFailureV1(underlying,aborted);expect(safe.message).not.toContain(token);expect(safe.stack).not.toContain(token);expect(safe.cause).toBeUndefined();}
 await expect(closeSignedJourneyBrowserV1(Promise.reject(underlying))).rejects.toThrow("Signed Layout browser close failed");
 try{await closeSignedJourneyBrowserV1(Promise.reject(underlying));}catch(error){expect(String(error)).not.toContain(token);expect((error as Error).stack).not.toContain(token);}
});
test("signed fixture never serializes page faults, whole-page screenshots, or Hub output",()=>{
 const journey=readFileSync(new URL("../journey.mjs",import.meta.url),"utf8"),scenario=readFileSync(new URL("../../🏃️scenario.ts",import.meta.url),"utf8");
 expect(journey).not.toContain('page.screenshot({ path:');expect(journey).not.toContain("faults.push");expect(scenario).not.toContain("console.error(run.output()");expect(scenario).not.toContain("hubOutput: () => run.output()");
 expect(scenario).not.toContain("result.stderr");expect(scenario).not.toContain("assert.notStrictEqual(tokenA, tokenB)");expect(scenario).toContain("Signed Layout Hub shutdown failed");
});
