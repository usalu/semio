import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {toolWarmScopeV1,toolWarmStepsForScopeV1,TOOL_SETUP_V1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧊️cold.json" with {type:"json"};

test("readiness selects every required step and manual setup retains optional steps",()=>{
 const db=new Database(":memory:"),policy=schema.definitions.WarmScope.const,validate=new Ajv({strict:true}).compile({$ref:"#/definitions/Step",definitions:schema.definitions});
 try{for(const row of fixture.cases){const env=row.scope===null?{}:{[policy.environment]:row.scope},step={...TOOL_SETUP_V1.steps[0]!,optional:row.optional};expect(validate(step)).toBe(true);if(row.selected===null){expect(()=>toolWarmScopeV1(env)).toThrow();continue;}const actual=toolWarmStepsForScopeV1([step],toolWarmScopeV1(env));const oracle=db.query("select ?1 is null or ?2 = 0 as selected").get(row.scope,Number(row.optional)) as {selected:number};expect(actual.length===1,row.id).toBe(Boolean(oracle.selected));expect(actual.length===1,row.id).toBe(row.selected);}}finally{db.close();}
});
