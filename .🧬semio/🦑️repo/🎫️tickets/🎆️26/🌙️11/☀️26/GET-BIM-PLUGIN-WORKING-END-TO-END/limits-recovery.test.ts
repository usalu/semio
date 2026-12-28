import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {limitsMeasureChangeV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/⚖️judge/🟦️.ts";
import {referenceFactsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🔗️references/🟦️.ts";
import {nativeImageSystemCensusV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🔬️census/🟦️.ts";
import fixture from "./limits-recovery.json" with {type:"json"};

test("limits verdicts and reference discovery preserve authored contract",()=>{
 const db=new Database(":memory:");try{for(const row of fixture.cases){const oracle=db.query("select case when ?1 is null or ?1<=?2 then 'new' when ?3>?1 then 'worsened' else 'inherited' end as verdict").get(row.before,row.limit,row.value) as {verdict:string};expect(oracle.verdict).toBe(row.expected);expect(limitsMeasureChangeV1(row.value,row.limit,row.before??undefined)).toBe(oracle.verdict)}}finally{db.close()}
 expect([...referenceFactsV1(fixture.source).crates.keys()]).toEqual([fixture.crate]);
 expect(typeof nativeImageSystemCensusV1).toBe("function");
});
