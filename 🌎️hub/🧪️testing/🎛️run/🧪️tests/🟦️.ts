import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1,createRequestedIssuedResourceControlV1} from "../../../../🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {HUB_CAD_ROOT_TEST_MILLISECONDS_V1,hubVitestBudgetsV1,hubCadExecutionRouteV1,hubCadDependencyOwnerV1} from "../📏️budget/🟦️.ts";
import {vitestArgumentsV1} from "../../../../🧰️framework/🔨️modules/🏃️process/🧪️testing/🧪️vitest/🟦️.ts";
import {join} from "node:path";
import fixture from "./🔣️budget.json" with {type:"json"};
import schema from "./🧬️budget.json" with {type:"json"};

test("only the exact authenticated CAD root receives its declared finite budgets",()=>{
 const validate=new Ajv().compile(schema);expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true);
 const db=new Database(":memory:"),oracle=db.query("SELECT CASE WHEN ? = 1 AND ? = ? AND ? = ? AND ? = 1 AND ? = ? AND (? = 0 OR (? = 1 AND ? IN (\"--reporter=default\",\"--reporter=basic\",\"--reporter=dot\",\"--reporter=verbose\"))) THEN 1 ELSE 0 END AS selected");
 for(const row of fixture.cases){
  const request={scenario:row.scenario,backend:row.backend,level:row.level,arguments:[...row.patterns.map(value=>"--testNamePattern="+value),...("extraArgs" in row ? row.extraArgs : [])]} as never;
  const got=hubVitestBudgetsV1(request,row.enabled),selected=Boolean((oracle.get(Number(row.enabled),row.scenario,"two-client-document",row.backend,"sqlite",row.patterns.length,row.patterns[0]??"","authenticated CAD root","extraArgs" in row?row.extraArgs.length:0,"extraArgs" in row?row.extraArgs.length:0,"extraArgs" in row?row.extraArgs[0]??"":"") as {selected:number}).selected);
  expect(got.testMs,row.name).toBe(row.testMs);expect(got.phaseMs,row.name).toBe(row.phaseMs);expect(got.cadRoot,row.name).toBe(selected);expect(hubCadExecutionRouteV1(got.cadRoot),row.name).toBe(selected?"owned":"vitest");expect(hubCadDependencyOwnerV1(got.cadRoot),row.name).toBe(selected?"🌎️hub":".");
  if(selected){expect(got.testMs,row.name).toBe(HUB_CAD_ROOT_TEST_MILLISECONDS_V1);expect(got.phaseMs,row.name).toBeGreaterThan(got.testMs);}
  const root=process.cwd(),args=vitestArgumentsV1({version:1,cwd:root,toolPath:join(root,"node_modules/vitest/vitest.mjs"),runtime:"node",coverageRuntime:"node",cacheRoot:join(root,".cache"),coverageDirectory:join(root,".coverage"),budgetMs:got.testMs},[],"config.ts",false);expect(args[args.indexOf("--testTimeout")+1],row.name).toBe(String(row.testMs));
 }
 db.close();
});

test("finite Original bounds the CAD workflow",async()=>{
 const request={scenario:"two-client-document",backend:"sqlite",level:"long",arguments:["--testNamePattern=authenticated CAD root"]} as const,budget=hubVitestBudgetsV1(request,true);
 for(const maximum of [budget.phaseMs+60000,10000])await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:cad-budget",maximumElapsedMilliseconds:maximum},{},Date.now()),async invocation=>{
  const phase=createIssuedResourceControlV1(invocation,"hub:e2e",budget.phaseMs),scenario=createRequestedIssuedResourceControlV1(phase,budget.testMs),remaining=scenario.remainingMilliseconds();
  expect(remaining).not.toBeNull();expect(remaining!).toBeGreaterThan(Math.min(maximum,budget.testMs)-2000);expect(remaining!).toBeLessThanOrEqual(Math.min(maximum,budget.testMs));
 });
});
