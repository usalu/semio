import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {readyCapabilityAdmittedV1,readyDegradedV1,readyWithheldOfV1} from "../🟦️.ts";

test("declared degraded policy gates failures and withholds exactly the dependent capabilities",()=>{
 const db=new Database(":memory:"),oracle=db.query("select ?1 >= case when ?4 = 'case-capability' then 1 else 3 end and ?2 = 1 and ?3 in ('native','repo-mcp','dependencies','tools','workspace') and ?4 in ('stage-failed','source-transient','stage-timeout','stage-stall-exhausted','spawn-failed','case-capability') as eligible"),validate=new Ajv({strict:false}).compile(schema.definitions.Degraded);
 const stages=["native","repo-mcp","dependencies","tools","workspace"].map(name=>({name,current:false}));
 for(const row of fixture.cases){const verdict=readyDegradedV1({stages,failure:{stage:row.stage,code:row.code,nextAttemptMs:200,fault:"fault"},attempts:row.attempts,repoVerified:row.verified,now:100});expect(Boolean(verdict),row.stage).toBe(Boolean((oracle.get(row.attempts,Number(row.verified),row.stage,row.code) as {eligible:number}).eligible));expect(Boolean(verdict)).toBe(row.expected);if(verdict){expect(validate(verdict.record)).toBe(true);expect(verdict.record.capabilitiesWithheld).toEqual(row.withheld!);expect(verdict.blocked).toEqual(row.blocked!);expect(verdict.retryDue).toBe(false);expect(readyWithheldOfV1({degraded:verdict.record})).toEqual(row.withheld!);expect(readyCapabilityAdmittedV1(row.withheld,"doctor")).toBe(true);expect(readyCapabilityAdmittedV1(row.withheld,row.withheld![0]!)).toBe(false);}}
 db.close();
});

test("invalid claims do not grant capabilities or mark an unknown stage ready",()=>{
 const stages=[{name:"tools",current:false}];
 expect(readyDegradedV1({stages,failure:{stage:"native",code:"stage-failed",nextAttemptMs:200,fault:null},attempts:3,repoVerified:true,now:100})).toBeNull();
 expect(readyWithheldOfV1({degraded:{stage:"tools",capabilitiesWithheld:["invented"]}})).toEqual([]);
 expect(readyCapabilityAdmittedV1([],"invented")).toBe(false);
 expect(readyDegradedV1({stages,failure:{stage:"tools",code:"stage-failed",nextAttemptMs:100,fault:null},attempts:3,repoVerified:true,now:100})?.retryDue).toBe(true);
});
