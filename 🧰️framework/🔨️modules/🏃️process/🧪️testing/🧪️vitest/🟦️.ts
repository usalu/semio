import type{VitestPolicyV1}from"./📋️contract/🟦️.ts";
export type{VitestPolicyV1}from"./📋️contract/🟦️.ts";
import { readFileSync } from "node:fs";
import { isAbsolute, join, resolve } from "node:path";
import { validateJsonSchemaSubset } from "../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { isTestLevel, TEST_LEVEL_BUDGET_MS } from "../🎚️budget/🟦️.ts";
import { runBudgetedTestCommand, type TestCommandOptions } from "../🎛️execution/🟦️.ts";

const schema=JSON.parse(readFileSync(new URL("./🧬️schema/🔣️.json",import.meta.url),"utf8"));
function admit(policy:VitestPolicyV1):VitestPolicyV1{
  if(validateJsonSchemaSubset(schema,policy).length||![policy.cwd,policy.toolPath,policy.cacheRoot,policy.coverageDirectory].every(isAbsolute))throw Error("Invalid Vitest owner policy");
  return policy;
}

/** 🔐️ Refuses missing storage/tool authority before loading a test config. */
export function readVitestPolicyV1(environment:Readonly<Record<string,string|undefined>>,ownerCwd?:string):VitestPolicyV1{
  if(!environment.SEMIO_VITEST_POLICY)throw Error("Explicit Vitest policy required");
  const policy=admit(JSON.parse(environment.SEMIO_VITEST_POLICY));
  if(ownerCwd!==undefined&&resolve(ownerCwd)!==policy.cwd)throw Error("Vitest policy belongs to another owner");
  const budgetMs=environment.SEMIO_TEST_BUDGET_MS!==undefined?Number(environment.SEMIO_TEST_BUDGET_MS):isTestLevel(environment.SEMIO_TEST_LEVEL)?TEST_LEVEL_BUDGET_MS[environment.SEMIO_TEST_LEVEL]:policy.budgetMs;
  return admit({...policy,budgetMs});
}

/** 📁️ Selects one safe cache leaf under the explicit caller's root. */
export function testCacheDirectoryV1(environment:Readonly<Record<string,string|undefined>>,id:string):string{
  if(!/^[A-Za-z0-9_-]+$/u.test(id))throw Error("Invalid test cache identity");
  return join(readVitestPolicyV1(environment).cacheRoot,id);
}

/** 📋️ Preserves owning config resolution, argument order and report semantics; a policy that bounds `maxWorkers` bounds the worker processes unless the caller names its own (measured on the course suite: 11 processes and 2.1 GB peak by default, 1.4 GB with 4 workers at the same CPU time); configs load natively so Node and Bun see the same module graph. */
export function vitestArgumentsV1(policy:VitestPolicyV1,args:readonly string[],config:string,coverage:boolean):string[]{
  admit(policy);if(!config)throw Error("Explicit Vitest config required");
  const ms=String(policy.budgetMs);
  return [policy.toolPath,"run","--config",resolve(policy.cwd,config),...(args.some(arg=>arg==="--configLoader"||arg.startsWith("--configLoader="))?[]:["--configLoader","native"]),"--testTimeout",ms,"--hookTimeout",ms,"--teardownTimeout",ms,...(policy.maxWorkers===undefined||args.some(arg=>arg==="--maxWorkers"||arg.startsWith("--maxWorkers="))?[]:[`--maxWorkers=${policy.maxWorkers}`]),...(coverage?["--coverage.enabled","--coverage.provider=v8","--coverage.reporter=lcovonly",`--coverage.reportsDirectory=${policy.coverageDirectory}`]:[]),...args];
}

/** ⏱️ Runs the supplied test tool with cancellation and its exact wall-clock budget. */
export async function runVitestV1(policy:VitestPolicyV1,args:readonly string[],config:string,environment:Readonly<Record<string,string|undefined>>,signal?:AbortSignal,captureStdout?:TestCommandOptions["captureStdout"]):Promise<void>{
  const coverage=environment.SEMIO_COVERAGE==="1";
  const runtime=coverage?policy.coverageRuntime:policy.runtime;
  await runBudgetedTestCommand(runtime,[...runtime==="node"?["--experimental-transform-types"]:[],...vitestArgumentsV1(policy,args,config,coverage)],{cwd:policy.cwd,env:environment,budgetMs:policy.budgetMs,signal,throwOnFailure:true,...(captureStdout?{captureStdout}:{})});
}
