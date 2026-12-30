import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {budgetOfSelectionV1,scopeBudgetGuardV1,declarationIndexV1,issueScopeAuthorityV1,judgeScopeBudgetV1,producerIndexV1,refuseOverBudgetV1,sourceBoundaryPreflightV1,verdictFromTraceV1,declaredBudgetV1} from "../🟦️.ts";
import {closeBuildOwnerAdmissionV1} from "../../🟦️.ts";
import {admitSelectedBuildOwnersV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const oracle=()=>{const r=spawnSync(process.platform==="win32"?"python":"python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});expect(r.status,r.stderr).toBe(0);return JSON.parse(r.stdout);};
const index=()=>declarationIndexV1(fixture.owners as any);

test("scopes, producer index and boundary preflight equal the Python oracle",()=>{
 const expected=oracle(),idx=index();
 expect(fixture.scopes.map(tasks=>issueScopeAuthorityV1(idx,tasks).owners)).toEqual(expected.scopes);
 expect(producerIndexV1(idx)).toEqual(expected.producers);
 const got=sourceBoundaryPreflightV1(fixture.rows,fixture.limits);
 expect(got.failures.map(f=>[f.file,f.rule,f.value,f.limit,f.margin])).toEqual(expected.failures);
 expect(got.tightest).toBe(expected.tightest);
});

test("the index and the authority are content-addressed and independent of declaration order",()=>{
 const a=index(),b=declarationIndexV1([...fixture.owners].reverse() as any);
 expect(b.digest).toBe(a.digest);
 const x=issueScopeAuthorityV1(a,["app:build"]),y=issueScopeAuthorityV1(b,["app:build"]);
 expect(y.digest).toBe(x.digest);
 expect(issueScopeAuthorityV1(a,["app:test"]).digest).not.toBe(x.digest);
 expect(()=>issueScopeAuthorityV1(a,["nope:build"])).toThrow("graph.unknown-canonical-build-owner");
});

test("a budget refuses with the numbers, the kinds and the heaviest admitters in both languages",()=>{
 const scope=issueScopeAuthorityV1(index(),["app:test"]),ok=judgeScopeBudgetV1("app:test",scope,10),bad=judgeScopeBudgetV1("app:test",scope,2);
 expect(ok.over).toBe(0);expect(bad.over).toBe(scope.owners.length-2);expect(bad.heavy[0]!.admitted).toBeGreaterThan(0);
 const error=refuseOverBudgetV1(bad);
 expect(error.message).toContain("budget 2");expect(error.message).toContain("Budget 2");expect(error.message).toContain(bad.heavy[0]!.owner);
 expect(declaredBudgetV1("a:b",[{project:"a",target:"b",owners:7}])).toBe(7);expect(declaredBudgetV1("a:c",[])).toBeUndefined();
});

test("the admission walk refuses at the pass that crosses the budget",async()=>{
 const owners=new Map(fixture.owners.map(o=>[o.name,o as any])),registry={version:1 as const,owners:fixture.owners.map(o=>({name:o.name,root:o.name,manifest:o.name+"/📋️project.json",packages:[]})),catalogProviders:[]};
 const inspect=async(owner:{name:string},targets:readonly string[])=>{const o=owners.get(owner.name);return{project:{name:o.name,targets:Object.fromEntries(Object.entries(o.targets).map(([k,v])=>[k,{dependsOn:v}]))},files:[],dependencies:o.dependencies,...(o.generated?{generatedDependencies:o.generated}:{})};};
 const selection={kind:"tasks" as const,tasks:[{project:"app",target:"test"}]};
 await expect(closeBuildOwnerAdmissionV1(selection,registry,inspect as any,undefined,undefined,undefined,undefined,{limit:2,refuse:trace=>{throw refuseOverBudgetV1(verdictFromTraceV1("app:test",trace,2));}})).rejects.toThrow("budget 2");
 const whole=await closeBuildOwnerAdmissionV1(selection,registry,inspect as any,undefined,undefined,undefined,undefined,{limit:99,refuse:()=>{throw Error("never");}});
 expect(whole.owners).toEqual(oracle().scopes[1]);
});

const limits={rows:[{project:"a",target:"b",owners:5},{project:"c",target:"d",owners:7},{project:"g",target:"all",aggregate:["a:b","c:d"]},{project:"g",target:"open",aggregate:["a:b","x:y"]},{project:"g",target:"nest",aggregate:["g:all","a:b"]}],fallback:1000,selections:[{kind:"all"},{kind:"tasks",tasks:[{project:"g",target:"all"}]},{kind:"tasks",tasks:[{project:"g",target:"open"}]},{kind:"tasks",tasks:[{project:"g",target:"nest"}]},{kind:"tasks",tasks:[{project:"g",target:"all"},{project:"a",target:"b"}]},{kind:"tasks",tasks:[{project:"a",target:"b"}]},{kind:"tasks",tasks:[{project:"a",target:"b"},{project:"c",target:"d"}]},{kind:"tasks",tasks:[{project:"a",target:"b"},{project:"x",target:"y"}]},{kind:"owners",projects:["a","c"],exclude:[]},{kind:"owners",projects:["a"],exclude:[],targets:["b"]}]};

test("an aggregate budget row derives its limit from its prerequisites and refuses a cycle",()=>{
 const rows=[{project:"a",target:"b",owners:5},{project:"g",target:"all",aggregate:["a:b","c:d"]}];
 expect(declaredBudgetV1("g:all",rows,1000)).toBe(1005);
 expect(declaredBudgetV1("g:all",[...rows,{project:"c",target:"d",owners:7}],1000)).toBe(12);
 expect(()=>declaredBudgetV1("p:q",[{project:"p",target:"q",aggregate:["r:s"]},{project:"r",target:"s",aggregate:["p:q"]}],1000)).toThrow("Acyclic aggregate budget rows required");
});

test("every aggregate row of the shipped budget schema names declared or defaulted prerequisites and derives a finite limit",()=>{
 for(const row of schema.budgets as {project:string;target:string;aggregate?:string[]}[])if(row.aggregate)expect(declaredBudgetV1(row.project+":"+row.target)).toBeGreaterThan(0);
});

test("the budget of a selection equals the Python oracle: declared rows add up, an undeclared name brings the default ceiling, the whole graph has none",()=>{
 const r=spawnSync(process.platform==="win32"?"python":"python3",["-I",fileURLToPath(new URL("./🐍️limits.py",import.meta.url))],{input:JSON.stringify(limits),encoding:"utf8"});expect(r.status,r.stderr).toBe(0);
 const expected=JSON.parse(r.stdout);
 expect(limits.selections.map(selection=>budgetOfSelectionV1(selection as any,limits.rows,limits.fallback)??null)).toEqual(expected);
 expect(budgetOfSelectionV1({kind:"tasks",tasks:[{project:"nothing",target:"declared"}]})!.limit).toBe(schema.defaultOwners);
 expect(schema.defaultOwners).toBeGreaterThan(621);
});

test("the measured Layout activation alone receives its bounded owner allowance",()=>{
 const row=fixture.measuredBudget,selections=[{kind:"tasks",tasks:[{project:row.project,target:row.target}]},{kind:"tasks",tasks:[{project:row.project,target:row.otherTarget}]}],input={rows:schema.budgets,fallback:schema.defaultOwners,selections};
 const oracle=spawnSync(process.platform==="win32"?"python":"python3",["-I",fileURLToPath(new URL("./🐍️limits.py",import.meta.url))],{input:JSON.stringify(input),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);const actual=selections.map(selection=>budgetOfSelectionV1(selection as any));expect(actual).toEqual(JSON.parse(oracle.stdout));
 expect(actual[0]!.limit).toBe(row.limit);expect(actual[1]!.limit).toBe(schema.defaultOwners);
 expect(schema.budgets.find(item=>item.project===row.project&&item.target===row.target)?.measured).toBe(row.measured);
 expect(scopeBudgetGuardV1(selections[0] as any)!.limit).toBe(row.limit);
});

for(const row of [fixture.reactBudget,fixture.processReleaseBudget,fixture.shootingReleaseBudget,fixture.shootingLocalSiteBudget,fixture.rewritingReleaseBudget,fixture.blockSiteBudget,fixture.flowSiteBudget,fixture.bimReleaseBudget])test(`${row.target} has a bounded allowance above its observed refusal`,()=>{
 const selections=[{kind:"tasks" as const,tasks:[{project:row.project,target:row.target}]},{kind:"tasks" as const,tasks:[{project:row.project,target:row.otherTarget}]}];
 const result=spawnSync(process.platform==="win32"?"python":"python3",["-I",fileURLToPath(new URL("./🐍️limits.py",import.meta.url))],{input:JSON.stringify({rows:schema.budgets,fallback:schema.defaultOwners,selections}),encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);const budgets=selections.map(selection=>budgetOfSelectionV1(selection));
 expect(budgets).toEqual(JSON.parse(result.stdout));expect(budgets[0]!.limit).toBe(row.limit);expect(budgets[1]!.limit).toBe(schema.defaultOwners);
 expect(row.observedAtRefusal).toBeGreaterThan(schema.defaultOwners);expect(row.observedAtRefusal).toBeLessThan(row.limit);
 expect(schema.budgets.find(item=>item.project===row.project&&item.target===row.target)?.observedAtRefusal).toBe(row.observedAtRefusal);
});

test("CAD Dev prototype has a bounded allowance above its observed refusal",()=>{
 const row=fixture.cadPrototypeBudget,selections=[{kind:"tasks" as const,tasks:[{project:row.project,target:row.target}]},{kind:"tasks" as const,tasks:[{project:row.project,target:row.otherTarget}]}];
 const result=spawnSync(process.platform==="win32"?"python":"python3",["-I",fileURLToPath(new URL("./🐍️limits.py",import.meta.url))],{input:JSON.stringify({rows:schema.budgets,fallback:schema.defaultOwners,selections}),encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 const budgets=selections.map(selection=>budgetOfSelectionV1(selection));
 expect(budgets).toEqual(JSON.parse(result.stdout));
 expect(budgets[0]!.limit).toBe(row.limit);
 expect(budgets[1]!.limit).toBe(schema.defaultOwners);
 expect(row.observedAtRefusal).toBeLessThan(row.limit);
});

test("BIM React activation has a bounded allowance above its observed refusal, the generated BIM React dev target shares it",()=>{
 const row=fixture.bimReactBudget,selections=[{kind:"tasks" as const,tasks:[{project:row.project,target:row.target}]},{kind:"tasks" as const,tasks:[{project:row.project,target:"dev-bim-react-prototype"}]},{kind:"tasks" as const,tasks:[{project:row.project,target:row.otherTarget}]}];
 const result=spawnSync(process.platform==="win32"?"python":"python3",["-I",fileURLToPath(new URL("./🐍️limits.py",import.meta.url))],{input:JSON.stringify({rows:schema.budgets,fallback:schema.defaultOwners,selections}),encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 const budgets=selections.map(selection=>budgetOfSelectionV1(selection));
 expect(budgets).toEqual(JSON.parse(result.stdout));
 expect(budgets.map(budget=>budget!.limit)).toEqual([row.limit,row.limit,schema.defaultOwners]);
 expect(row.observedAtRefusal).toBeGreaterThan(schema.defaultOwners);expect(row.observedAtRefusal).toBeLessThan(row.limit);
 expect(schema.budgets.find(item=>item.project===row.project&&item.target===row.target)?.observedAtRefusal).toBe(row.observedAtRefusal);
});

test("the stdio component whose artifact owners are admitted by file edges has its own measured allowance, every other target the shared ceiling",()=>{
 const row=fixture.measuredStdioBudget,selections=[{kind:"tasks",tasks:[{project:row.project,target:row.target}]},{kind:"tasks",tasks:[{project:row.project,target:row.otherTarget}]}],input={rows:schema.budgets,fallback:schema.defaultOwners,selections};
 const oracle=spawnSync(process.platform==="win32"?"python":"python3",["-I",fileURLToPath(new URL("./🐍️limits.py",import.meta.url))],{input:JSON.stringify(input),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);const actual=selections.map(selection=>budgetOfSelectionV1(selection as any));expect(actual).toEqual(JSON.parse(oracle.stdout));
 expect(actual[0]!.limit).toBe(row.limit);expect(actual[1]!.limit).toBe(schema.defaultOwners);
 expect(row.measured).toBeLessThanOrEqual(row.limit);expect(row.measured).toBeGreaterThan(schema.defaultOwners);
 expect(schema.budgets.find(item=>item.project===row.project&&item.target===row.target)?.measured).toBe(row.measured);
});

test("the guard is the budget argument of the real admission walk: a focused target over its declared budget is refused with a typed bilingual verdict naming kinds and admitters, one within it is closed",async()=>{
 const owners=new Map(fixture.owners.map(o=>[o.name,o as any])),registry={version:1 as const,owners:fixture.owners.map(o=>({name:o.name,root:o.name,manifest:o.name+"/📋️project.json",packages:[]})),catalogProviders:[]};
 const inspect=async(owner:{name:string})=>{const o=owners.get(owner.name);return{project:{name:o.name,targets:Object.fromEntries(Object.entries(o.targets).map(([k,v])=>[k,{dependsOn:v}]))},files:[],dependencies:o.dependencies,...(o.generated?{generatedDependencies:o.generated}:{})};};
 const selection={kind:"tasks" as const,tasks:[{project:"app",target:"test"}]};
 const refused=await closeBuildOwnerAdmissionV1(selection,registry as any,inspect as any,undefined,undefined,undefined,undefined,scopeBudgetGuardV1(selection,[{project:"app",target:"test",owners:2}],1000)).catch(error=>error);
 expect(refused.code).toBe("scope-budget-exceeded");
 expect(refused.message).toContain("app:test admits");expect(refused.message).toContain("budget 2");expect(refused.message).toContain("Budget 2");expect(refused.message).toContain("selection");
 expect(refused.verdict.over).toBeGreaterThan(0);expect(refused.verdict.heavy.length).toBeGreaterThan(0);
 const whole=await closeBuildOwnerAdmissionV1(selection,registry as any,inspect as any,undefined,undefined,undefined,undefined,scopeBudgetGuardV1(selection,[],1000));
 expect(whole.owners).toEqual(oracle().scopes[1]);
 expect(scopeBudgetGuardV1({kind:"all"})).toBeUndefined();
});

test("the selected admission applies the guard of its selection without any caller passing it: a chain over the shared ceiling is refused, one within it is closed",async()=>{
 const chain=(length:number)=>{const names=Array.from({length},(_,index)=>"chain-"+index);return{names,registry:{version:1 as const,owners:names.map(name=>({name,root:name,manifest:name+"/📋️project.json",packages:[]})),catalogProviders:[]},inspect:async(owner:{name:string})=>{const index=Number(owner.name.slice(6));return{project:{name:owner.name,targets:{build:{dependsOn:["^build"]}}},files:[],dependencies:index+1<length?[names[index+1]]:[]};}};};
 const selection={kind:"tasks" as const,tasks:[{project:"chain-0",target:"build"}]};
 const over=chain(schema.defaultOwners+1),refused=await admitSelectedBuildOwnersV1(selection,over.registry as any,over.inspect as any).catch(error=>error);
 expect(refused.code).toBe("scope-budget-exceeded");expect(refused.verdict.over).toBeGreaterThan(0);
 const within=chain(3),closed=await admitSelectedBuildOwnersV1(selection,within.registry as any,within.inspect as any);
 expect(closed.owners).toEqual(within.names);
});

test("the hub dev target has a bounded allowance above its observed refusal, other hub targets keep the default",()=>{
 const row=schema.budgets.find(item=>item.project==="os-hub"&&item.target==="dev")!,selections=[{kind:"tasks" as const,tasks:[{project:"os-hub",target:"dev"}]},{kind:"tasks" as const,tasks:[{project:"os-hub",target:"build"}]}];
 const result=spawnSync(process.platform==="win32"?"python":"python3",["-I",fileURLToPath(new URL("./🐍️limits.py",import.meta.url))],{input:JSON.stringify({rows:schema.budgets,fallback:schema.defaultOwners,selections}),encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 const budgets=selections.map(selection=>budgetOfSelectionV1(selection));
 expect(budgets).toEqual(JSON.parse(result.stdout));
 expect(budgets[0]!.limit).toBe(row.owners);expect(budgets[1]!.limit).toBe(schema.defaultOwners);
 expect((row as any).observedAtRefusal).toBeGreaterThan(schema.defaultOwners);expect((row as any).observedAtRefusal).toBeLessThan(row.owners!);
});

test("the shooting activation target has a bounded allowance above its observed refusal, other targets keep the default",()=>{
 const row=schema.budgets.find(item=>item.project==="@semio-tech/framework-os-dev"&&item.target==="activate-shooting-react-prototype")!,selections=[{kind:"tasks" as const,tasks:[{project:"@semio-tech/framework-os-dev",target:"activate-shooting-react-prototype"}]},{kind:"tasks" as const,tasks:[{project:"@semio-tech/framework-os-dev",target:"build"}]}];
 const result=spawnSync(process.platform==="win32"?"python":"python3",["-I",fileURLToPath(new URL("./🐍️limits.py",import.meta.url))],{input:JSON.stringify({rows:schema.budgets,fallback:schema.defaultOwners,selections}),encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 const budgets=selections.map(selection=>budgetOfSelectionV1(selection));
 expect(budgets).toEqual(JSON.parse(result.stdout));
 expect(budgets[0]!.limit).toBe(row.owners);expect(budgets[1]!.limit).toBe(schema.defaultOwners);
 expect((row as any).observedAtRefusal).toBeGreaterThan(schema.defaultOwners);expect((row as any).observedAtRefusal).toBeLessThan(row.owners!);
});
