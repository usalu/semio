/** 🎛️ Oracle adapter of the dispatch case: the repository's own test routes (the dashboard `TestScript` and its sibling route classes, the native cargo wrapper, the installed battle dispatcher) are compiled from their actual source with the TypeScript compiler API and, where a second compiler exists, with esbuild, and driven through injected ports under one received invocation. Independent readers judge them: `@iarna/toml` against Bun's TOML for every Cargo manifest, Ajv for the vectors, and SQLite for the expected call counts, text audits and reachability.
 * The owner ships no TypeScript package, so these handlers run in the oracle role and run the real route code themselves; no Rust subject exists for the TypeScript task routes.
 *
 * @see ./🥒️.feature
 * @see ../../🛤️task-routes/🟦️.ts
 */
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { plannedTestWorkersV1 } from "../../../📚️library/📦️packages/🟦️typescript/🧪️testing/👷️workers/🟦️.ts";
import humanUsage from "../../⌨️usage/🧪️tests/🔣️.json";
import humanUsageSchema from "../../⌨️usage/🧬️schema/🔣️.json";
import { Database } from "bun:sqlite";
import Ajv2020 from "ajv";
import { deepStrictEqual, strictEqual } from "node:assert/strict";
import { readFileSync,existsSync } from "node:fs";
import { join, resolve, relative, dirname,isAbsolute } from "node:path";
import ts from "typescript";
import { parse as parseToml } from "@iarna/toml";
import { semioSchemaAjvV1 } from "../../../../../../🔨️modules/🧬️schema/📦️packages/🟦️typescript/🔮️oracles/✅️validator/🟦️.ts";
import { inspectRustModuleChildren,readModuleTreeSource } from "@semio-tech/framework-compiler-ts/syntax/module-tree";
import schema from "../../🧬️schema/🎛️dispatch/🔣️.json" with { type: "json" };
import proofsSchema from "../../🧬️schema/📜️source-proofs/🔣️.json" with { type: "json" };
import fixture from "../🧫️fixtures/🎛️dispatch/🔣️.json" with { type: "json" };
import proofs from "../🧫️fixtures/📜️source-proofs/🔣️.json" with { type: "json" };

let repo = "";

/** 🚨️ A mismatch the host reports as failed rather than errored. */
const failure = (message: string): Error => Object.assign(new Error(message), { name: "AssertionError" });

/** ⚖️ The assertion vocabulary of the legacy suite on node:assert, so every migrated check keeps its meaning and throws on a mismatch. */
function expect(value: any, message?: string | Error): any {
  const text = message instanceof Error ? message.message : message;
  const holds = (check: boolean, detail: string) => { if (!check) throw failure(`${text ?? "expectation"}: ${detail}`); };
  const includes = (container: any, part: any) => (typeof container === "string" ? container.includes(part) : container.some((item: any) => { try { deepStrictEqual(item, part); return true; } catch { return false; } }));
  const matchers = (negate: boolean) => ({
    toBe: (expected: any) => { if (negate) holds(!Object.is(value, expected), `${String(value)} is ${String(expected)}`); else strictEqual(value, expected, text); },
    toEqual: (expected: any) => deepStrictEqual(value, expected, text),
    toContain: (part: any) => holds(includes(value, part) !== negate, `${negate ? "contains" : "lacks"} ${String(part)}`),
    toContainEqual: (part: any) => holds(includes(value, part) !== negate, "lacks the equal item"),
    toMatch: (pattern: RegExp) => holds(pattern.test(value) !== negate, `${negate ? "matches" : "misses"} ${String(pattern)}`),
    toHaveLength: (length: number) => strictEqual(value.length, length, text),
    toBeDefined: () => holds(value !== undefined, "is undefined"),
    toBeUndefined: () => holds(value === undefined, "is defined"),
    toBeGreaterThan: (bound: number) => holds(value > bound, `${value} is not above ${bound}`),
  });
  const rejects = {
    toBe: async (expected: any) => { try { await value; } catch (error) { strictEqual(error, expected, text); return; } throw failure(`${text ?? "expectation"}: did not reject`); },
    toThrow: async (part?: string) => { try { await value; } catch (error) { if (part !== undefined) holds(String((error as Error).message).includes(part), `rejected with ${(error as Error).message}`); return; } throw failure(`${text ?? "expectation"}: did not reject`); },
  };
  return { ...matchers(false), not: matchers(true), rejects };
}


/** 👷️ The `withPlannedTestWorkersV1` port of an evaluated route: the REAL worker policy plans the received environment (one `bun-test` worker for a request of one), only the learning write is left out so a test never teaches the shared store. */
const plannedWorkersPortV1 = async <T>(runner: "bun-test", environment: Readonly<Record<string, string | undefined>>, specific: string | undefined, work: (plan: ReturnType<typeof plannedTestWorkersV1>) => Promise<T>, request?: number): Promise<T> => {
  const plan = plannedTestWorkersV1(runner, environment, specific, request, () => {});
  expect([plan.runner, plan.workers, request]).toEqual(["bun-test", 1, 1]);
  return work(plan);
};


async function t1(ctx: AdapterContext) {
  repo = ctx.repoRoot;
 expect(new Ajv2020({strict:true}).validate(schema,fixture)).toBe(true);const row=fixture.borrowedObservations,root=repo,text=readFileSync(join(root,row.script),"utf8"),tree=ts.createSourceFile(row.script,text,ts.ScriptTarget.Latest,true),owner=tree.statements.find((node):node is ts.ClassDeclaration=>ts.isClassDeclaration(node)&&node.name?.text==="BorrowedObservationScript");expect(owner).toBeDefined();
 const manifest=parseToml(readFileSync(join(root,row.manifest),"utf8"))as{package:{name:string;workspace:string};lib:{name:string};features?:unknown};expect(Bun.TOML.parse(readFileSync(join(root,row.manifest),"utf8"))).toEqual(manifest);expect(relative(root,resolve(dirname(join(root,row.manifest)),manifest.package.workspace))).toBe(row.workspace);expect(manifest.features).toBeUndefined();const database=new Database(":memory:");
 try{const selection=database.query("select ?1 package,?2 library,?3 law").get(manifest.package.name,manifest.lib.name,row.law)as{package:string;library:string;law:string};expect(selection).toEqual({package:row.package,library:row.library,law:row.law});expect(readFileSync(join(root,row.lawSource),"utf8")).toContain("fn "+selection.law.split("::").at(-1)+"(");const project=JSON.parse(readFileSync(join(root,row.script.replace("📜️script.ts","📋️project.json")),"utf8"));expect(project.targets[row.control+"-source"].metadata.semio.execution).toEqual({version:1,kind:"source"});
  const preparationBudget=JSON.parse(readFileSync(join(root,"🧰️framework/🔨️modules/🏃️process/⏱️budget/🧬️schema/🔣️.json"),"utf8")).$defs.BuildPreparationDefault.const;const {transform}=await import("esbuild"),body=owner!.getText(tree).replace("export class ","class ").replace(/import\("\.\.\/\.\.\/📋️list\/🔗️persistent\/⚖️observation\/🧪️tests\/🟦️\.ts"\)/u,"loadOracle()"),programs=[ts.transpileModule(body,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,(await transform(body,{loader:"ts",target:"es2022"})).code];
  for(const program of programs)for(const vector of [...row.cases,...row.rejected.map(args=>({args,native:false,buildBudgetMs:0,rejected:true}))]){const original=Object.freeze({kind:"Original"}),phase=Object.freeze({kind:"same-Original phase"}),events:string[]=[],policy={buildBudgetMs:vector.buildBudgetMs,level:"quick",assertionBudgets:{quick:300000},rustMinStack:"8388608"};class BundleScript{root=dirname(join(root,row.script));repoRoot=root;invocation=original;}
   const ports={BundleScript,resolve,assert:(value:boolean)=>{if(!value)throw Error("selected arguments refused");},loadOracle:async()=>({borrowedObservationOracle:()=>events.push("oracle")}),readCargoTestPolicyV1:()=>policy,buildPreparationBudgetMs:()=>preparationBudget,scriptInvocationBudget:(value:unknown,maximum:number)=>{expect(value).toBe(original);expect([vector.buildBudgetMs||preparationBudget,300000]).toContain(maximum);return Math.min(17000,maximum);},configuredExactCargoLawPolicyV1:()=>({marker:"configured"}),exactCargoCallerControlV1:(value:unknown,label:string,maximum:number)=>{expect(value).toBe(original);expect([label,maximum]).toEqual(["exact-cargo:caller",0]);return phase;},runAdmittedExactCargoLawsV1:async(request:any)=>{expect(events).toEqual(["oracle"]);expect(request.control).toBe(phase);expect(request.invocation).toBe(original);expect(request.cwd).toBe(root);expect(request.policy).toEqual({marker:"configured",buildMilliseconds:Math.min(17000,vector.buildBudgetMs||preparationBudget),lawMilliseconds:17000});expect(request.nativeEnv).toEqual({RUST_MIN_STACK:policy.rustMinStack});expect(request.manifestPaths).toEqual({[selection.package]:resolve(root,row.manifest)});expect(request.groups).toEqual([{package:selection.package,target:{kind:"lib",name:selection.library},cargoArgs:["--locked"],laws:[selection.law]}]);events.push("native");await Promise.resolve();events.push("native-settled");}};
   const Command=new Function(...Object.keys(ports),program+";return BorrowedObservationScript;")(...Object.values(ports));if("rejected"in vector){await expect(new Command().run(vector.args)).rejects.toThrow("selected arguments refused");expect(events).toEqual([]);}else{await new Command().run(vector.args);expect(events).toEqual(vector.native?["oracle","native","native-settled"]:["oracle"]);}
  }
 }finally{database.close();}

  return { library: row.library, package: row.package, law: row.law, cases: row.cases.length, rejected: row.rejected.length };
}

async function t2(ctx: AdapterContext, cases: readonly any[]) {
  repo = ctx.repoRoot;
  const oracle = new Ajv2020({ strict: true }).compile(schema);
  expect(oracle(fixture), JSON.stringify(oracle.errors)).toBe(true);
  expect(oracle({ cases: [{ segments: ["quick"] }] })).toBe(false);
  const file = new URL("../../🛤️task-routes/🟦️.ts", import.meta.url), text = readFileSync(file, "utf8"), tree = ts.createSourceFile(file.pathname, text, ts.ScriptTarget.Latest, true);
  expect(ts.transpileModule(text, { compilerOptions: { target: ts.ScriptTarget.ES2022 }, reportDiagnostics: true }).diagnostics).toEqual([]);
  const command = tree.statements.find((node): node is ts.ClassDeclaration => ts.isClassDeclaration(node) && node.name?.text === "TestScript");
  expect(command).toBeDefined();
  const compiled = ts.transpileModule(command!.getText(tree).replace(/^export\s+/u, ""), { compilerOptions: { target: ts.ScriptTarget.ES2022 }, reportDiagnostics: true });
  expect(compiled.diagnostics).toEqual([]);
  const database = new Database(":memory:");
  const observed: unknown[] = [];
  try { for (const row of cases) {
    const invocation = Object.freeze({ fixture: "received", control: { signal: new AbortController().signal } }), control = Object.freeze({ signal: new AbortController().signal }), options = Object.freeze({ invocation, control, workspace: repo, mode: "prototype", network: { offline: true } });
    const selected: unknown[][] = [], owned: unknown[][] = [], battles: unknown[][] = [], installed: unknown[][] = [], native: unknown[][] = [], factories: unknown[][] = [];
    let leased = false, authorityCustody = false;
    const active = new Set<unknown>(), events: string[] = [], authorityCall = (call: unknown[]) => (call[1] as string[]).some(value => value.replaceAll("\\", "/").endsWith("🧭️authority/🟦️.ts"));
    const ports = {
      BundleScript: class { root = join(repo, "dashboard"); repoRoot = repo; invocation = invocation; },
      process: { env: {}, execPath: process.execPath }, join, crates: ["dashboard-fixture"], BATTLE_SUITES: ["coverage", "journeys", "load", "smoke"],
      dashboardOptions: (...args: unknown[]) => { factories.push(args); return options; },
      dashboardExecutable: async (...args: unknown[]) => { expect(args[2]).toBe(options); events.push("select"); selected.push(args); return "installed-dashboard"; },
      devToolingEnv: (env: unknown = {}) => env, repoTestArtifactEnvironment: () => ({}),
      scriptInvocationEnvironment: (value: unknown, env: unknown) => { expect(value).toBe(invocation); return { ...(env as object), received: invocation }; },
      compilerAdmissionBudgetV1: (value: unknown) => { expect(value).toBe(control); return {}; },
      mkdir: async () => {},
      runOwnedCommand: async (...args: unknown[]) => { const env = (args[5] as { env: { received: unknown; SEMIO_DASHBOARD_BIN?: string } }).env; expect(active.size).toBe(0); active.add(args[3]); expect(env.received).toBe(invocation); if (authorityCall(args)) authorityCustody = leased; if (env.SEMIO_DASHBOARD_BIN) expect(leased).toBe(true); const event = authorityCall(args) ? "authority" : String(args[3]); events.push(event); owned.push(args); await Promise.resolve(); if (env.SEMIO_DASHBOARD_BIN) expect(leased).toBe(true); active.delete(args[3]); events.push(event+"-settled"); },
      battle: async (...args: unknown[]) => { expect(args[3]).toBe(options); events.push("battle"); battles.push(args); },
      resolveTestLevel: (segments: string[], minimum?: string) => { expect(minimum).toBe("quick"); return { rest: segments.slice(1) }; },
      withPlannedTestWorkersV1: plannedWorkersPortV1,
      withInstalledDashboardV1: async (workspace: unknown, context: unknown, body: (path: string) => Promise<void>) => { expect(context).toBe(options); events.push("installed"); installed.push([workspace, context]); leased = true; try { await body("installed-dashboard"); } finally { leased = false; events.push("released"); } },
      runRepositoryCargoTests: async (...args: unknown[]) => { events.push("native"); native.push(args); },
    };
    const Command = new Function(...Object.keys(ports), compiled.outputText + ";return TestScript;")(...Object.values(ports));
    await new Command().run([...row.segments]);
    expect(factories).toEqual([[invocation, repo]]);
    expect(selected.length, row.segments.join(" ")).toBe(row.executableCalls);
    for (const call of selected) expect(call.slice(1)).toEqual([repo, options]);
    expect(owned.filter(authorityCall)).toHaveLength(1);
    expect(events.slice(0, 5)).toEqual(["select", "installed", "authority", "authority-settled", "released"]);
    expect(events.slice(5)).not.toContain("authority");
    expect(authorityCustody).toBe(row.authorityCustody);
    expect(leased).toBe(false);
    expect(active.size).toBe(0);
    expect(events).toEqual(row.events);
    expect(owned.length).toBe(row.ownedCalls);
    for (const call of owned) expect((call[5] as { signal: unknown }).signal).toBe(control.signal);
    expect(battles.map(call => call[2])).toEqual(row.battle ? [row.battle] : []);
    expect(installed.length).toBe(row.installedCalls);
    expect(native.length).toBe(Number(row.native));
    if (row.native) expect(native[0]![2]).toBe(invocation);
    const actual = { executableCalls: selected.length, owned: owned.length > 0, battle: battles[0]?.[2] ?? null, installed: installed.length > 0, native: native.length > 0, ownedCalls: owned.length, installedCalls: installed.length, authorityCustody };
    const independent = database.query("with input as (select ?1 in ('quick','long','exhaustive','') expanded) select case when expanded then 2 else 1 end executableCalls, 1 owned, case when ?1 in ('coverage','journeys','load','smoke') then ?1 else null end battle, 1 installed, expanded native, case when expanded then 4 when ?1='execution' then 2 else 1 end ownedCalls, case when expanded then 2 else 1 end installedCalls, 1 authorityCustody from input").get(row.segments[0] ?? "") as { executableCalls: number; owned: number; battle: string | null; installed: number; native: number; ownedCalls: number; installedCalls: number; authorityCustody: number };
    expect(actual).toEqual({ ...independent, owned: Boolean(independent.owned), installed: Boolean(independent.installed), native: Boolean(independent.native), authorityCustody: Boolean(independent.authorityCustody) });
    observed.push({ suite: row.segments[0] ?? "default", ...actual, events: row.events });
    const refusal = new Error("authority fixture refusal");
    events.length = 0;
    const Refusing = new Function(...Object.keys(ports), compiled.outputText + ";return TestScript;")(...Object.values({ ...ports, runOwnedCommand: async (...args: unknown[]) => { expect(authorityCall(args)).toBe(true); expect(leased).toBe(true); events.push("authority"); await Promise.resolve(); expect(leased).toBe(true); throw refusal; } }));
    await expect(new Refusing().run([...row.segments])).rejects.toBe(refusal);
    expect(events).toEqual(["select", "installed", "authority", "released"]);
    expect(leased).toBe(false);
  } } finally { database.close(); }

  return observed;
}

async function t3(ctx: AdapterContext) {
  repo = ctx.repoRoot;
  const oracle = new Ajv2020({ strict: true }).compile(schema);
  expect(oracle(fixture), JSON.stringify(oracle.errors)).toBe(true);
  const file = new URL("../../🛤️task-routes/🟦️.ts", import.meta.url), source = readFileSync(file, "utf8"), tree = ts.createSourceFile(file.pathname, source, ts.ScriptTarget.Latest, true);
  const body = tree.statements.find((node): node is ts.ClassDeclaration => ts.isClassDeclaration(node) && node.name?.text === "TestScript")!;
  const declaration = tree.statements.find((node): node is ts.VariableStatement => ts.isVariableStatement(node) && node.declarationList.declarations.some(value => value.name.getText(tree) === "crates"))!;
  const crates = new Function("crate", ts.transpileModule(declaration.getText(tree), { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText + ";return crates;")("semio-framework-repo-dashboard");
  expect(crates).toEqual(fixture.unit);
  const invocation = Object.freeze({ fixture: "received" }), control = Object.freeze({ signal: new AbortController().signal }), options = Object.freeze({ invocation, control }), native: unknown[][] = [], commands: unknown[][] = [];
  let contexts = 0;
  const ports = {
    BundleScript: class { root = join(repo, "dashboard"); repoRoot = repo; invocation = invocation; },
    process: { env: {}, execPath: process.execPath }, join, crate: "semio-framework-repo-dashboard", crates,
    dashboardOptions: (value: unknown, workspace: string) => { contexts++; expect(value).toBe(invocation); expect(workspace).toBe(repo); return options; },
    compilerAdmissionBudgetV1: (value: unknown) => { expect(value).toBe(control); return 0; },
    scriptInvocationEnvironment: (value: unknown, env: unknown) => { expect(value).toBe(invocation); return { ...(env as object), received: invocation }; },
    resolveTestLevel: (segments: string[], minimum?: string) => { expect(minimum).toBe("quick"); expect([["--nocapture"], ["quick", "--nocapture"]]).toContainEqual(segments); return { rest: ["--nocapture"] }; },
    withPlannedTestWorkersV1: plannedWorkersPortV1,
    runOwnedCommand: async (...args: unknown[]) => { expect((args[5] as { signal: unknown; env: { received: unknown } }).signal).toBe(control.signal); expect((args[5] as { env: { received: unknown } }).env.received).toBe(invocation); commands.push(args); await Promise.resolve(); expect(native).toHaveLength(0); }, devToolingEnv: (env: unknown) => env, repoTestArtifactEnvironment: () => ({}),
    runRepositoryCargoTests: async (...args: unknown[]) => { native.push(args); },
  };
  const compiled = ts.transpileModule(body.getText(tree).replace(/^export\s+/u, ""), { compilerOptions: { target: ts.ScriptTarget.ES2022 }, reportDiagnostics: true });
  expect(compiled.diagnostics).toEqual([]);
  const Command = new Function(...Object.keys(ports), compiled.outputText + ";return TestScript;")(...Object.values(ports));
  await new Command().run(["windows", "--nocapture"]);
  expect(commands).toHaveLength(1);
  expect(native).toHaveLength(fixture.windows.length);
  for (const [index, row] of fixture.windows.entries()) {
    expect(row.manifests.map(path => (parseToml(readFileSync(join(repo, path), "utf8")).package as { name: string }).name)).toEqual(row.packages);
    expect(native[index]).toEqual([row.packages, repo, invocation, [...row.extraArgs, "--test-threads", "1", "--success-output", "immediate", "--nocapture"]]);
  }
  const terminal = parseToml(readFileSync(join(repo, fixture.unitManifests.find((path: string) => path.includes("/🖥️terminal/📦️packages/"))!), "utf8"));
  expect((terminal.dependencies as Record<string, { path: string }>).dashboard_core!.path).toBe("../../../🧱️invocation-catalog/📦️packages/🦀️rust");
  expect(readModuleTreeSource(new URL("../../🖥️terminal/🧪️tests/🔬️unit/🦀️.rs", import.meta.url))).toContain("fn docking_tabs_reach_all_four_corners");
  native.length = 0; commands.length = 0;
  await new Command().run(["unit", "quick", "--nocapture"]);
  expect(native).toEqual([[fixture.unit, repo, invocation, ["--nocapture"]]]);
  expect(commands).toHaveLength(0);
  expect(contexts).toBe(1);
  native.length = 0;
  const refusal = new Error("window precheck refusal"), Refusing = new Function(...Object.keys(ports), compiled.outputText + ";return TestScript;")(...Object.values({ ...ports, runOwnedCommand: async () => { await Promise.resolve(); throw refusal; } }));
  await expect(new Refusing().run(["windows", "--nocapture"])).rejects.toBe(refusal);
  expect(native).toHaveLength(0);

  return { windows: { selections: fixture.windows.map((row) => row.packages), nativeRuns: fixture.windows.length }, unit: { packages: fixture.unit, contexts } };
}

async function t4(ctx: AdapterContext) {
  repo = ctx.repoRoot;
 expect(new Ajv2020({strict:true}).validate(schema,fixture)).toBe(true);const root=repo,workspaceApi=await import("../../../📚️library/📦️packages/🟦️typescript/🦀️cargo/🗂️workspaces/🦀️cargo/🟦️.ts"),source=readFileSync(new URL("../../../📚️library/🏃️process/🦀️cargo/🎟️admission/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("cargo.ts",source,ts.ScriptTarget.Latest,true),entry=tree.statements.find((node):node is ts.FunctionDeclaration=>ts.isFunctionDeclaration(node)&&node.name?.text==="runRepositoryCargoTests");expect(entry).toBeDefined();const compiled=ts.transpileModule(entry!.getText(tree).replace(/^export\s+/u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022},reportDiagnostics:true});expect(compiled.diagnostics).toEqual([]);const database=new Database(":memory:");
 try{for(const row of [...fixture.windows,{packages:fixture.unit,manifests:fixture.unitManifests,workspace:fixture.unitWorkspace,extraArgs:[]}]){
  const entries=row.manifests.map((manifest,index)=>({name:row.packages[index]!,manifest}));expect(entries).toHaveLength(row.packages.length);
  for(const entry of entries){const manifest=resolve(root,entry.manifest),data=parseToml(readFileSync(manifest,"utf8")),pkg=data.package as {name:string;workspace:string},directory=resolve(dirname(manifest),pkg.workspace),workspace=relative(root,directory).replaceAll("\\","/")||".",owner=parseToml(readFileSync(join(directory,"Cargo.toml"),"utf8")),members=(owner.workspace as {members:string[]}).members,local=relative(directory,dirname(manifest)).replaceAll("\\","/")||".";expect(pkg.name).toBe(entry.name);expect(workspace).toBe(row.workspace);expect(workspaceApi.cargoWorkspaceForManifest(root,entry.manifest).directory).toBe(workspace);expect((database.query("select exists(select 1 from json_each(?1) where value=?2) included").get(JSON.stringify(members),local)as{included:number}).included).toBe(1);}
  const invocation=Object.freeze({kind:"received"}),phase=Object.freeze({kind:"phase"}),preparation=Object.freeze({kind:"preparation"}),policy=Object.freeze({kind:"policy"}),events:string[]=[],requests:unknown[]=[],environment=Object.freeze({kind:"environment"});
  const ports={createIssuedResourceControlV1:(value:unknown,command:string,budget:number)=>{expect(value).toBe(invocation);expect([command,budget]).toEqual(["cargo:repository-tests",0]);return phase;},createRenewableIssuedResourceControlV1:(value:unknown,received:unknown,units:number)=>{expect(value).toBe(phase);expect(received).toBe(policy);expect(units).toBe(0);return preparation;},progressDeadlinePolicyV1:(kind:string,units:number,env:unknown,limits:unknown)=>{expect([kind,units,env,limits]).toEqual(["native-child",0,environment,{maximumMilliseconds:1000}]);return policy;},checkResourceLeaseControl:(value:unknown)=>expect(value).toBe(phase),getWorkspaceRoot:()=>root,cargoRepositoryPackageSelections:(value:string,packages:string[])=>{expect(value).toBe(root);expect(packages).toEqual(row.packages);return entries;},cargoWorkspaceForManifest:workspaceApi.cargoWorkspaceForManifest,resolve,relative,join,repositoryCargoPreparationStorageV1:(value:string)=>{expect(value).toBe(root);return "storage";},prepareCargoWorkspaceInvocation:async(storage:unknown,value:string,args:string[],cwd:string,env:unknown,control:unknown)=>{expect(storage).toBe("storage");expect(value).toBe(root);expect(args).toEqual(["test","--manifest-path",resolve(root,row.manifests[0]!),...row.packages.flatMap(name=>["-p",name])]);expect(cwd).toBe(root);expect(env).toBe(environment);expect(control).toBe(preparation);events.push("prepare");await Promise.resolve();events.push("prepared");},scriptInvocationEnvironment:(value:unknown,env:unknown)=>{expect(value).toBe(invocation);expect(env).toBe(environment);return env;},buildPreparationBudgetMs:()=>1000,repositoryCargoTestPolicyV1:()=>({}),TEST_LEVELS:["quick"],packageTestBudgetMs:()=>1000,runRepositoryCargoTestsV1:async(request:unknown,_policy:unknown,value:string,original:unknown,control:unknown)=>{expect(events).toEqual(["prepare","prepared"]);expect(value).toBe(root);expect(original).toBe(invocation);expect(control).toBe(phase);requests.push(request);}};
  const execute=new Function(...Object.keys(ports),compiled.outputText+";return runRepositoryCargoTests;")(...Object.values(ports));await execute(row.packages,root,invocation,row.extraArgs,environment);expect(requests).toEqual([{manifestPath:resolve(root,row.manifests[0]!),packages:row.packages,cwd:root,extraArgs:row.extraArgs,environment}]);
 }}finally{database.close();}

  return { selections: [...fixture.windows.map((row) => row.packages), fixture.unit] };
}

async function t5(ctx: AdapterContext) {
  repo = ctx.repoRoot;
 expect(new Ajv2020({strict:true}).validate(schema,fixture)).toBe(true);const row=fixture.valueNativeRoutes,root=repo,text=readFileSync(join(root,row.script),"utf8"),tree=ts.createSourceFile(row.script,text,ts.ScriptTarget.Latest,true),preparation=JSON.parse(readFileSync(join(root,"🧰️framework/🔨️modules/🏃️process/⏱️budget/🧬️schema/🔣️.json"),"utf8")).$defs.BuildPreparationDefault.const,{transform}=await import("esbuild"),assert=(await import("node:assert/strict")).default,database=new Database(":memory:");expect(existsSync(join(root,row.removedHelper))).toBe(false);
 try{for(const route of row.routes){
  const owner=tree.statements.find((node):node is ts.ClassDeclaration=>ts.isClassDeclaration(node)&&node.name?.text===route.class);expect(owner,route.class).toBeDefined();expect(text).toContain(`.register("${route.control}",${route.class})`);
  const expected:any[]=[],manifests:Record<string,string>={};for(const group of route.groups){const actual=parseToml(readFileSync(join(root,group.manifest),"utf8"))as{package:{name:string};lib:{name?:string;path:string}};expect(Bun.TOML.parse(readFileSync(join(root,group.manifest),"utf8"))).toEqual(actual);const selected=database.query("select ?1 package,?2 library").get(actual.package.name,actual.lib.name??actual.package.name.replaceAll("-","_"))as{package:string;library:string};expect(selected).toEqual({package:group.package,library:group.library});for(const[ordinal,law]of group.laws.entries())expect(readFileSync(join(root,group.lawSources[ordinal]!),"utf8"),law).toContain("fn "+law.split("::").at(-1)+"(");manifests[group.package]=join(root,group.manifest);expected.push({package:group.package,target:{kind:"lib",name:group.library},laws:group.laws});}
  const body=owner!.getText(tree).replace("export class ","class ").replace(/import\("\.\.\/\.\.\/✨️derive\/🛬️receive\/🔀️enum\/🧪️tests\/🟦️\.ts"\)/u,"loadPayloadOracle()"),programs=[ts.transpileModule(body,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,(await transform(body,{loader:"ts",target:"es2022"})).code];
  for(const program of programs)for(const vector of row.cases){const original=Object.freeze({kind:"Original",control:{signal:new AbortController().signal}}),phase=Object.freeze({kind:"same Original"}),calls:any[]=[],policy={manifestPath:join(root,row.script.replace("📜️script.ts","Cargo.toml")),buildBudgetMs:vector.buildBudgetMs,level:"quick",assertionBudgets:{quick:300000},rustMinStack:"8388608"};class BundleScript{root=dirname(join(root,row.script));repoRoot=root;invocation=original;}
   let release!:()=>void,reached!:()=>void;const gate=new Promise<void>(resolve=>{release=resolve;}),nativeReached=new Promise<void>(resolve=>{reached=resolve;});const ports={BundleScript,resolve,assert,readFileSync,semioSchemaAjvV1,resolveTypescriptCompilerV1:()=>"fixture-tsc",runtimeTypeEnvironmentV1:()=>"fixture-types",SqliteDatabaseV1:Database,loadPayloadOracle:async()=>({nativePayloadEnumOracle:()=>{}}),readCargoTestPolicyV1:()=>policy,buildPreparationBudgetMs:()=>preparation,scriptInvocationBudget:(value:unknown,maximum:number)=>{expect(value).toBe(original);return maximum===0?17000:Math.min(17000,maximum);},configuredExactCargoLawPolicyV1:()=>({marker:"configured"}),exactCargoCallerControlV1:(value:unknown,label:string,maximum:number)=>{expect(value).toBe(original);expect([label,maximum]).toEqual(["exact-cargo:caller",0]);return phase;},runOwnedCommand:async(_command:string,_args:string[],_cwd:string,_label:string,_budget:number,options:any)=>{expect(options.signal).toBe(original.control.signal);},runAdmittedExactCargoLawsV1:async(request:any)=>{calls.push(request);reached();await gate;}};
   const Command=new Function(...Object.keys(ports),program+`;return ${route.class};`)(...Object.values(ports));let settled=false;const work=new Command().run([vector.argument]);void work.then(()=>{settled=true;},()=>{});if(vector.argument==="native"){await Promise.race([nativeReached,work.then(()=>{throw Error(route.class+" returned without native law");})]);await Promise.resolve();expect(settled,route.class+" must await native completion").toBe(false);release();await work;expect(calls,route.class).toHaveLength(1);const request=calls[0];expect(request.control).toBe(phase);expect(request.invocation).toBe(original);expect(request.cwd).toBe(root);expect(request.policy.buildMilliseconds).toBe(Math.min(17000,vector.buildBudgetMs||preparation));expect(request.manifestPaths).toEqual(manifests);expect(request.groups.map(({cargoArgs,...group}:any)=>{if(cargoArgs!==undefined)expect(cargoArgs).toEqual(["--locked"]);return group;})).toEqual(expected);}else{await work;expect(calls,route.class).toEqual([]);}
  }
 }}finally{database.close();}

  return { routes: row.routes.map((route: any) => route.control) };
}

async function t6(ctx: AdapterContext) {
  repo = ctx.repoRoot;
 const root=join(repo,"🧰️framework/🔨️modules/🌱️value/✨️derive/📽️projection"),law=JSON.parse(readFileSync(join(root,"🧪️tests/🔣️.json"),"utf8")),schema=JSON.parse(readFileSync(join(root,"🧬️schema/🔣️.json"),"utf8")),oracle=new Ajv2020({strict:true}).compile(schema);expect(oracle(law),JSON.stringify(oracle.errors)).toBe(true);const db=new Database(":memory:");try{for(const row of law.cases){const observed=db.query("select case when ?1='' then 'semio_framework_value' when instr(?1,'::domain_value')>0 then 'domain_value' else 'crate' end root").get(row.attribute)as{root:string};expect(observed.root).toBe(row.root);}}finally{db.close();}

  return { cases: law.cases.length };
}

async function t7(ctx: AdapterContext) {
  repo = ctx.repoRoot;
 const root=repo,row=fixture.sourceDispatch,file=new URL("../../🛤️task-routes/🟦️.ts",import.meta.url),text=readFileSync(file,"utf8"),tree=ts.createSourceFile(file.pathname,text,ts.ScriptTarget.Latest,true),owner=tree.statements.find((node):node is ts.ClassDeclaration=>ts.isClassDeclaration(node)&&node.name?.text==="TestScript");expect(owner).toBeDefined();const project=JSON.parse(readFileSync(new URL("../../📦️packages/🦀️rust/📋️project.json",import.meta.url),"utf8")),target=project.targets[row.target],db=new Database(":memory:");try{expect(target.metadata.semio.execution).toEqual({version:1,kind:"source"});expect(target.options.command).toBe("repo ./📜️script.ts test "+row.selector);expect((db.query("select json_extract(?1,'$.kind') kind").get(JSON.stringify(target.metadata.semio.execution))as{kind:string}).kind).toBe("source");const original=Object.freeze({kind:"Original"}),options=Object.freeze({invocation:original}),calls:unknown[][]=[];class BundleScript{root=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📦️packages/🦀️rust");repoRoot=root;invocation=original;}
  const Command=new Function("BundleScript","join","dashboardOptions",ts.transpileModule(owner!.getText(tree).replace(/^export\s+/u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText+";return TestScript;")(BundleScript,join,(received:unknown,workspace:string)=>{expect(received).toBe(original);expect(workspace).toBe(root);return options;});let release!:()=>void;const gate=new Promise<void>(resolve=>{release=resolve;}),command=new Command();command.bun=async(...args:unknown[])=>{calls.push(args);await gate;};let settled=false;const work=command.run([row.selector]);void work.then(()=>{settled=true;});await Promise.resolve();expect(calls).toEqual([[["--timeout","60000",resolve(root,row.test)],"dashboard:dispatch-source",options]]);expect(settled).toBe(false);release();await work;expect(settled).toBe(true);await expect(command.run([row.selector,"extra"])).rejects.toThrow("Expected test dispatch");expect(calls).toHaveLength(1);
 }finally{db.close();}

  return { target: row.target, selector: row.selector };
}

async function t8(ctx: AdapterContext) {
  repo = ctx.repoRoot;
 expect(new Ajv2020({strict:true}).validate(humanUsageSchema,humanUsage)).toBe(true);const row=humanUsage,root=resolve(import.meta.dir,"../.."),usageSource=readFileSync(join(root,"⌨️usage/🦀️.rs"),"utf8"),terminalSource=readFileSync(join(root,"🖥️terminal/🦀️.rs"),"utf8"),usageLiterals=["USAGE_EN","USAGE_DE"].map(name=>usageSource.match(new RegExp("pub const "+name+": &str = (\"(?:\\\\.|[^\"\\\\])*\");","u"))?.[1]),headerLiteral=terminalSource.match(/vec!\[("(?:\\.|[^"\\])*")\.to_string\(\)\]/u)?.[1];if(usageLiterals.some(literal=>!literal)||!headerLiteral)throw Error("Actual native usage literals required");const usages=usageLiterals.map(literal=>JSON.parse(literal!)as string),header=JSON.parse(headerLiteral)as string,readme=readFileSync(join(root,"README.md"),"utf8"),db=new Database(":memory:");
 try{expect(header).toBe(row.terminalHeader);for(const usage of usages){expect(usage.startsWith(row.prefix+" —")).toBe(true);expect(usage).not.toMatch(/(?:^|[ \n`])semio(?: |`)/u);expect(usage).not.toContain("repo dashboard dashboard");}expect(readme).not.toContain("repo dashboard dashboard");for(const asset of row.assets){const text=readFileSync(join(root,asset),"utf8");expect(text,asset).not.toMatch(/\bsemio (?=(?:commands|run|tasks|logs|stop|restart|kill|open|daemon|preferences|catalog|plugin|command-tree)(?:\b|\|))/u);expect(text,asset).not.toContain("repo dashboard dashboard");}for(const usage of usages){for(const verb of row.verbs){const rendered=verb==="restart"||verb==="kill"?"stop|restart|kill":verb;expect(usage).toContain(row.prefix+" "+rendered);}expect(usage).toContain(row.prefix+" [--language");}
 for(const sample of row.cases){const oracle=db.query("SELECT ?1=?2 OR (substr(?1,1,length(?2)+1)=?2||' ' AND substr(?1,length(?2)+2,9)<>'dashboard') accepted").get(sample.command,row.prefix)as{accepted:number};expect(oracle.accepted===1,sample.command).toBe(sample.accepted);expect(sample.command===row.prefix||sample.command.startsWith(row.prefix+" ")&&!sample.command.slice(row.prefix.length+1).startsWith("dashboard"),sample.command).toBe(sample.accepted);}
 }finally{db.close();}

  return { prefix: row.prefix, verbs: row.verbs, cases: row.cases.length };
}

async function t9(ctx: AdapterContext) {
  repo = ctx.repoRoot;expect(new Ajv2020({strict:true}).validate(schema,fixture)).toBe(true);const root=resolve(import.meta.dir,"../.."),database=new Database(":memory:"),groups=new Map(fixture.sourceAudit.groups.map(row=>[row.name,row]));try{const admitted=(text:string,forbidden:readonly string[])=>{const oracle=database.query("select not exists(select 1 from json_each(?1) where instr(?2,value)>0) accepted").get(JSON.stringify(forbidden),text)as{accepted:number},actual=!forbidden.some(value=>text.includes(value));expect(actual).toBe(Boolean(oracle.accepted));return actual;};for(const row of fixture.sourceAudit.cases){const group=groups.get(row.group);if(!group)throw Error("Closed terminal Source audit group required");expect(admitted(row.text,group.forbidden),row.name).toBe(row.accepted);}for(const group of fixture.sourceAudit.groups)for(const asset of group.assets)expect(admitted(readFileSync(join(root,asset),"utf8"),group.forbidden),group.name+":"+asset).toBe(true);}finally{database.close();}
  return { groups: [...groups.keys()], cases: fixture.sourceAudit.cases.length };
}

async function t10(ctx: AdapterContext) {
  repo = ctx.repoRoot;
 expect(new Ajv2020({strict:true}).validate(schema,fixture)).toBe(true);const root=repo,policy=fixture.lawMounts,database=new Database(":memory:");
 const graph=(entry:string,read:(path:string)=>string)=>{const paths=new Set<string>(),pending=[entry];let bytes=0;while(pending.length){const file=pending.pop()!;if(paths.has(file))continue;const local=relative(root,file);if(isAbsolute(local)||local===".."||local.startsWith("../")||local.startsWith("..\\")||file.length>256||paths.size>=policy.maximumFiles)throw Error("Bounded workspace library module graph required");paths.add(file);const source=read(file);bytes+=Buffer.byteLength(source);if(bytes>policy.maximumBytes)throw Error("Bounded native law Source observation required");for(const child of inspectRustModuleChildren(source))pending.push(child.via==="include"?resolve(dirname(file),child.path):resolve(dirname(file),...child.modules,child.path));}return paths;};
 try{for(const row of policy.cases){const base=resolve(root,"neutral-law-mount"),nodes=new Map(row.nodes.map(node=>[resolve(base,node.path),node.mounts.map((target,index)=>"#[path="+JSON.stringify(target)+"] mod child"+index+";").join("\n")])),edges=row.nodes.flatMap(node=>node.mounts.map(target=>({source:node.path,target:relative(base,resolve(dirname(resolve(base,node.path)),target)).replaceAll("\\","/")}))),actual=graph(resolve(base,row.entry),file=>{const text=nodes.get(file);if(text===undefined)throw Error("Exact neutral Source node required");return text;}).has(resolve(base,row.target)),oracle=database.query("WITH RECURSIVE edges AS(SELECT json_extract(value,'$.source') source,json_extract(value,'$.target') target FROM json_each(?1)),reachable(path) AS(SELECT ?2 UNION SELECT edges.target FROM edges JOIN reachable ON edges.source=reachable.path)SELECT EXISTS(SELECT 1 FROM reachable WHERE path=?3) accepted").get(JSON.stringify(edges),row.entry,row.target)as{accepted:number};expect(actual,row.id).toBe(row.reachable);expect(Boolean(oracle.accepted),row.id).toBe(row.reachable);}
  const owners=new Map<string,Set<string>>();for(const route of fixture.valueNativeRoutes.routes)for(const group of route.groups){let mounted=owners.get(group.manifest);if(!mounted){const manifest=parseToml(readFileSync(join(root,group.manifest),"utf8"))as{lib:{path:string}};mounted=graph(resolve(dirname(join(root,group.manifest)),manifest.lib.path),file=>readFileSync(file,"utf8"));owners.set(group.manifest,mounted);}for(const source of group.lawSources)expect(mounted.has(resolve(root,source)),group.package+":"+source+" must be mounted").toBe(true);}
  for(const binding of policy.fixtureBindings){const source=readFileSync(join(root,binding.source),"utf8"),literals=[...source.matchAll(/(fixture_text|include_str)!\("([^"\n]+)"\)/gu)].map(match=>resolve(dirname(join(root,match[1]==="include_str"?binding.source:binding.manifest)),match[2]!)),resolved=resolve(root,binding.fixture);expect(literals.length).toBeGreaterThan(0);expect(literals).toContain(resolved);const data=JSON.parse(readFileSync(resolved,"utf8"));for(const key of binding.required){expect(Object.hasOwn(data,key),binding.fixture+":"+key).toBe(true);expect((database.query("SELECT EXISTS(SELECT 1 FROM json_each(?1) WHERE key=?2) present").get(JSON.stringify(data),key)as{present:number}).present).toBe(1);}}
 }finally{database.close();}

  return { cases: policy.cases.length, bindings: policy.fixtureBindings.length };
}

async function t11(ctx: AdapterContext) {
  repo = ctx.repoRoot;
 expect(new Ajv2020({strict:true}).validate(schema,fixture)).toBe(true);const row=fixture.installedBattles,root=repo,script=readFileSync(join(root,row.script,"../../../🛤️task-routes/🟦️.ts"),"utf8"),tree=ts.createSourceFile(row.script,script,ts.ScriptTarget.Latest,true),body=tree.statements.find((node):node is ts.FunctionDeclaration=>ts.isFunctionDeclaration(node)&&node.name?.text==="battleWithInstalledDashboard");expect(body).toBeDefined();const project=JSON.parse(readFileSync(join(dirname(join(root,row.script)),"📋️project.json"),"utf8")),database=new Database(":memory:");
 try{for(const route of row.routes){const routes:string[]=[],events:{kind:string;module?:string;request?:unknown}[]=[],original=Object.freeze({kind:"Original"}),control=Object.freeze({signal:new AbortController().signal}),options={invocation:original,control},ports={join,relative,process:{execPath:"owned-bun"},devToolingEnv:(value:unknown)=>value,repoTestArtifactEnvironment:(repository:string,artifactRoute:string)=>{expect(repository).toBe(root);routes.push(artifactRoute);return {SEMIO_TEST_ARTIFACT_DIR:"owned-artifacts"};},scriptInvocationEnvironment:(value:unknown,env:unknown)=>{expect(value).toBe(original);return env;},runOwnedCommand:async(command:string,args:string[],cwd:string,label:string,budget:number,received:any)=>{expect(command).toBe("owned-bun");expect(cwd).toBe(root);expect(label).toBe("dashboard:battle");expect(budget).toBe(0);expect(received.deadline).toBe(control);expect(received.signal).toBe(control.signal);expect(received.env.SEMIO_TEST_CLI).toBe("installed-native");expect(received.env.SEMIO_TEST_ARTIFACT_DIR).toBe("owned-artifacts");expect(args[0]).toBe("test");events.push({kind:"module",module:relative(root,args[1]!).replaceAll("\\","/")});},runRepositoryCargoTestExecutableV1:async(request:unknown,cwd:string,value:unknown,env:any)=>{expect(cwd).toBe(root);expect(value).toBe(original);expect(env.SEMIO_TEST_CLI).toBe("installed-native");expect(env.SEMIO_TEST_ARTIFACT_DIR).toBe("owned-artifacts");events.push({kind:"native",request});}};
 const program=ts.transpileModule(body!.getText(tree).replace(/^export\s+/,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,run=new Function(...Object.keys(ports),program+";return battleWithInstalledDashboard;")(...Object.values(ports));await run(dirname(join(root,row.script)),root,route.suite,options,"installed-native");const expected=database.query("select json_extract(value,'$.module') module,json_extract(value,'$.test') test from json_each(?1) where json_extract(value,'$.suite')=?2").get(JSON.stringify(row.routes),route.suite)as{module:string;test:string};expect(routes).toEqual(["dashboard-"+route.suite]);expect(events).toEqual([{kind:"module",module:expected.module},{kind:"native",request:{version:1,manifest:row.manifest,package:row.package,target:{kind:"test",name:expected.test},arguments:["--test-threads=1"]}}]);
 const target=project.targets[route.target],semio=target.metadata.semio;expect(target.options.forwardAllArgs).toBe(false);expect(target.outputs).toEqual([]);expect(target.dependsOn).toEqual([]);expect(target.cache).toBe(false);expect(semio.sourceInputObservation).toBe("freshness");expect(semio.runtimeSourceEntries).toEqual(["{workspaceRoot}/"+row.authority,"{workspaceRoot}/"+route.module]);for(const input of route.inputs)expect(target.inputs).toContain(input);expect(semio.execution).toEqual({version:1,kind:"orchestration",children:[{project:"@semio-tech/repo-dashboard-rs",target:"compile"}]});}
 }finally{database.close();}

  return { routes: row.routes.map((route: any) => route.suite) };
}

async function tp1(ctx: AdapterContext) {
  repo = ctx.repoRoot;
 expect(new Ajv2020({strict:true}).validate(proofsSchema,proofs)).toBe(true);const root=join(repo,proofs.sourceRoot),source=readModuleTreeSource(join(root,proofs.testRoot)),db=new Database(":memory:");
 try{for(const feature of proofs.features){const text=readFileSync(join(root,feature.path),"utf8"),scenarios=[...text.matchAll(/^\s*Scenario:\s*(.+?)\s*$/gm)].map(match=>match[1]);expect(scenarios).toEqual(feature.cases.map(row=>row.scenario));
 const names=(db.query("SELECT json_extract(value,'$.scenario') scenario FROM json_each(?1)").all(JSON.stringify(feature.cases))as{scenario:string}[]).map(row=>row.scenario);expect(names).toEqual(scenarios);
 for(const row of feature.cases)for(const name of row.tests){expect(source,new Error(name).message).toMatch(new RegExp("#\\[test\\]\\s*fn\\s+"+name+"\\s*\\("));expect((db.query("SELECT instr(?1,?2)>0 present").get(source,"fn "+name+"(")as{present:number}).present).toBe(1);}
 }}finally{db.close();}

  return { features: proofs.features.map((feature: any) => feature.path) };
}

async function tp2(ctx: AdapterContext) {
  repo = ctx.repoRoot;
 expect(new Ajv2020({strict:true}).validate(proofsSchema,proofs)).toBe(true);const db=new Database(":memory:");try{for(const file of proofs.silentSources){const source=readFileSync(join(repo,proofs.sourceRoot,file),"utf8");for(const token of proofs.forbidden){expect(source,file+":"+token).not.toContain(token);expect((db.query("SELECT instr(?1,?2) found").get(source,token)as{found:number}).found).toBe(0);}}}finally{db.close();}

  return { sources: proofs.silentSources, forbidden: proofs.forbidden };
}

let windowsAndUnit: Promise<any> | undefined;

const handle = (run: (ctx: AdapterContext) => Promise<unknown>) => ({ oracle: async (ctx: AdapterContext) => ({ projection: await run(ctx) }) });

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "a-selected-test-suite-shares-one-current-execution-context": { oracle: async (ctx: AdapterContext) => ({ projection: await t2(ctx, fixture.cases.filter((row) => (row.segments[0] ?? "default") === ctx.row())) }) },
    "window-regressions-follow-their-current-native-crate-owners": { oracle: async (ctx: AdapterContext) => { windowsAndUnit ??= t3(ctx); return { projection: { ...(await windowsAndUnit).windows, ...(await t4(ctx)) } }; } },
    "unit-selection-needs-no-installed-dashboard": { oracle: async (ctx: AdapterContext) => { windowsAndUnit ??= t3(ctx); return { projection: (await windowsAndUnit).unit }; } },
    "borrowed-immutable-observations-run-the-current-carved-native-owner": handle(t1),
    "every-carved-value-law-uses-its-real-native-test-owner": handle(async (ctx) => ({ ...(await t5(ctx)), ...(await t6(ctx)) })),
    "dispatch-source-laws-run-without-native-installation": handle(t7),
    "human-help-names-only-the-canonical-dashboard-entry": handle(t8),
    "static-source-audits-retain-their-actual-assets": handle(t9),
    "an-existing-law-file-must-be-mounted-by-its-selected-library": handle(t10),
    "installed-journeys-and-load-retain-their-exact-runtime-entries": handle(t11),
    "static-feature-proofs-match-the-actual-behavioural-test-names": handle(tp1),
    "dashboard-source-stays-silent-about-the-terminal": handle(tp2),
  },
});
