import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {classifyPersistentFundedRetirementContinuationV1 as classify} from "./🟦️.ts";
import cases from "./continuation.json" with {type:"json"};

test("funded continuation requires authenticated unambiguous evidence",()=>{
 using db=new Database(":memory:");
 const oracle=db.query("select case when not ?1 or (?2 and ?3) or ?4='changed' or (?5 and ?4='absent' and ?6!='absent') or (not ?5 and ?4!='absent') or (?6='absent' and (?2 or ?3)) then 'refuse' when ?6='absent' then 'settle' when ?2 then 'quarantine' when ?3 then 'continue' else 'publish-absent' end result");
 for(const row of cases){const f=row.facts,expected=oracle.get(f.authenticated?1:0,f.original?1:0,f.quarantine?1:0,f.claim,f.claimRequired?1:0,f.phase) as {result:string};expect(expected.result,row.name).toBe(row.expected);expect(classify(f),row.name).toBe(row.expected);}
});
