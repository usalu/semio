import {gitQuietEnvironmentV1} from "../../../../../../🔨️modules/🏃️process/🧰️tools/🌿️git/🔕️monitor/🟦️.ts";
import {spawnSync} from "node:child_process";
import {existsSync,readFileSync,realpathSync,statSync} from "node:fs";
import {dirname,isAbsolute,posix as unix,relative,resolve,sep} from "node:path";
import {testOwnerProjectName,discoverExactTestCase} from "../../../🧪️test/🧭️case-discovery/🟦️.ts";
import {TAXONOMY_REL_PATH,TEST_DOMAIN_REL_PATH,testTaxonomy,testFeatureFilename} from "../../../🧪️test/🗂️taxonomy/🟦️.ts";
import policy from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {expandProcessTestSuiteV1,processTestSuiteToolsV1,readProcessTestTableV1,type ProcessTestSuiteV1,type ProcessTestTableV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🗂️suites/🟦️.ts";
import {createRequire} from "node:module";
import {isRepoErrorV1,type RepoErrorV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {refuseTestFileV1,testFileTextV1,type TestFileLanguageV1} from "./📖️texts/🟦️.ts";
import {testFileFailuresV1,type TestFileFailureV1} from "./🩻️failures/🟦️.ts";
import type {TestFileVitestOwnerV1} from "./🧪️vitest/📍️declarations/🟦️.ts";
import {testFileCodeV1,testFileCargoSelectionV1,testFileCargoTargetManifestsV1,testFileDeclarationProblemsV1,testFileDeclaredByPathV1,testFileDeclaredOrRefuseV1,testFileFactsV1,testFileGoSelectionV1,type TestFileCargoIndexV1,type TestFileCargoSelectionV1,type TestFileEnvironmentV1,type TestFileRunnerIdV1,type TestFileSelectionV1} from "./🧭️runner/🟦️.ts";

/** 📐️ The closed policy of `repo test-file`: the suite tables it routes through, what it strips from and scrubs out of the environment, and its limits.
 * @see ./🧬️schema/🔣️.json */
export type TestFilePolicyV1=Readonly<typeof policy>;
/** 🗂️ One suite table a test file can be routed through. */
export type TestFileTableV1=TestFilePolicyV1["tables"][number];
/** 📝️ The closed arguments of `repo test-file`. */
/** 🎚️ The levels a case run takes: the quick scenarios, or the long ones as well. */
export type TestFileLevelV1="quick"|"long";
export type TestFileOptionsV1=Readonly<{files:readonly string[];json:boolean;bail:boolean;dryRun:boolean;affected:boolean;remoteOnly?:true;level?:TestFileLevelV1;language:TestFileLanguageV1|undefined}>;
/** 🎯️ Where one test file runs: the suite that owns it (or the plain route) and how its runner treats it. */
export type TestFileRouteV1=Readonly<{file:string;mode:"suite"|"plain"|"oracle"|"vitest"|"case"|"cargo"|"go";runner:TestFileRunnerIdV1;environment:TestFileEnvironmentV1;table:string|null;suite:string;owner:string;typecheck:"none"|"strict"|"strict-indexed";budgetMs:number;preparationMs?:number;python:boolean;launcher:string|null;runsOnHost:boolean;vitestRoot?:string;vitestConfig?:string;caseTarget?:Readonly<{project:string;arguments:readonly string[]}>;selection?:TestFileSelectionV1}>;
/** 📋️ What a dry run prints: every route and nothing executed. */
export type TestFilePlanV1=Readonly<{version:1;files:readonly TestFileRouteV1[]}>;
/** 🧾️ The outcome of one file. `seconds` and `runningMs` count only the time the file's child ran, from the moment its capacity grant was held; `budgetMs` is the running budget it was given (a file used `runningMs` of `budgetMs`), `waitedMs` the time it waited for the grant before that. A file that waited longer than the capacity bound never ran: status `not-run` with `notRun` `capacity`, which is neither a pass nor a failure; so is `notRun` `fault`, a test program that ended without any test result, whose `fault` says how it ended. */
/** 📮️ A provisional local Cargo receipt identified by the child nonce and content digest. */
export type TestFileProvisionalCargoReceiptV1=Readonly<{version:1;token:string;sha256:string;name:string}>;

/** 🧾️ The source identity and process platform for a successful local native Cargo test. */
export type TestFileNativeEvidenceV1=Readonly<{version:1;platform:string;arch:string;snapshotDigest:string;source:import("../🧭️invocation/🗓️schedule/🦀️source/🟦️.ts").CargoSourceIdentityV1}>;

export type TestFileProgramFaultV1=Readonly<{exitCode:number|null;signal:string|null}>;
export type TestFileRowV1=Readonly<{file:string;mode:"suite"|"plain"|"oracle"|"vitest"|"case"|"cargo"|"go";table:string|null;suite:string;status:"passed"|"failed"|"skipped"|"not-run";seconds:number;pass?:number;fail?:number;error?:string;tail?:string;failures?:readonly TestFileFailureV1[];failuresOmitted?:number;ranOn?:string;ranHere?:string;unverified?:readonly TestFileUnmetV1[];runningMs?:number;budgetMs?:number;waitedMs?:number;schedulerWaitedMs?:number;shared?:boolean;notRun?:"capacity"|"fault"|"banned";fault?:TestFileProgramFaultV1;nativeEvidence?:TestFileNativeEvidenceV1;provisionalCargoReceipt?:TestFileProvisionalCargoReceiptV1}>;
/** 🚫️ One declared need of a test file that no machine could meet: a managed tool, a system tool or a condition of the machine. */
export type TestFileUnmetV1=Readonly<{kind:"managed"|"system"|"condition";id:string}>;
/** 🧰️ What one test file declares it needs to run at all: managed tools (provisioned through `repo tools setup` when missing), system tools (only found) and conditions of the machine.
 * @see ./🧬️schema/🔣️.json */
export type TestFileNeedV1=Readonly<{file:string;managed?:readonly string[];system?:readonly string[];conditions?:readonly string[]}>;
/** 📤️ The structured result of one run: `failed` when a file failed, else `incomplete` when a file was not run for lack of capacity (retry later, exit code 3), else `passed`. */
export type TestFileResultV1=Readonly<{version:1;status:"passed"|"failed"|"incomplete";seconds:number;bail:boolean;counts:Readonly<{passed:number;failed:number;skipped:number;notRun:number}>;files:readonly TestFileRowV1[]}>;

const toolPolicy=policy as TestFilePolicyV1,valuedOptions=["--language","--level"] as const,plainOptions=["--json","--bail","--dry-run","--affected","--remote-only"] as const;

/** 🛡️ Reads the policy under its closed schema. */
export function readTestFilePolicyV1(value:unknown=policy):TestFilePolicyV1{
 const errors=validateJsonSchemaSubset({$ref:"#/definitions/Policy"},value,schema as never);
 if(errors.length)throw Error("test-file-policy-invalid:"+JSON.stringify(errors[0]));
 const problems=testFileDeclarationProblemsV1(value as TestFilePolicyV1);
 if(problems.length)throw Error("test-file-policy-invalid:"+problems[0]);
 return value as TestFilePolicyV1;
}

/** 📍️ The checkout-relative files that define this tool: its policy and the schema that closes it. */
export const TEST_FILE_TOOL_FILES_V1=Object.freeze({policy:"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🔣️.json",schema:"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧬️schema/🔣️.json"});

/** 🛂️ The policy that judges the files of a checkout: the policy and schema the checkout itself holds, else the ones this tool ships. A land overlay holds the staged ones, so a staged test file is judged by the needs the stage declares (a need its overlay cannot meet leaves the file not verified) and never by the live table; a policy of the checkout that is unreadable or violates its schema is refused with the first problem named.
 * @see ./🧬️schema/🔣️.json */
export function readCheckoutTestFilePolicyV1(root:string):TestFilePolicyV1{
 const read=(file:string):unknown=>{
  try{return JSON.parse(readFileSync(resolve(root,file),"utf8"));}
  catch(error){
   if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;
   throw refuseTestFileV1("invalid","policy.invalid",{file,reason:String(error instanceof Error?error.message:error).split("\n",1)[0]!.slice(0,toolPolicy.limits.errorCharacters)});
  }
 },rules=read(TEST_FILE_TOOL_FILES_V1.policy);
 if(rules===undefined)return toolPolicy;
 const [problem]=validateJsonSchemaSubset({$ref:"#/definitions/Policy"},rules,(read(TEST_FILE_TOOL_FILES_V1.schema)??schema) as never);
 if(problem!==undefined)throw refuseTestFileV1("invalid","policy.invalid",{file:TEST_FILE_TOOL_FILES_V1.policy,reason:String(typeof problem==="string"?problem:(problem as {message?:string}).message??JSON.stringify(problem)).slice(0,toolPolicy.limits.errorCharacters)});
 return rules as TestFilePolicyV1;
}

/** 🚩️ The option names the parser accepts, so the operations catalogue can be checked against it. */
export function testFileOptionNamesV1():{valued:readonly string[];plain:readonly string[]}{return {valued:valuedOptions,plain:[...plainOptions,schema.definitions.Subtree.const.option]};}

/** 🧷️ Reads `test-file [options] [--] <path>...` (with `--affected` the paths are changed files, not tests); unknown, repeated and unvalued options are refused in both languages, every argument after `--` is a path. */
export function testFileArgumentsV1(args:readonly string[],rules:TestFilePolicyV1=toolPolicy):TestFileOptionsV1{
 const seen=new Set<string>(),flags=new Set<string>(),files:string[]=[];
 let language:string|undefined,level:string|undefined,tail=false;
 for(let index=0;index<args.length;index++){
  const argument=args[index]!;
  if(tail||!argument.startsWith("-")||argument==="-"){files.push(argument);continue;}
  if(argument==="--"){tail=true;continue;}
  const cut=argument.indexOf("="),name=cut<0?argument:argument.slice(0,cut);
  if(cut<0&&name===schema.definitions.Subtree.const.option)throw refuseTestFileV1("usage","subtree.unavailable");
  if(!(valuedOptions as readonly string[]).includes(name)&&!(plainOptions as readonly string[]).includes(name))throw refuseTestFileV1("usage","option.unknown",{option:argument});
  if(seen.has(name))throw refuseTestFileV1("usage","option.repeated",{option:name});
  seen.add(name);
  if((valuedOptions as readonly string[]).includes(name)){const value=cut<0?args[++index]:argument.slice(cut+1);if(!value||value.startsWith("--"))throw refuseTestFileV1("usage","option.value",{option:name});if(name==="--level")level=value;else language=value;}
  else if(cut<0)flags.add(name);
  else throw refuseTestFileV1("usage","option.unknown",{option:argument});
 }
 if(language!==undefined&&language!=="en"&&language!=="de")throw refuseTestFileV1("usage","language.unknown",{value:language});
 if(level!==undefined&&level!=="quick"&&level!=="long")throw refuseTestFileV1("usage","level.unknown",{value:level});
 if(!files.length)throw refuseTestFileV1("usage","usage");
 if(files.length>rules.limits.maximumFiles)throw refuseTestFileV1("usage","files.too-many",{maximum:rules.limits.maximumFiles,count:files.length});
 return Object.freeze({files:Object.freeze([...new Set(files)]),json:flags.has("--json"),bail:flags.has("--bail"),dryRun:flags.has("--dry-run"),affected:flags.has("--affected"),...(flags.has("--remote-only")?{remoteOnly:true as const}:{}),...(level===undefined?{}:{level:level as TestFileLevelV1}),language:language as TestFileLanguageV1|undefined});
}

/** 🥒️ Maps an authored feature or a contributing adapter to the exact case its owner executes. */
export function testFileCaseV1(root:string,file:string,rules:TestFilePolicyV1=toolPolicy){
 const directory=unix.dirname(file),collection=unix.dirname(directory);
 if(unix.basename(collection)!==rules.affected.testDirectory||!existsSync(resolve(root,TAXONOMY_REL_PATH)))return;
 const vocabulary=testTaxonomy(root),feature=testFeatureFilename(vocabulary);
 if(!existsSync(resolve(root,directory,feature)))return;
 const entry=discoverExactTestCase(root,unix.dirname(collection),unix.basename(directory));
 return entry&&(entry.featurePath===file||Object.values(entry.adapters).includes(file))?entry:undefined;
}

/** 🧭️ The root the arguments resolve against: the source snapshot the run stands in (`SEMIO_WORKSPACE_ROOT`, an existing absolute directory) when the run was handed the live checkout as its root, else the root itself. */
export function testFileResolutionRootV1(root:string,environment:Readonly<Record<string,string|undefined>>,live:string|undefined):string{
 const snapshot=environment.SEMIO_WORKSPACE_ROOT;
 return live!==undefined&&snapshot!==undefined&&isAbsolute(snapshot)&&existsSync(snapshot)&&statSync(snapshot).isDirectory()?snapshot:root;
}

/** 📍️ Resolves each argument to a checkout-relative POSIX path: an absolute path as is, a relative one against the directory the caller stands in when it exists there, else against the checkout; the file must exist, be a regular test source and lie inside the checkout once links are resolved; on a source snapshot the live checkout counts as the checkout too, because the heavy members (the plugins) are linked from it, not copied. */
export function resolveTestFilesV1(root:string,directory:string,files:readonly string[],rules:TestFilePolicyV1=toolPolicy,live?:string):readonly string[]{
 const bases=[realpathSync(root),...live!==undefined&&existsSync(live)?[realpathSync(live)]:[]],found:string[]=[];
 for(const file of files){
  const candidate=isAbsolute(file)?file:existsSync(resolve(directory,file))?resolve(directory,file):resolve(root,file);
  if(!existsSync(candidate))throw refuseTestFileV1("missing","file.missing",{file});
  const real=realpathSync(candidate),inside=bases.map(from=>relative(from,real)).find(path=>path!==""&&path!==".."&&!path.startsWith(".."+sep)&&!isAbsolute(path))??"";
  if(inside==="")throw refuseTestFileV1("invalid","file.outside",{file});
  if(!statSync(real).isFile())throw refuseTestFileV1("invalid","file.not-file",{file});
  const accepted=[...new Set([...rules.extensions,...rules.oracle.extensions,...rules.runners.flatMap(runner=>runner.extensions)])];
  const posix=inside.split(sep).join("/"),selected=testFileCaseV1(root,posix,rules)?.featurePath??posix;
  if(!accepted.some(extension=>selected.endsWith(extension)))throw refuseTestFileV1("invalid","file.not-test",{file,extensions:accepted.join(", ")});
  if(!found.includes(selected))found.push(selected);
 }
 return Object.freeze(found);
}

/** 📚️ Reads every suite table the policy routes through, by table identifier. */
export function readTestFileTablesV1(root:string,rules:TestFilePolicyV1=toolPolicy):ReadonlyMap<string,ProcessTestTableV1>{
 const tables=new Map<string,ProcessTestTableV1>();
 for(const row of rules.tables)try{tables.set(row.id,readProcessTestTableV1(JSON.parse(readFileSync(resolve(root,row.table),"utf8"))));}catch(error){throw refuseTestFileV1("invalid","table.invalid",{table:row.table,reason:String(error instanceof Error?error.message:error).split("\n",1)[0]!.slice(0,rules.limits.errorCharacters)});}
 return tables;
}

/** 🐍️ Tells whether a source asks for the managed Python interpreter, by the names its text carries. */
export function testFileWantsPythonV1(text:string,rules:TestFilePolicyV1=toolPolicy):boolean{return rules.pythonHints.some(hint=>text.includes(hint));}

/** 🔮️ Tells whether a file is a Python third-party oracle, by its extension. */
export function testFileIsOracleV1(file:string,rules:TestFilePolicyV1=toolPolicy):boolean{return rules.oracle.extensions.some(extension=>file.endsWith(extension));}

/** 🪢️ Finds the oracle a Python file runs as: itself when it has an entry point (`__main__`), else the nearest oracle with one in a directory above it (a module the oracle imports is checked by running that oracle); a module with no oracle above it is refused. */
export function testFileOracleOwnerV1(file:string,read:(file:string)=>string|null,rules:TestFilePolicyV1=toolPolicy):string{
 const entry=(path:string)=>read(path)?.includes("__main__")===true;
 if(entry(file))return file;
 for(let directory=unix.dirname(unix.dirname(file));;directory=unix.dirname(directory)){
  const candidate=unix.join(directory,unix.basename(file));
  if(entry(candidate))return candidate;
  if(directory==="."||directory==="/")throw refuseTestFileV1("invalid","oracle.orphan",{file});
 }
}

/** 🏺️ Reads the arguments an oracle runs with from the usage its own text declares (`<script> check <path to 🧫️fixtures/...>`): the declared fixtures path is looked up from the oracle's directory upwards to the checkout and passed after the check command; an oracle that declares no check usage runs bare, its exit code being the verdict. A declared path that exists nowhere above the oracle is refused.
 * @see ./🧬️schema/🔣️.json */
export function testFileOracleArgumentsV1(root:string,file:string,text:string,rules:TestFilePolicyV1=toolPolicy,exists:(path:string)=>boolean=existsSync):readonly string[]{
 const declared=new RegExp("🐍️\\.py "+rules.oracle.command+" "+rules.oracle.usage,"u").exec(text)?.[1];
 if(declared===undefined)return Object.freeze([]);
 const base=resolve(root);
 for(let directory=dirname(resolve(root,file));;directory=dirname(directory)){
  const candidate=resolve(directory,...declared.split("/"));
  if(exists(candidate))return Object.freeze([rules.oracle.command,candidate]);
  if(directory===base||dirname(directory)===directory)throw refuseTestFileV1("invalid","oracle.fixtures-missing",{file,fixtures:declared});
 }
}

/** 🧬️ Tells whether a source is an in-source Vitest suite: its code (comments and strings removed) reads `import.meta.vitest`, so only a Vitest config that lists the file in `includeSource` can run it. */
export function testFileInSourceV1(source:string):boolean{return /\bimport\.meta\.vitest\b/u.test(testFileCodeV1(source));}

/** 🧭️ The outcome of routing a batch file by file: the routes of the files that route and the refusal of each file that does not, so one file never hides the routes of the others (a case or oracle route shared by several files appears once). */
export type TestFileRoutedV1=Readonly<{routes:readonly TestFileRouteV1[];refusals:readonly Readonly<{file:string;error:RepoErrorV1}>[]}>;

/** 🛤️ Routes every file on its own through `routeTestFilesV1` and collects the refusal of each file that cannot be routed instead of failing the batch; the routes keep the order of the files and carry no duplicate. */
export function routeTestFilesEachV1(root:string,files:readonly string[],tables:ReadonlyMap<string,ProcessTestTableV1>,rules:TestFilePolicyV1=toolPolicy,platform:string=process.platform,read?:(file:string)=>string,vitest:ReadonlyMap<string,TestFileVitestOwnerV1>=new Map()):TestFileRoutedV1{
 const routes:TestFileRouteV1[]=[],refusals:{file:string;error:RepoErrorV1}[]=[],seen=new Set<string>();
 for(const file of files)try{
  for(const route of routeTestFilesV1(root,[file],tables,rules,platform,read,vitest)){
   const key=[route.file,route.mode,route.table,route.suite].join("\0");
   if(!seen.has(key)){seen.add(key);routes.push(route);}
  }
 }catch(error){
  if(!isRepoErrorV1(error))throw error;
  refusals.push({file,error});
 }
 return Object.freeze({routes:Object.freeze(routes),refusals:Object.freeze(refusals)});
}

/** 🗂️ Whether routing assigns this file to a declared suite, before discovering Vitest owners. */
export function testFileSuiteMembershipV1(file:string,tables:ReadonlyMap<string,ProcessTestTableV1>,rules:TestFilePolicyV1=toolPolicy):boolean{
 if(testFileIsOracleV1(file,rules))return false;
 const owner=rules.tables.find(row=>file.startsWith(row.root+"/")),table=owner===undefined?undefined:tables.get(owner.id);
 if(owner===undefined||table===undefined)return false;
 const module=file.slice(owner.root.length+1);
 return !table.helpers.includes(module)&&table.suites.some(suite=>expandProcessTestSuiteV1(suite,[module],table).includes(module));
}

/** 🦀️ Whether the extension of `file` belongs to a native runner (Cargo, Go): such a file is never a Bun suite module, whichever test table tree holds it. */
export function testFileNativeExtensionV1(file:string,rules:Pick<TestFilePolicyV1,"runners">):boolean{return rules.runners.some(runner=>(runner.id==="cargo-test"||runner.id==="go-test")&&runner.extensions.some(extension=>file.endsWith(extension)));}

/** 🧩️ The crates whose sources include `file` through `#[path = "…"]` (their nearest manifest names the crate), found with `git grep` on the last two path segments; empty when the checkout is no git work tree or nothing includes it. @see https://git-scm.com/docs/git-grep */
export function testFileIncludingCratesV1(root:string,file:string):readonly string[]{
 const base=process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT??root,read=(path:string):string|null=>{try{return readFileSync(resolve(base,path),"utf8");}catch{return null;}};
 const tail=file.split("/").slice(-2).join("/"),found=spawnSync("git",["-C",base,"grep","-l","-F","-e",tail,"--","*.rs"],{encoding:"utf8",env:gitQuietEnvironmentV1(process.env),timeout:30000});
 if(found.status!==0||typeof found.stdout!=="string")return [];
 const crates=new Set<string>();
 for(const includer of found.stdout.split("\n").filter(line=>line!==""&&line!==file)){
  for(let directory=unix.dirname(includer);;directory=unix.dirname(directory)){
   const text=read(unix.join(directory,"Cargo.toml")),name=text===null?null:/^\s*name\s*=\s*"([^"]+)"/mu.exec(text.slice(Math.max(0,text.indexOf("[package]"))))?.[1];
   if(name){crates.add(name);break;}
   if(directory==="."||directory==="/")break;
  }
 }
 return [...crates].sort();
}

/** 🦀️ `testFileCargoSelectionV1`, but a Rust file no crate directory owns that other crates include as a `#[path]` module is refused (exit 2) naming those crates, never run as anything else. */
export function testFileCargoOrIncludedV1(root:string,file:string,read:(path:string)=>string|null,rules:Pick<TestFilePolicyV1,"native">,siblings?:(manifest:string,domain:string,file:string)=>readonly string[]):TestFileCargoSelectionV1{
 try{return testFileCargoSelectionV1(file,read,rules,siblings);}
 catch(error){
  const key=isRepoErrorV1(error)?error.key:"";
  if(!key.endsWith("runner.cargo-manifest")&&!key.endsWith("runner.cargo-target"))throw error;
  const crates=testFileIncludingCratesV1(root,file);
  if(crates.length===0)throw error;
  throw refuseTestFileV1("invalid","runner.cargo-included",{file,crates:crates.join(", ")});
 }
}

/** 🧭️ Routes each file to the suite that owns it in the table whose root holds it, exactly as the suite runner's own routing does (explicit file first, else the deepest tree, name-filtered suites besides); a declared helper (child program) is refused as no test; a file no suite owns but a Vitest config its project declares includes runs through that config and its environment (`vitest` holds those owners, read by `readTestFileVitestOwnersV1`); any other file runs the plain route. A suite declared for other hosts is routed and reported as not running here. */
export function routeTestFilesV1(root:string,files:readonly string[],tables:ReadonlyMap<string,ProcessTestTableV1>,rules:TestFilePolicyV1=toolPolicy,platform:string=process.platform,read:(file:string)=>string=file=>readFileSync(resolve(root,file),"utf8"),vitest:ReadonlyMap<string,TestFileVitestOwnerV1>=new Map()):readonly TestFileRouteV1[]{
 const routes:TestFileRouteV1[]=[],source=(path:string):string|null=>{try{return read(relative(root,path).split(sep).join("/"));}catch{return null;}};
 const cargoDomains=new Map<string,TestFileCargoIndexV1>(),siblings=(manifest:string,domain:string,file:string):readonly string[]=>{
  if(!existsSync(resolve(root,manifest)))return [];
  const{cargoWorkspaceForManifest,cargoWorkspaceMembers}=createRequire(import.meta.url)("../../🗂️workspaces/🦀️cargo/🟦️.ts") as typeof import("../../🗂️workspaces/🦀️cargo/🟦️.ts"),owner=cargoWorkspaceForManifest(root,manifest),key=owner.manifest+"\0"+domain;
  let index=cargoDomains.get(key);
  if(index===undefined){index=testFileCargoTargetManifestsV1(cargoWorkspaceMembers(root,owner,undefined,domain).map(row=>row.manifest),path=>{try{return read(path);}catch{return null;}});cargoDomains.set(key,index);}
  return [...new Set([...(index.certain.get(file)??[]),...(index.uncertain.get(file)??[])])];
 };
 for(const file of files){
  const entry=testFileCaseV1(root,file,rules);
  if(entry){
   if(!routes.some(route=>route.file===entry.featurePath)){
    const project=testOwnerProjectName(entry.owner),args=["./"+TEST_DOMAIN_REL_PATH+"/📜️script.ts","cases",entry.owner,"quick","--case",entry.case];
    routes.push({file:entry.featurePath,mode:"case",runner:"repo-case",environment:"native",table:null,suite:"repo-case",owner:entry.owner,typecheck:"none",budgetMs:rules.native.budgetMs,preparationMs:rules.native.cargo.maximumFundedMs,python:false,launcher:null,runsOnHost:true,caseTarget:{project,arguments:args}});
   }
   continue;
  }
  if(testFileIsOracleV1(file,rules)){
   const owned=testFileOracleOwnerV1(file,path=>{try{return read(path);}catch{return null;}},rules);
   if(!routes.some(route=>route.file===owned))routes.push(Object.freeze({file:owned,mode:"oracle",runner:rules.oracle.runner,environment:rules.runners.find(runner=>runner.id===rules.oracle.runner)!.environments[0]!,table:null,suite:rules.oracle.id,owner:rules.oracle.owner,typecheck:"none",budgetMs:rules.oracle.budgetMs,python:true,launcher:null,runsOnHost:true}));
   continue;
  }
  const owner=rules.tables.find(row=>file.startsWith(row.root+"/")),table=owner===undefined?undefined:tables.get(owner.id),module=owner===undefined?"":file.slice(owner.root.length+1);
  if(owner!==undefined&&table?.helpers.includes(module))throw refuseTestFileV1("invalid","file.helper",{file,table:owner.id});
  const suites:readonly ProcessTestSuiteV1[]=table===undefined||testFileNativeExtensionV1(file,rules)?[]:table.suites.filter(suite=>expandProcessTestSuiteV1(suite,[module],table).includes(module));
  const configured=vitest.get(file),text=(()=>{try{return read(file);}catch{return "";}})();
  if(!suites.length){
   const facts=testFileFactsV1(text,configured===undefined?"nobody":"config",configured?.environment,rules);
   if(configured===undefined&&facts.imported==="none"&&testFileInSourceV1(text))throw refuseTestFileV1("invalid","runner.in-source-unowned",{file});
   const declared=testFileDeclaredOrRefuseV1(file,facts,rules);
   const base={file,runner:declared.runner,environment:declared.environment,table:null,owner:declared.runner==="vitest"?rules.vitest.owner:rules.plain.owner,typecheck:"none" as const,launcher:null,runsOnHost:true};
   if(declared.runner==="vitest"){
    if(configured!==undefined)routes.push(Object.freeze({...base,mode:"vitest",suite:rules.vitest.id,budgetMs:rules.vitest.budgetMs,python:false,vitestRoot:configured.root,vitestConfig:configured.config}));
    else if(declared.environment==="node")routes.push(Object.freeze({...base,owner:rules.plain.owner,mode:"plain",suite:rules.plain.id,budgetMs:rules.plain.budgetMs,python:testFileWantsPythonV1(text,rules)}));
    else throw refuseTestFileV1("invalid","runner.vitest-unowned",{file,declaration:declared.declaration});
   }
   else if(declared.runner==="cargo-test"||declared.runner==="go-test"){
    if(declared.runner==="cargo-test"&&rules.native.cargo.uncompiled.includes(file))throw refuseTestFileV1("invalid","runner.cargo-uncompiled",{file});
    const selection=declared.runner==="cargo-test"?testFileCargoOrIncludedV1(root,file,path=>{try{return read(path);}catch{return null;}},rules,siblings):testFileGoSelectionV1(file,path=>{try{return read(path);}catch{return null;}},rules);
    routes.push(Object.freeze({...base,mode:declared.runner==="cargo-test"?"cargo":"go",suite:declared.runner,budgetMs:rules.native.budgetMs,...(declared.runner==="cargo-test"?{preparationMs:rules.native.cargo.maximumFundedMs}:{}),python:false,selection}));
   }
   else routes.push(Object.freeze({...base,mode:"plain",suite:rules.plain.id,budgetMs:rules.plain.budgetMs,python:testFileWantsPythonV1(text,rules)}));
   continue;
  }
  const held=owner!,declared=testFileDeclaredOrRefuseV1(file,testFileFactsV1(text,"table",undefined,rules),rules);
  for(const suite of suites)routes.push(Object.freeze({file,mode:"suite",runner:declared.runner,environment:declared.environment,table:held.id,suite:suite.id,owner:held.owner,typecheck:suite.typecheck,budgetMs:suite.budgetMs,...suite.preparationMs===undefined?{}:{preparationMs:suite.preparationMs},python:processTestSuiteToolsV1(suite,resolve(root,held.root),[module],source).includes("python"),launcher:suite.fileLaunchers?.[module]??null,runsOnHost:suite.platforms===undefined||(suite.platforms as readonly string[]).includes(platform)}));
 }
 return Object.freeze(routes);
}

/** 🪪️ The build selection a suite's files are born under: the neutral `run` of the contract target `test-<suite>` its table's project declares, the one and only selection the suite runner's own target issues, so a file holds the same declared launches under `repo test-file` as under its suite.
 * @see ./🏃️run/🟦️.ts */
export function testFileEnvelopeArgumentsV1(project:string,suite:string):readonly string[]{return Object.freeze(["run",project+":test-"+suite]);}

/** ✂️ Narrows a suite row to one module the way the runner of its own suite would run it alone: the suite's other fields (capabilities, declared nested `launches`, scratch, budget) stay exactly as declared, only the files and the typecheck sources shrink to the module, so a file holds the same grants under `repo test-file` as under its suite.
 * @see ./🏃️run/🟦️.ts */
export function testFileNarrowedSuiteV1(declared:ProcessTestSuiteV1,module:string):ProcessTestSuiteV1{
 const {trees:_trees,files:_files,typecheckFiles:_typecheckFiles,...rest}=declared;
 return Object.freeze({...rest,files:Object.freeze([module]),...(rest.typecheck==="none"?{}:{typecheckFiles:Object.freeze([module])})}) as ProcessTestSuiteV1;
}

/** 🧰️ The declared needs of one test file (root-relative path): its own entry of the needs table united with the needs of its declaration row and its runner, and, when its `source` text is given, the managed tools every matching `needs.sources` pattern names (a file that launches Chromium needs the pinned browser); `undefined` when it declares none.
 * @see ./🧬️schema/🔣️.json */
export function testFileNeedV1(file:string,rules:TestFilePolicyV1=toolPolicy,source?:string,bound:readonly string[]=[]):TestFileNeedV1|undefined{
 const own=(rules.needs.files as readonly TestFileNeedV1[]).find(row=>row.file===file),declared=testFileDeclaredByPathV1(file,rules)?.needs,sourced=source===undefined?[]:rules.needs.sources.filter(row=>new RegExp(row.pattern,"u").test(source)).flatMap(row=>row.managed),union=(key:"managed"|"system"|"conditions")=>[...new Set([...(own?.[key]??[]),...(declared?.[key]??[]),...(key==="managed"?[...sourced,...bound]:[])])],managed=union("managed"),system=union("system"),conditions=union("conditions");
 return own===undefined&&managed.length+system.length+conditions.length===0?undefined:Object.freeze({file,...managed.length?{managed}:{},...system.length?{system}:{},...conditions.length?{conditions}:{}});
}

/** 🧮️ Counts the rows of a run by status. */
export function testFileCountsV1(rows:readonly TestFileRowV1[]):TestFileResultV1["counts"]{
 const count=(status:TestFileRowV1["status"])=>rows.filter(row=>row.status===status).length;
 return Object.freeze({passed:count("passed"),failed:count("failed"),skipped:count("skipped"),notRun:count("not-run")});
}

/** 🏁️ Assembles the result of a run: it is incomplete when capacity or an unmet requirement prevented verification. */
export function testFileResultV1(rows:readonly TestFileRowV1[],seconds:number,bail:boolean):TestFileResultV1{
 const counts=testFileCountsV1(rows),incomplete=rows.some(row=>row.notRun!==undefined||(row.unverified?.length??0)>0);
 return Object.freeze({version:1,status:counts.failed>0?"failed":incomplete?"incomplete":"passed",seconds,bail,counts,files:Object.freeze(rows.map(testFileRowFailuresV1))});
}

/** 🩻️ A failed row that kept its output tail also names its failing tests, so the verdict never says only how many failed. */
function testFileRowFailuresV1(row:TestFileRowV1):TestFileRowV1{
 if(row.status!=="failed"||row.failures!==undefined||row.tail===undefined)return row;
 const found=testFileFailuresV1(row.mode,row.tail);
 return found===undefined?row:{...row,failures:found.failures,...found.omitted>0?{failuresOmitted:found.omitted}:{}};
}

/** 🚫️ Counts the requested files a run refused as not run and keeps a result with a refusal from reading as a pass: a refused file is never a passed one, whatever else ran. */
export function testFileRefusedV1(result:TestFileResultV1,refused:number):TestFileResultV1{
 return refused===0?result:Object.freeze({...result,status:result.status==="passed"?"failed":result.status,counts:Object.freeze({...result.counts,notRun:result.counts.notRun+refused})});
}

/** 🎚️ The level a run takes its cases at: the `--level` flag, else a valid `SEMIO_TEST_LEVEL`, else quick. */
export function testFileLevelV1(options:Pick<TestFileOptionsV1,"level">,environment:Readonly<Record<string,string|undefined>>):TestFileLevelV1{
 const asked=environment.SEMIO_TEST_LEVEL;
 return options.level??(asked==="quick"||asked==="long"?asked:"quick");
}

/** 🎯️ The arguments of a case target with the level word (the fourth) replaced by the level of the run. */
export function testFileCaseArgumentsV1(target:readonly string[],level:TestFileLevelV1):readonly string[]{return target.map((word,at)=>at===3?level:word);}

/** 🎯️ The routes with the level of the run written into every case target, so a plan shows the level the run will take. */
export function testFileRoutesAtLevelV1(routes:readonly TestFileRouteV1[],level:TestFileLevelV1):readonly TestFileRouteV1[]{
 return routes.map(route=>route.caseTarget===undefined?route:{...route,caseTarget:{...route.caseTarget,arguments:testFileCaseArgumentsV1(route.caseTarget.arguments,level)}});
}

/** 🧾️ Reads scenario totals from the terminal report of one case at the level it ran at. */
export function testFileCaseCountsV1(line:string):Readonly<{pass:number;fail:number}>|undefined{
 const match=/^\[test\] level=(?:quick|long) cases=1 executed=(\d+) passed=(\d+) failed=(\d+) errored=(\d+) parity=(\d+)\/(\d+)(?: not-exercised=\d+)?(?: oracle-unavailable=\d+)?$/u.exec(line);
 if(!match)return;
 const [executed,pass,failed,errored,equal,pairs]=match.slice(1).map(Number) as [number,number,number,number,number,number];
 if(![executed,pass,failed,errored,equal,pairs].every(Number.isSafeInteger)||pass+failed+errored!==executed||equal>pairs)return;
 return {pass,fail:failed+errored};
}

/** 🔢️ Reads the pass and fail counts of the last summary bun prints (`N pass`, `N fail`), so a test that runs bun itself does not add its nested summaries to its own. */
export function testFileBunCountsV1(output:string):Readonly<{pass:number;fail:number}>|undefined{
 const last=(label:string)=>{const found=[...output.matchAll(new RegExp("^\\s*(\\d+) "+label+"\\s*$","gmu"))];return found.length?Number(found[found.length-1]![1]):undefined;},pass=last("pass"),fail=last("fail");
 return pass===undefined&&fail===undefined?undefined:Object.freeze({pass:pass??0,fail:fail??0});
}

/** 🎰️ Reads the test counts of the last `Tests` line Vitest prints (`Tests  1 failed | 54 passed | 2 skipped (57)`), so a Vitest route reports its pass and fail counts like a bun route does; ANSI colours are ignored. */
export function testFileVitestCountsV1(output:string):Readonly<{pass:number;fail:number}>|undefined{
 const lines=[...output.replace(/\u001b\[[0-9;]*m/gu,"").matchAll(/^\s*Tests\s+(.+?)\s*\(\d+\)\s*$/gmu)];
 if(!lines.length)return;
 const part=(label:string)=>{const found=new RegExp("(\\d+) "+label+"\\b","u").exec(lines[lines.length-1]![1]!);return found?Number(found[1]):0;};
 return Object.freeze({pass:part("passed"),fail:part("failed")});
}

/** 🧪️ Tells whether a file's source registers tests of a runner (`bun:test`, `vitest`, `node:test` imports or a `test`, `it` or `describe` call), so a run that executed none of them is silent about a suite rather than a helper without tests. */
export function testFileDeclaresTestsV1(source:string):boolean{
 return /^\s*import\b[^;\n]*\bfrom\s*["'](?:bun:test|vitest|node:test)["']/mu.test(source)||/^\s*(?:describe|test|it)(?:\.[a-z]+)?\s*\(/mu.test(source);
}

/** 🚫️ Tells whether a finished run must not count as a pass: Cargo reported no executed tests, or bun printed `0 pass` and `0 fail` for a file whose source declares tests. A Vitest route reports its own counts and never reaches this check. */
export function testFileRanNothingV1(mode:string,counts:Readonly<{pass:number;fail:number}>|undefined,source:string):boolean{
 return mode!=="vitest"&&counts!==undefined&&counts.pass+counts.fail===0&&(mode==="cargo"||testFileDeclaresTestsV1(source));
}

/** ✂️ Keeps the last characters of an output, cut at a line start. */
export function testFileTailV1(output:string,characters:number):string{
 if(output.length<=characters)return output;
 const cut=output.slice(output.length-characters),line=cut.indexOf("\n");
 return line<0?cut:cut.slice(line+1);
}

/** 🛂️ Validates a plan or a result against its closed schema; the problems are returned, never thrown. */
export function validateTestFileDocumentV1(definition:"Plan"|"Result"|"Policy",value:unknown):readonly string[]{
 const problems=validateJsonSchemaSubset({$ref:`#/definitions/${definition}`},value,schema as never).map(error=>String(typeof error==="string"?error:(error as {message?:string}).message??JSON.stringify(error)));
 if(problems.length||definition!=="Result")return problems;
 for(const row of (value as TestFileResultV1).files){
  if((row.nativeEvidence!==undefined||row.provisionalCargoReceipt!==undefined)&&(row.mode!=="cargo"||row.status!=="passed"||row.ranOn!==undefined||row.shared===true||row.unverified!==undefined||row.notRun!==undefined||!Number.isSafeInteger(row.pass)||row.pass!<=0||row.fail!==0))problems.push("Native evidence requires a successful local Cargo test with nonzero passes and no failures");
  const receipt=row.provisionalCargoReceipt;if(receipt&&receipt.name!=="cargo-provisional-"+receipt.token+"-"+receipt.sha256.slice(0,12)+".json")problems.push("Provisional Cargo receipt name does not match its token and digest");
 }
 return problems;
}

/** 📃️ Renders a plan, one line per route. */
export function renderTestFilePlanV1(plan:TestFilePlanV1,language:TestFileLanguageV1):string{
 return plan.files.map(route=>testFileTextV1(language,"plan.row",{file:route.file,mode:route.mode,suite:route.mode==="suite"?route.table+":"+route.suite:route.suite,typecheck:route.typecheck,seconds:Math.round((route.budgetMs+(route.preparationMs??0))/1000),extras:(route.python?testFileTextV1(language,"plan.extra-python"):"")+(route.caseTarget?testFileTextV1(language,"plan.extra-level",{level:route.caseTarget.arguments[3]!}):"")+(route.vitestConfig?testFileTextV1(language,"plan.extra-vitest",{config:route.vitestRoot+"/"+route.vitestConfig}):"")+(route.launcher?testFileTextV1(language,"plan.extra-launcher",{launcher:route.launcher}):"")+(route.selection?testFileTextV1(language,"plan.extra-selection",{command:route.selection.program+" "+route.selection.arguments.join(" ")}):"")+(route.runsOnHost?"":testFileTextV1(language,"plan.extra-skipped"))})).join("\n");
}

/** 🗣️ Names the needs no machine met, in the chosen language. */
export function testFileUnmetTextV1(language:TestFileLanguageV1,unmet:readonly TestFileUnmetV1[]):string{
 return unmet.map(row=>testFileTextV1(language,row.kind==="managed"?"needs.managed":row.kind==="system"?"needs.system":"needs.condition",{id:row.id})).join(", ");
}

/** 🔚️ How a test program without a result ended, in words. */
export function testFileProgramEndTextV1(language:TestFileLanguageV1,fault:TestFileProgramFaultV1|undefined):string{
 return fault?.signal?testFileTextV1(language,"end.signal",{signal:fault.signal}):fault?.exitCode===undefined||fault.exitCode===null?testFileTextV1(language,"end.unstarted"):testFileTextV1(language,"end.exit",{code:fault.exitCode});
}

/** 🖨️ Renders a result: one line per file, for several files a final table of verdict, worker, seconds and file, and the totals. */
export function renderTestFileResultV1(result:TestFileResultV1,language:TestFileLanguageV1):string{
 const lines=result.files.map(row=>{
  const scheduled=row.schedulerWaitedMs===undefined||row.schedulerWaitedMs<1000?"":testFileTextV1(language,"row.scheduler-waited",{seconds:Math.round(row.schedulerWaitedMs/1000)}),shared=row.shared?testFileTextV1(language,"row.shared"):"",used=row.runningMs===undefined||row.budgetMs===undefined?"":testFileTextV1(language,"row.budget",{running:Math.round(row.runningMs/100)/10,budget:Math.round(row.budgetMs/100)/10}),waited=row.waitedMs===undefined||row.waitedMs<1000?"":testFileTextV1(language,"row.waited",{seconds:Math.round(row.waitedMs/1000)});
  const counts=(row.pass===undefined?"":testFileTextV1(language,"row.counts",{pass:row.pass,fail:row.fail??0}))+used+waited+scheduled+shared+(row.ranOn===undefined?"":testFileTextV1(language,"row.ran-on",{origin:row.ranOn}))+(row.ranHere===undefined?"":testFileTextV1(language,"row.ran-here",{reason:row.ranHere})),ran={file:row.file,suite:row.suite,seconds:row.seconds,counts},idle={file:row.file,suite:row.suite};
  if(row.notRun==="fault")return testFileTextV1(language,"row.not-run-fault",{file:row.file,suite:row.suite,end:testFileProgramEndTextV1(language,row.fault)})+(row.error?"\n"+testFileTextV1(language,"row.error",{error:row.error}):"");
  if(row.notRun==="banned")return testFileTextV1(language,"row.not-run-banned",{file:row.file,suite:row.suite})+(row.error?"\n"+row.error:"");
  if(row.notRun==="capacity")return testFileTextV1(language,"row.not-run-capacity",{file:row.file,suite:row.suite,seconds:Math.round((row.waitedMs??0)/1000)})+scheduled+(row.error?"\n"+testFileTextV1(language,"row.error",{error:row.error}):"");
  if(row.unverified!==undefined)return testFileTextV1(language,"row.not-verified",{file:row.file,suite:row.suite,missing:testFileUnmetTextV1(language,row.unverified)});
  return row.status==="passed"?testFileTextV1(language,"row.passed",ran):row.status==="failed"?testFileTextV1(language,"row.failed",ran)+(row.error?"\n"+testFileTextV1(language,"row.error",{error:row.error}):"")+(row.failures??[]).map(failure=>"\n"+testFileTextV1(language,"row.failure",{name:failure.name,detail:failure.detail===""?"":": "+failure.detail})).join("")+(row.failuresOmitted===undefined?"":"\n"+testFileTextV1(language,"row.failures-more",{count:row.failuresOmitted})):testFileTextV1(language,row.status==="skipped"?"row.skipped":"row.not-run",idle);
 });
 if(result.files.length>1){
  const verdicts={passed:"table.verdict-passed",failed:"table.verdict-failed",skipped:"table.verdict-skipped","not-run":"table.verdict-not-run"} as const;
  lines.push(testFileTextV1(language,"table.header"));
  for(const row of result.files)lines.push(testFileTextV1(language,"table.row",{verdict:testFileTextV1(language,row.notRun==="banned"?"table.verdict-not-run-banned":row.notRun==="capacity"?"table.verdict-not-run-capacity":row.notRun==="fault"?"table.verdict-not-run-fault":verdicts[row.status]),worker:row.ranOn??testFileTextV1(language,"table.local"),seconds:row.seconds,file:row.file}));
 }
 lines.push(testFileTextV1(language,result.status==="passed"?"totals.passed":result.status==="incomplete"?"totals.incomplete":"totals.failed",{...result.counts,seconds:result.seconds}));
 return lines.join("\n");
}
