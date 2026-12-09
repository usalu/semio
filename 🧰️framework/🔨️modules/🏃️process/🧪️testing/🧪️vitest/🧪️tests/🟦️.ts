import { test, expect } from "bun:test";
import { readFileSync, writeFileSync, mkdtempSync, rmSync } from "node:fs";
import { join, resolve } from "node:path";
import { createRequire } from "node:module";

test("Vitest execution requires owner tool/cache policy and preserves exact budgets", async () => {
  const fixture=JSON.parse(readFileSync(resolve(import.meta.dir,"🧫️fixtures/🔣️.json"),"utf8")), schema=JSON.parse(readFileSync(resolve(import.meta.dir,"../🧬️schema/🔣️.json"),"utf8")), validate=new (createRequire(import.meta.url)("ajv").default)({strict:true}).compile(schema),api=await import("../🟦️.ts");
  expect(validate(fixture.policy)).toBe(true);
  for(const key of ["cwd","toolPath","cacheRoot","coverageDirectory"])fixture.policy[key]=resolve(fixture.policy[key]);
  fixture.expected[0]=fixture.policy.toolPath;fixture.expected[3]=resolve(fixture.expected[3]);fixture.coverage[3]=`--coverage.reportsDirectory=${fixture.policy.coverageDirectory}`;
  expect(()=>api.readVitestPolicyV1({SEMIO_VITEST_POLICY:JSON.stringify(fixture.policy)},"/foreign")).toThrow("another owner");
  expect(api.vitestArgumentsV1(fixture.policy,fixture.arguments,fixture.config,false)).toEqual(fixture.expected);
  const explicit=api.vitestArgumentsV1(fixture.policy,["--configLoader","runner",...fixture.arguments],fixture.config,false);
  expect(explicit.filter((value:string)=>value==="--configLoader")).toHaveLength(1);expect(explicit[explicit.indexOf("--configLoader")+1]).toBe("runner");
  expect(api.vitestArgumentsV1(fixture.policy,fixture.arguments,fixture.config,true)).toEqual([...fixture.expected.slice(0,12),...fixture.coverage,...fixture.arguments]);
  expect(api.testCacheDirectoryV1({SEMIO_VITEST_POLICY:JSON.stringify(fixture.policy)},"kernel")).toBe(join(fixture.policy.cacheRoot,"kernel"));
  expect(()=>api.readVitestPolicyV1({})).toThrow("Explicit Vitest policy required");
  for(const policy of [{...fixture.policy,extra:1},{...fixture.policy,budgetMs:-1},{...fixture.policy,cacheRoot:"relative"}]){expect(()=>api.readVitestPolicyV1({SEMIO_VITEST_POLICY:JSON.stringify(policy)})).toThrow();}
  expect(validate({...fixture.policy,budgetMs:-1})).toBe(false);
  expect(()=>api.testCacheDirectoryV1({SEMIO_VITEST_POLICY:JSON.stringify(fixture.policy)},"../foreign")).toThrow();
  expect(api.readVitestPolicyV1({SEMIO_VITEST_POLICY:JSON.stringify(fixture.policy),SEMIO_TEST_LEVEL:"quick"}).budgetMs).toBe(300000);
  const output=process.env.SEMIO_TEST_ARTIFACT_DIR!;expect(output).toBeTruthy();const temp=mkdtempSync(join(output,"vitest-port-"));
  try{
    const log=join(temp,"argv.json"),tool=join(temp,"tool.cjs");writeFileSync(tool,"require('node:fs').writeFileSync(process.env.VITEST_PORT_LOG,JSON.stringify(process.argv.slice(2)));");
    const policy={...fixture.policy,cwd:temp,toolPath:tool,runtime:"node",coverageRuntime:"node",cacheRoot:temp,coverageDirectory:temp};
    for(const coverage of [false,true]){await api.runVitestV1(policy,fixture.arguments,fixture.config,{...process.env,VITEST_PORT_LOG:log,SEMIO_COVERAGE:coverage?"1":"0"});expect(JSON.parse(readFileSync(log,"utf8"))).toEqual(api.vitestArgumentsV1(policy,fixture.arguments,fixture.config,coverage).slice(1));}
    const cancelled=new AbortController();cancelled.abort();await expect(api.runVitestV1(policy,[],fixture.config,process.env,cancelled.signal)).rejects.toThrow("cancelled");
    const esbuild=createRequire(import.meta.url)("esbuild"), bundle=await esbuild.build({entryPoints:[resolve(import.meta.dir,"../🟦️.ts")],bundle:true,write:false,platform:"node",format:"esm",external:["bun:sqlite"]});expect(bundle.outputFiles[0].text).not.toContain("🛍️products");
  }finally{rmSync(temp,{recursive:true,force:true});}
});

test("a policy that bounds maxWorkers bounds the Vitest worker processes unless the caller names its own", async () => {
  const fixture=JSON.parse(readFileSync(resolve(import.meta.dir,"🧫️fixtures/🔣️.json"),"utf8")), schema=JSON.parse(readFileSync(resolve(import.meta.dir,"../🧬️schema/🔣️.json"),"utf8")), validate=new (createRequire(import.meta.url)("ajv").default)({strict:true}).compile(schema),api=await import("../🟦️.ts");
  for(const key of ["cwd","toolPath","cacheRoot","coverageDirectory"])fixture.policy[key]=resolve(fixture.policy[key]);
  const unbounded=api.vitestArgumentsV1(fixture.policy,[],fixture.config,false);
  expect(unbounded.some((value:string)=>value.startsWith("--maxWorkers"))).toBe(false);
  for(const workers of [1,4,64]){
    const policy={...fixture.policy,maxWorkers:workers};expect(validate(policy)).toBe(true);
    const bounded=api.vitestArgumentsV1(policy,[],fixture.config,false),at=bounded.indexOf(`--maxWorkers=${workers}`);
    expect(at).toBeGreaterThan(bounded.indexOf("--teardownTimeout"));expect(bounded.filter((value:string)=>value.startsWith("--maxWorkers"))).toHaveLength(1);
    expect(bounded.filter((_value:string,index:number)=>index!==at)).toEqual(unbounded);
    expect(api.vitestArgumentsV1(policy,["--maxWorkers","2"],fixture.config,false).filter((value:string)=>value.startsWith("--maxWorkers"))).toEqual(["--maxWorkers"]);
    expect(api.vitestArgumentsV1(policy,["--maxWorkers=2"],fixture.config,false).filter((value:string)=>value.startsWith("--maxWorkers"))).toEqual(["--maxWorkers=2"]);
  }
  for(const workers of [0,65,1.5,"4"])expect(validate({...fixture.policy,maxWorkers:workers}),String(workers)).toBe(false);
  expect(()=>api.readVitestPolicyV1({SEMIO_VITEST_POLICY:JSON.stringify({...fixture.policy,maxWorkers:0})})).toThrow();
});

test("the Node native loader accepts transitive TypeScript configuration and preserves aliases",async()=>{
 const api=await import("../🟦️.ts"),root=process.cwd(),output=process.env.SEMIO_TEST_ARTIFACT_DIR!;
 const temp=mkdtempSync(join(output,"vitest-native-config-"));
 try{
  const policy={version:1 as const,cwd:root,toolPath:join(root,"node_modules/vitest/vitest.mjs"),runtime:"node" as const,coverageRuntime:"node" as const,cacheRoot:temp,coverageDirectory:temp,budgetMs:120000,maxWorkers:1};
  for(const coverage of ["0","1"])await api.runVitestV1(policy,["--reporter=dot"],resolve(import.meta.dir,"🧫️fixtures/🧩️native-config/config.ts"),{...process.env,SEMIO_COVERAGE:coverage});
  expect(readFileSync(join(temp,"lcov.info"),"utf8")).toContain("SF:");
 }finally{rmSync(temp,{recursive:true,force:true});}
},120000);
