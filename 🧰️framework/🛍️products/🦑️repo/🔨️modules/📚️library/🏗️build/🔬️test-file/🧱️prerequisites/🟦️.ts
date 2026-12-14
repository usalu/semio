import {existsSync,readFileSync} from "node:fs";
import {posix as unix,resolve} from "node:path";
import {spawn} from "node:child_process";
import {bootstrapRepoCommandV1} from "../../📥️caller/🚪️command/🟦️.ts";
import {isRepoErrorV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {readCheckoutTestFilePolicyV1,resolveTestFilesV1,testFileResolutionRootV1,testFileArgumentsV1,type TestFilePolicyV1} from "../🟦️.ts";
import {testFileTextV1,type TestFileLanguageV1} from "../📖️texts/🟦️.ts";
import {testFileVitestDeclarationsV1,type VitestDeclarationCacheV1} from "../🧪️vitest/📍️declarations/🟦️.ts";
import snapshotPolicy from "../../📸️snapshot/🔣️.json" with {type:"json"};

/** ⛓️ The prerequisites of a test file: the project that owns it and the `project:target` tasks its `test` target declares in `dependsOn`, which the repo task graph must have materialized before the file is run.
 * @see ../../../../../../../📋️project/🔣️.json */
export type TestFilePrerequisiteV1=Readonly<{project:string;dependsOn:readonly string[]}>;

type ProjectTargetsV1={name?:unknown;targets?:Record<string,{dependsOn?:unknown}>};
type VitestRulesV1=Pick<TestFilePolicyV1,"vitest">;
type DependencyRulesV1=VitestRulesV1&Pick<TestFilePolicyV1,"prerequisites">;

/** 🔎️ Names the project that owns a test file: the nearest project that declares Vitest configs reachable from the location of the file (never a foreign project, which every file would otherwise reach), else the nearest ancestor holding a project file. A checkout-relative POSIX directory, or `undefined`. */
export function testFileOwningProjectV1(root:string,file:string,rules:VitestRulesV1,cache:VitestDeclarationCacheV1=new Map()):string|undefined{
 const local=testFileVitestDeclarationsV1(root,file,{vitest:{...rules.vitest,foreignProjects:[]}} as VitestRulesV1,cache)[0];
 if(local!==undefined)return local.project;
 for(let directory=unix.dirname(file);;directory=unix.dirname(directory)){
  if(existsSync(resolve(root,directory,rules.vitest.projectFile)))return directory;
  if(directory==="."||directory==="/")return undefined;
 }
}

/** 📖️ Reads the full `project:target` dependencies of the `test` target of one project: a bare target belongs to the project itself; a `^target` (targets of dependency projects), every non-string entry and every other test target (the policy `prerequisites.testTargetPattern`: a sibling test is a verdict, not an input) is left out. */
export function testFileDependenciesOfV1(root:string,project:string,rules:DependencyRulesV1):TestFilePrerequisiteV1|undefined{
 let declared:ProjectTargetsV1;
 try{declared=JSON.parse(readFileSync(resolve(root,project,rules.vitest.projectFile),"utf8"));}catch{return undefined;}
 const name=typeof declared.name==="string"?declared.name:undefined,entries=declared.targets?.test?.dependsOn;
 if(name===undefined||!Array.isArray(entries))return undefined;
 const sibling=new RegExp(rules.prerequisites.testTargetPattern,"u"),dependsOn=entries.flatMap((entry:unknown)=>{
  if(typeof entry!=="string"||entry===""||entry.startsWith("^"))return [];
  const task=entry.includes(":")?entry:name+":"+entry;
  return sibling.test(task.slice(task.lastIndexOf(":")+1))?[]:[task];
 });
 return dependsOn.length?{project:name,dependsOn:Object.freeze([...new Set(dependsOn)])}:undefined;
}

/** 🧮️ The prerequisites of a set of test files, one row per owning project, in the order the files first name them. */
export function testFilePrerequisitesV1(root:string,files:readonly string[],rules:DependencyRulesV1):readonly TestFilePrerequisiteV1[]{
 const cache:VitestDeclarationCacheV1=new Map(),seen=new Set<string>(),found:TestFilePrerequisiteV1[]=[];
 for(const file of files){
  const project=testFileOwningProjectV1(root,file,rules,cache);
  if(project===undefined||seen.has(project))continue;
  seen.add(project);
  const row=testFileDependenciesOfV1(root,project,rules);
  if(row!==undefined)found.push(row);
 }
 return Object.freeze(found);
}

/** 🏃️ How one prerequisite task is run: its `project:target`, the environment and the signal that cancels it; the exit code of the `repo run` that materialized it. */
export type TestFilePrerequisiteRunV1=(task:string,environment:NodeJS.ProcessEnv,signal:AbortSignal)=>Promise<number>;

/** 🚀️ Runs `repo run <task>` in the checkout through the front door, so the normal task graph, cache and capacity gate decide (a cache hit when the task is up to date); its output goes to the error stream, which keeps a `--json` verdict clean. A cancelled signal ends the child. */
export function runTestFilePrerequisiteV1(root:string):TestFilePrerequisiteRunV1{
 return (task,environment,signal)=>new Promise<number>(done=>{
  const [executable,argv,env]=bootstrapRepoCommandV1(root,["run",task],environment);
  const child=spawn(executable,argv,{cwd:root,env,stdio:["ignore",2,2],windowsHide:true}),stop=()=>{child.kill("SIGTERM");};
  if(signal.aborted)stop();else signal.addEventListener("abort",stop,{once:true});
  child.on("error",()=>done(127));
  child.on("close",(status,reason)=>{signal.removeEventListener("abort",stop);done(status??(reason==="SIGINT"?130:143));});
 });
}

/** ✅️ Materializes the prerequisites one task at a time with a progress line each (in every requested language): `undefined` when all are met, else the exit code to end with (130 when cancelled, otherwise the code of the failed task, never 0).
 * @see ../📖️texts/🔣️.json */
export async function ensureTestFilePrerequisitesV1(rows:readonly TestFilePrerequisiteV1[],run:TestFilePrerequisiteRunV1,environment:NodeJS.ProcessEnv,signal:AbortSignal,languages:readonly TestFileLanguageV1[],notice:(line:string)=>void):Promise<number|undefined>{
 const tasks=[...new Set(rows.flatMap(row=>row.dependsOn))];
 const say=(key:"prerequisite.start"|"prerequisite.met"|"prerequisite.failed",values:Record<string,string|number>)=>{for(const language of languages)notice(testFileTextV1(language,key,values));};
 for(const [at,task] of tasks.entries()){
  if(signal.aborted)return 130;
  say("prerequisite.start",{task,index:at+1,count:tasks.length});
  const code=await run(task,environment,signal);
  if(signal.aborted)return 130;
  if(code!==0){say("prerequisite.failed",{task,code});return code;}
  say("prerequisite.met",{task,index:at+1,count:tasks.length});
 }
 return undefined;
}

/** 🚪️ The front-door step of `repo test-file`: resolves the files of the command line, finds the owning test targets and materializes their `dependsOn` through the task graph before the caller captures its snapshot, so the snapshot already holds the generated inputs and no nested `repo run` is needed inside a held lane. A dry run, `--affected` and a remote-only run run nothing here and need nothing; a command line that does not resolve is left to the command itself, which reports it. */
export async function ensureTestFileCommandPrerequisitesV1(root:string,typed:readonly string[],environment:NodeJS.ProcessEnv,signal:AbortSignal,languages:readonly TestFileLanguageV1[],notice:(line:string)=>void,run:TestFilePrerequisiteRunV1=runTestFilePrerequisiteV1(root),directory:string=process.cwd()):Promise<number|undefined>{
 let rows:readonly TestFilePrerequisiteV1[];
 try{
  const at=typed.indexOf("test-file");
  if(at<0)return undefined;
  const options=testFileArgumentsV1(typed.slice(at+1)),rules=readCheckoutTestFilePolicyV1(root);
  if(options.dryRun||options.affected||options.remoteOnly)return undefined;
  rows=testFilePrerequisitesV1(root,resolveTestFilesV1(testFileResolutionRootV1(root,environment,environment[snapshotPolicy.environment.liveRoot]),directory,options.files,rules,environment[snapshotPolicy.environment.liveRoot]),rules);
 }catch(error){if(isRepoErrorV1(error))return undefined;throw error;}
 const {SEMIO_TEST_ARTIFACT_DIR:_artifact,SEMIO_TEST_FILE_RESULT:_result,...clean}=environment;
 return ensureTestFilePrerequisitesV1(rows,run,clean,signal,languages,notice);
}
