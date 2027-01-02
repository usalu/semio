import {afterAll,expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,unlinkSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import prefixCases from "../../../../⌨️cli/🧪️tests/🧫️fixtures/🚪️entrypoint/repo-prefix.json" with {type:"json"};
import queryCases from "../../../../⌨️cli/🧪️tests/🧫️fixtures/🚪️entrypoint/query-route.json" with {type:"json"};
import {publicRepoCommandV1} from "../../📥️caller/🚪️command/🟦️.ts";
import Ajv from "ajv";
import yargsParser from "yargs-parser";
import catalogue from "../../⚙️operations/🔣️catalog.json" with {type:"json"};
import policy from "../🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {findWorkspaceRoot} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {buildDoorLightLoadersV1,buildDoorRequestsHelpV1,findBuildDoorRootV1,planBuildDoorV1,renderBuildDoorRefusalV1,runBuildDoorV1,selectBuildDoorArgumentsV1,type BuildDoorPlanV1,type BuildDoorPolicyV1} from "../🟦️.ts";
import {buildHelpForArgumentsV1} from "../../⚙️operations/📖️help/🟦️.ts";
import {runWithStaleReexecV1} from "../../🧷️format-stamps/🔄️reexec/🟨️.mjs";
import {buildInvocationRequestsHelpV1,parseBuildInvocationV1} from "../../🧭️invocation/🟦️.ts";

const scratch=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"door-"));
const runtimes=join("Library","Caches","semio","runtimes"),linked=join(scratch,"home",runtimes);
afterAll(()=>{try{unlinkSync(linked);}catch{}rmSync(scratch,{recursive:true,force:true});});
/** 🏠️ The home of the doors this file starts: a registry of agent sessions of its own, and on macOS a home folder in which only the store of runtimes is the real one, by a link the clean-up takes away first, and that holds no replica agent, so a door has none to look after in the home of the person who runs the test. */
const ownHome=():Readonly<Record<string,string>>=>{
 const sessions={SEMIO_AGENT_SESSION_DIRECTORY:join(scratch,"sessions")},home=join(scratch,"home");if(process.platform!=="darwin")return sessions;
 mkdirSync(dirname(linked),{recursive:true});symlinkSync(join(homedir(),runtimes),linked);return{...sessions,HOME:home};
};
const operations=catalogue.operations.map(operation=>operation.name).join(", "),subcommandsOf=(name:string)=>(catalogue.operations.find(operation=>operation.name===name)?.subcommands??[]).map(row=>row.name).join(", "),rules=policy as unknown as BuildDoorPolicyV1;
const entry=resolve(import.meta.dir,"🏃️direct/📜️driver.ts"),script=resolve(import.meta.dir,"../../📜️script.ts"),cleanEnvironment={...Object.fromEntries(Object.entries(process.env).filter(([key])=>!key.startsWith("SEMIO_SCRIPT")&&!key.startsWith("SEMIO_BUILD_")&&key!=="SEMIO_LANGUAGE"&&key!=="SEMIO_REPO_SEAL")),...ownHome()};
const run=(program:string,args:readonly string[],language:string,extra:Record<string,string>={})=>spawnSync(process.execPath,[program,...args],{encoding:"utf8",timeout:60_000,env:{...cleanEnvironment,SEMIO_LANGUAGE:language,...extra}});

test("the public child command preserves checkout paths and opaque arguments against SQLite",()=>{
 const db=new Database(":memory:");
 try{
  for(const row of prefixCases){
   if(!row.root||!row.remaining)continue;
   const args=JSON.stringify(row.remaining);
   const expected=db.query("select json_group_array(value) as argv from (select '--repo' as value union all select ? union all select value from json_each(?))").get(row.root,args) as {argv:string};
   const words=JSON.parse(expected.argv);
   expect(publicRepoCommandV1(row.root,row.remaining,{}).slice(0,2)).toEqual(["repo",words]);
   expect(publicRepoCommandV1(row.root,row.remaining,{SEMIO_REPO_BINARY:"/a b/repo"}).slice(0,2)).toEqual(["/a b/repo",words]);
  }
 }finally{db.close();}
});

test("the policy is closed, every refusal is bilingual with the same placeholders, and it only names what the catalogue declares",()=>{
 const ajv=new Ajv({strict:true,allErrors:true}),validate=ajv.compile(schema);
 expect(validate(policy),JSON.stringify(validate.errors)).toBe(true);
 expect(validateJsonSchemaSubset(schema,policy)).toEqual([]);
 const mutate=(change:(copy:any)=>void)=>{const copy=structuredClone(policy);change(copy);return copy;};
 for(const bad of [mutate(copy=>{copy.light[0].call="spawn";}),mutate(copy=>{delete copy.texts.invalidValue.de;}),mutate(copy=>{copy.extra=1;}),mutate(copy=>{copy.refusedExitCode=1;}),mutate(copy=>{copy.light.push({operation:"Leases",export:"x",call:"args-options"});})]){
  expect(validate(bad)).toBe(false);
  expect(validateJsonSchemaSubset(schema,bad).length).toBeGreaterThan(0);
 }
 const names=new Map(catalogue.operations.map(operation=>[operation.name,operation]));
 expect(Object.keys(buildDoorLightLoadersV1).sort()).toEqual(rules.light.map(row=>row.operation).sort());
 for(const row of rules.light)expect(names.get(row.operation)?.requires,row.operation).toBe("none");
 for(const name of rules.closedSubcommands)expect((names.get(name) as {subcommands?:unknown[]}|undefined)?.subcommands?.length,name).toBeGreaterThan(0);
 for(const {operation,subcommand} of rules.localNativeQueries){
  const row=names.get(operation);
  const verb=row?.subcommands?.find(entry=>entry.name===subcommand);
  expect(verb,`${operation} ${subcommand}`).toBeDefined();
  expect((verb as {effect?:string}|undefined)?.effect??row?.effect).toBe("query");
  expect((verb as {requires?:string}|undefined)?.requires??row?.requires).toBe("none");
  expect(row?.nativeHandlers?.length).toBeGreaterThan(0);
 }
 for(const id of Object.keys(rules.texts) as (keyof BuildDoorPolicyV1["texts"])[]){
  expect(Object.keys(rules.texts[id]).sort(),id).toEqual([...catalogue.languages].sort());
  const placeholders=(text:string)=>[...text.matchAll(/\{([A-Za-z]+)\}/gu)].map(match=>match[1]).sort().join(",");
  expect(new Set(catalogue.languages.map(language=>placeholders(rules.texts[id][language]!))).size,id).toBe(1);
 }
 expect(catalogue.flags.find(row=>row.name==="--workers")?.valueName).toMatch(/\|/u);
 expect(catalogue.flags.find(row=>row.name==="--tool")?.valueName,"the build implementations come from the backend registry, so the door cannot close the list").not.toMatch(/\|/u);
});

test("the pre-mesh serve routes agree with the native ingress fixture",()=>{
 const db=new Database(":memory:");
 try{
  const direct=db.query<{verb:string;enabled:number},[string]>(`SELECT json_extract(value,'$.args[1]') AS verb,
   coalesce(json_extract(value,'$.localNative'),0) AS enabled FROM json_each(?1)
   WHERE json_extract(value,'$.args[0]')='serve' AND json_extract(value,'$.args[1]') NOT LIKE '--%'`).all(JSON.stringify(queryCases));
  const published=new Set(rules.localNativeQueries.filter(row=>row.operation==="serve").map(row=>row.subcommand));
  expect(direct.map(row=>row.verb).sort()).toEqual(["list","logs","start","status","stop","wait"]);
  for(const {verb,enabled} of direct)expect(published.has(verb),verb).toBe(enabled===1);
  expect(published.size).toBe(4);
 }finally{db.close();}
});

test("every route vector plans as declared, in English and German, from the catalogue alone",()=>{
 const database=new Database(":memory:");
 try{const oracle=database.query(`WITH args AS (SELECT CAST(key AS INTEGER) k,value FROM json_each(?1)), boundary AS (SELECT coalesce(min(k),999999) n FROM args WHERE value='--'), head AS (SELECT value FROM args,boundary WHERE k>1 AND k<n) SELECT CASE WHEN (SELECT value FROM args WHERE k=0)='run' AND (SELECT value FROM args WHERE k=1) IN ('@semio-tech/repo-dashboard-rs:run','@semio-tech/repo-dashboard-rs:daemon','@semio-tech/repo-dashboard-rs:preferences') AND NOT EXISTS (SELECT 1 FROM head WHERE value GLOB '--graph' OR value GLOB '--graph=*' OR value GLOB '--batch' OR value GLOB '--batch=*' OR value GLOB '--parallel' OR value GLOB '--parallel=*' OR value GLOB '--exclude-dependencies' OR value GLOB '--exclude-dependencies=*') THEN 'dashboard' ELSE 'other' END route`);
 for(const row of fixture.plans){
  const plan=planBuildDoorV1(row.args,{SEMIO_LANGUAGE:row.language,...(row as {environment?:Record<string,string>}).environment}),expected=structuredClone(row.route) as {values?:Record<string,string>};
  if(expected.values?.known==="@operations")expected.values.known=operations;
  if(expected.values?.known?.startsWith("@subcommands:"))expected.values.known=subcommandsOf(expected.values.known.slice(13));
  expect(plan,row.name).toEqual({language:row.language,route:expected} as BuildDoorPlanV1);
  const typed=row.args,body=typed[0]==="repo"?typed.slice(1):typed,selection=selectBuildDoorArgumentsV1(body,{SEMIO_LANGUAGE:row.language,...(row as {environment?:Record<string,string>}).environment});
  if(!("refused" in selection))expect(plan.route.kind==="dashboard"?"dashboard":"other",row.name).toBe((oracle.get(JSON.stringify(selection.args)) as {route:string}).route);
 }
 }finally{database.close();}
});

test("the selection equals the invocation parser and the command equals yargs-parser, an independent reader",()=>{
 for(const row of fixture.plans){
  const typed=row.args,prefix=typed[0]==="repo"?1:0,body=typed.slice(prefix),environment={SEMIO_LANGUAGE:row.language,...(row as {environment?:Record<string,string>}).environment} as NodeJS.ProcessEnv;
  if(["build","test"].includes(typed[0]!)||row.route.kind==="refused"&&(row.route as {id:string}).id==="invalidValue")continue;
  const selection=selectBuildDoorArgumentsV1(body,environment);
  if("refused" in selection)throw Error(row.name);
  expect(selection.args,row.name).toEqual(parseBuildInvocationV1(body,environment).args);
  expect(buildDoorRequestsHelpV1(selection.args),row.name).toBe(buildInvocationRequestsHelpV1(selection.args));
  const boundary=body.indexOf("--"),head=body.slice(0,boundary<0?undefined:boundary),parsed=yargsParser(head,{string:["tool","workers","graph-policy","lang"],boolean:["help"],alias:{help:["h"]}});
  const first=selection.args[0]??"";expect(parsed._[0]===undefined?"":String(parsed._[0]),row.name).toBe(first.startsWith("-")?"":first);
  expect(parsed.help===true||selection.args.length===0,row.name).toBe(buildDoorRequestsHelpV1(selection.args));
 }
});

test("a refusal renders in every catalogue language exactly as the fixture states",()=>{
 for(const row of fixture.refusals)for(const language of catalogue.languages)expect(renderBuildDoorRefusalV1({kind:"refused",id:row.id as "unknownCommand",values:Object.fromEntries(Object.entries(row.values).flatMap(([key,value])=>value===undefined?[]:[[key,value]]))},language),`${row.id} ${language}`).toBe(row.text[language as "en"|"de"]);
 expect(()=>renderBuildDoorRefusalV1({kind:"refused",id:"invalidValue",values:{}},"fr")).toThrow(/No invalidValue text for fr/u);
});

test("the front door acts on its plan: help is rendered, refusals go to the error stream with the policy exit code, light commands get their declared call, the rest asks for the full implementation",async()=>{
 const log:{write:string[];error:string[];exit:number[];load:string[];call:unknown[]}={write:[],error:[],exit:[],load:[],call:[]},environment={SEMIO_LANGUAGE:"de"} as NodeJS.ProcessEnv;
 const ports=(modules:Record<string,Record<string,unknown>>)=>({write:(line:string)=>log.write.push(line),error:(line:string)=>log.error.push(line),exit:(code:number)=>log.exit.push(code),load:async(operation:string)=>{log.load.push(operation);return modules[operation]!;}});
 const modules={leases:{runLeasesCliV1:async(...call:unknown[])=>{log.call.push(["leases",...call.slice(0,3)]);return 3;}},capacity:{runCapacityCommandV1:async(...call:unknown[])=>{log.call.push(["capacity",call[0],(call[1] as {environment:{SEMIO_LANGUAGE:string}}).environment.SEMIO_LANGUAGE]);return 5;}}};
 expect(await runBuildDoorV1("/w",["repo","run","--help"],environment,ports(modules))).toBe("handled");
 expect(log.write).toEqual([buildHelpForArgumentsV1(["run","--help"],environment)]);
 expect(await runBuildDoorV1("/w",["repo","tools","status"],environment,ports(modules))).toBe("handled");
 expect(log.error).toEqual([rules.texts.unknownSubcommand.de!.replace("{subcommand}","status").replaceAll("{command}","tools").replace("{known}",subcommandsOf("tools"))]);
 expect(log.exit).toEqual([rules.refusedExitCode]);
 expect(await runBuildDoorV1("/w",["repo","leases","status","--json"],environment,ports(modules))).toBe("handled");
 expect(await runBuildDoorV1("/w",["repo","capacity","status"],environment,ports(modules))).toBe("handled");
 expect(log.load).toEqual(["leases","capacity"]);
 expect(log.call).toEqual([["leases","/w",["status","--json"],{...environment,SEMIO_LANGUAGE:"de"}],["capacity",["status"],"de"]]);
 expect(log.exit).toEqual([rules.refusedExitCode,3,5]);
 const loaded=log.load.length,dashboard:unknown[]=[];
 expect(await runBuildDoorV1("/w",["repo","run","@semio-tech/repo-dashboard-rs:run","--output=stream","--"],environment,{...ports(modules),dashboard:async(root,args,localized)=>{dashboard.push([root,args,localized.SEMIO_LANGUAGE]);return 0;}})).toBe("handled");
 expect(dashboard).toEqual([["/w",["run","@semio-tech/repo-dashboard-rs:run","--output=stream","--"],"de"]]);
 expect(log.load.length).toBe(loaded);
 const before=log.load.length;
 expect(await runBuildDoorV1("/w",["repo","run","a:b"],environment,ports(modules))).toBe("full");
 expect(await runBuildDoorV1("/w",["build","x"],environment,ports(modules))).toBe("full");
 expect(log.load.length).toBe(before);
 expect(await runBuildDoorV1("/w",["repo","--language=fr","leases","status"],{},ports(modules))).toBe("handled");
 expect(log.error.at(-1)).not.toBe("");
 expect(log.exit.at(-1)).toBe(rules.refusedExitCode);
});

test("a light command refuses a call its parser rejects before any source snapshot is captured",async()=>{
 const observed:(readonly string[])[]=[],errors:string[]=[],exits:number[]=[];
 const ports={
  snapshot:async(operation:readonly string[])=>{observed.push(operation);return 130;},
  write:()=>{},error:(line:string)=>{errors.push(line);},exit:(code:number)=>{exits.push(code);},
  load:async(operation:string)=>buildDoorLightLoadersV1[operation]!()
 };
 for(const args of [["typecheck"],["typecheck","--dry-run"],["test-file"]]){
  expect(await runBuildDoorV1("/w",["repo",...args],{SEMIO_LANGUAGE:"en"},ports),args.join(" ")).toBe("handled");
 }
 expect(observed).toEqual([]);
 expect(errors).toHaveLength(3);
 expect(errors[0]).toContain("Expected: repo typecheck");
 expect(exits).toEqual([rules.refusedExitCode,rules.refusedExitCode,rules.refusedExitCode]);
 expect(await runBuildDoorV1("/w",["repo","typecheck","a.ts"],{SEMIO_LANGUAGE:"en"},ports)).toBe("handled");
 expect(observed).toEqual([["typecheck","a.ts"]]);
});

test("snapshots run only for executable plans and cancellation precedes dispatch",async()=>{
 const observed:(readonly string[])[]=[],exits:number[]=[];
 const ports={
  snapshot:async(operation:readonly string[])=>{observed.push(operation);return 130;},
  write:()=>{},error:()=>{},exit:(code:number)=>{exits.push(code);},
  load:async()=>{throw Error("unexpected command dispatch");}
 };
 for(const args of [["run","--help"],["run"],["run","a:b"],["capacity","status"]]){
  expect(await runBuildDoorV1("/w",["repo",...args],{SEMIO_LANGUAGE:"en"},ports)).toBe("handled");
 }
 expect(observed).toEqual([["run","a:b"],["capacity","status"]]);
 expect(exits).toEqual([rules.refusedExitCode,130,130]);
});

test("the front door finds the workspace root exactly as the routing module does",()=>{
 expect(findBuildDoorRootV1(import.meta.dir)).toBe(findWorkspaceRoot(import.meta.dir));
 for(const row of fixture.roots){
  const base=mkdtempSync(join(scratch,"root-"));
  for(const [name,text] of Object.entries(row.files)){mkdirSync(dirname(join(base,name)),{recursive:true});writeFileSync(join(base,name),text);}
  const start=join(base,row.start);
  if(row.expected===null){
   const messages=[()=>findBuildDoorRootV1(start,{},base),()=>findWorkspaceRoot(start,{stopAt:base})].map(call=>{try{call();return "";}catch(error){return (error as Error).message;}});
   expect(messages[0],row.name).not.toBe("");
   expect(messages[0],row.name).toBe(messages[1]!);
  }else{
   expect(findBuildDoorRootV1(start,{}),row.name).toBe(join(base,row.expected));
   expect(findBuildDoorRootV1(start,{}),row.name).toBe(findWorkspaceRoot(start));
  }
 }
});

test("the real front door prints the same help as the build script, refuses before any storage in both languages, and delegates a full command",()=>{
 for(const operation of ["leases","capacity","doctor"])for(const language of ["en","de"]){
  const door=run(entry,["repo",operation,"--help"],language),old=run(script,["repo",operation,"--help"],language);
  expect(door.status,`${operation} ${language}`).toBe(0);
  expect(door.stdout,`${operation} ${language}`).toBe(old.stdout);
  expect(door.stderr,`${operation} ${language}`).toBe("");
 }
 const bare=run(entry,["repo"],"en");
 expect(bare.status).toBe(0);
 expect(bare.stdout).toBe(`${buildHelpForArgumentsV1([],{SEMIO_LANGUAGE:"en"})}\n`);
 const german=run(entry,["repo","run","--help","--language=de"],"en");
 expect(german.stdout).toContain("Verwendung");
 const refused=run(entry,["repo","tools","status"],"de");
 expect(refused.status).toBe(rules.refusedExitCode);
 expect(refused.stdout).toBe("");
 expect(refused.stderr).toContain("Unbekannter Unterbefehl");
 const unknown=run(entry,["repo","nonsense"],"en");
 expect(unknown.status).toBe(rules.refusedExitCode);
 expect(unknown.stderr).toContain(operations);
});

test("a command whose synopsis opens with a required positional is refused by the front door when it is missing, in both languages, checked against yargs-parser and an independent synopsis reading, and before any capacity wait", () => {
  const route = (typed: string[]) => planBuildDoorV1(typed, {}, { language: () => "en" }).route as { kind: string; id?: string; values?: Record<string, string> };
  let refused = 0;
  for (const operation of catalogue.operations) {
    const lead = /^\S+\s+(<\S*)/u.exec(operation.synopsis)?.[1];
    for (const typed of [[operation.name], [operation.name, "--dry-run"], ["repo", operation.name]]) {
      const planned = route(typed);
      if (lead === undefined) expect(planned.id, typed.join(" ")).not.toBe("missingArgument");
      else { refused++; expect([planned.kind, planned.id, planned.values?.command, planned.values?.usage], typed.join(" ")).toEqual(["refused", "missingArgument", operation.name, lead]); expect(yargsParser(typed.slice(typed[0] === "repo" ? 2 : 1).filter(argument => !argument.startsWith("-")))._.length).toBe(0); }
    }
    if (lead !== undefined) {
      expect(route([operation.name, "p:t"]).id).not.toBe("missingArgument");
      expect(yargsParser([operation.name, "p:t"])._.length).toBe(2);
      expect(route([operation.name, "--help"]).kind).toBe("help");
      expect(route([operation.name, "--", "x"]).id).toBe("missingArgument");
    }
  }
  expect(refused).toBeGreaterThanOrEqual(6);
  const texts = rules.texts as unknown as Record<string, Record<string, string>>;
  const placeholders = (text: string) => [...text.matchAll(/\{([A-Za-z]+)\}/gu)].map(match => match[1]).sort().join(",");
  expect(placeholders(texts.missingArgument!.en!)).toBe(placeholders(texts.missingArgument!.de!));
  expect(renderBuildDoorRefusalV1({ kind: "refused", id: "missingArgument", values: { command: "run", usage: "<project:target[:configuration]>" } }, "de")).toBe('"repo run" braucht <project:target[:configuration]>. "repo run --help" zeigt die Hilfe.');
  const first = run(entry, ["run"], "de"), second = run(entry, ["--language=en", "run", "--dry-run"], "en");
  expect([first.status, second.status]).toEqual([2, 2]);
  expect(first.stderr).toContain("braucht <project:target[:configuration]>");
  expect(second.stderr).toContain('needs <project:target[:configuration]>');
  for (const result of [first, second]) expect(result.stderr + result.stdout).not.toMatch(/\[capacity\]|\[script\]|source snapshot|Quelltext-Momentaufnahme/iu);
});

test("the front door says what it works on at the declared cadence, in the chosen language or both, checked against SQLite", async () => {
  const { startBuildDoorLivenessV1 } = await import("../🟦️.ts"), database = new Database(":memory:");
  try {
    expect(rules.liveness.delaysSeconds).toEqual([5, 10, 20]);
    expect(rules.liveness.repeatSeconds).toBe(30);
    const holes = (text: string) => [...text.matchAll(/\{([a-z]+)\}/gu)].map(match => match[1]).sort().join(",");
    expect(holes(rules.liveness.texts.en)).toBe(holes(rules.liveness.texts.de));
    const cases: [Record<string, string>, string[]][] = [[{ SEMIO_LANGUAGE: "de" }, ["de"]], [{ SEMIO_LANGUAGE: "en" }, ["en"]], [{}, ["en", "de"]]];
    for (const [environment, languages] of cases) {
      const lines: string[] = [], stop = startBuildDoorLivenessV1(environment as NodeJS.ProcessEnv, { write: line => lines.push(line), phase: () => "source.capture", delaysMilliseconds: [5, 10, 20], repeatMilliseconds: 10 });
      await Bun.sleep(120); stop();
      const count = lines.length;
      expect(count, JSON.stringify(environment)).toBeGreaterThanOrEqual(languages.length * 3);
      for (let index = 0; index < languages.length; index++) {
        const oracle = database.query("select replace(replace(json_extract(?1,'$.'||?2),'{seconds}',?3),'{phase}','source.capture') text").get(JSON.stringify(rules.liveness.texts), languages[index], /after (\d+) s|seit (\d+) s/u.exec(lines[index]!)?.slice(1).find(Boolean) ?? "") as { text: string };
        expect(lines[index], JSON.stringify(environment)).toBe(oracle.text);
      }
      await Bun.sleep(40); expect(lines.length).toBe(count);
    }
    const unknown: string[] = [], stopUnknown = startBuildDoorLivenessV1({ SEMIO_LANGUAGE: "en" } as NodeJS.ProcessEnv, { write: line => unknown.push(line), phase: () => undefined, delaysMilliseconds: [1], repeatMilliseconds: 1000 });
    await Bun.sleep(30); stopUnknown();
    expect(unknown[0]).toContain(`last phase started: ${rules.liveness.unknownPhase}`);
  } finally { database.close(); }
});


test("capacity scheduling hands stale implementation to the outer restart owner",async()=>{
 const db=new Database(":memory:");
 try{for(const row of fixture.capacityRestart){
  let runs=0,launches=0,outcome="",exited:number|undefined;
  const oracle=(db.query("select case when ? = ? then ? else ? end as answer").get(row.failure,"stale","reexecuted","refused") as {answer:string}).answer;
  const environment={SEMIO_LANGUAGE:"en"};
  const ports={write:()=>{},error:()=>{},exit:(code:number)=>{exited=code;},load:async()=>({runCapacityCommandV1:async(_args:unknown,context:{onChildStart?:()=>void})=>{runs++;if(row.failure==="postspawn-stale")context.onChildStart?.();throw Object.assign(Error("reservation"),row.failure!=="ordinary"?{code:"SEMIO_STALE_IMPLEMENTATION",moved:[]}:{})}}),restart:async(run:()=>Promise<void>,_argv:readonly string[],_environment:NodeJS.ProcessEnv,canRestart:()=>boolean)=>{
   const result=await runWithStaleReexecV1(run,{outermost:true,environment,canRestart,launch:async()=>{launches++;return 0;},write:()=>{},sleep:async()=>{}});outcome=result.status;
  }};
  try{await runBuildDoorV1("/w",row.args,environment,ports);}catch{outcome="refused";}
  expect(outcome,row.name).toBe(oracle);expect(outcome,row.name).toBe(row.expected);expect(runs).toBe(1);expect(launches).toBe(row.failure==="stale"?1:0);expect(exited).toBeUndefined();
 }}finally{db.close();}
});


test("capacity stale before child reexecutes once and starts its child once",()=>{
 const marker=join(scratch,"capacity-restart"),fixturePath=join(import.meta.dir,"🧫️fixtures/capacity-restart.ts");
 const child=spawnSync(process.execPath,[entry,"repo","tools","exec","--light","bun","--",fixturePath,marker],{encoding:"utf8",timeout:30000,env:cleanEnvironment});
 expect(child.status,child.stderr).toBe(0);
 expect(readFileSync(marker,"utf8").split("\n").filter(Boolean)).toEqual(["before-child","child-started"]);
 expect(child.stderr).toContain("Stale loaded exact Source reader");
});


test("capacity stale after child never reexecutes",()=>{
 const marker=join(scratch,"capacity-postspawn"),fixturePath=join(import.meta.dir,"🧫️fixtures/capacity-restart.ts");
 const child=spawnSync(process.execPath,[entry,"repo","tools","exec","--light","bun","--",fixturePath,marker,"postspawn"],{encoding:"utf8",timeout:30000,env:cleanEnvironment});
 expect(child.status).not.toBe(0);
 expect(readFileSync(marker,"utf8").split("\n").filter(Boolean)).toEqual(["child-started"]);
 expect(child.stderr).toContain("SEMIO_STALE_IMPLEMENTATION");expect(child.stderr).toContain("publication changed after child");
});
