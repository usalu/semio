import{existsSync,lstatSync,readFileSync,readdirSync,realpathSync}from"node:fs";
import{dirname,isAbsolute,join,relative,resolve,sep}from"node:path";
import{validateJsonSchemaSubset}from"../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import type{ProcessPlatformCauseV1}from"./🖥️platforms/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import table from"./🔣️.json"with{type:"json"};
import{testToolsUsedByFilesV1}from"../🧰️toolchain/🟦️.ts";
import{findToolV1}from"../../🧰️tools/📖️registry/🟦️.ts";
import{readTestSandboxProtocolV1}from"../🏖️sandbox/📐️layout/🟦️.ts";
import { refuseProcessV1 } from "../../📖️texts/🟦️.ts";

/** 🚀️ One nested Repo launch a suite's tests may spawn: `repo <command> <arguments...>` followed by each path issued absolute beneath the table root.
 * @see ./🧬️schema/🔣️.json */
export type ProcessTestLaunchV1=Readonly<{command:"cargo";arguments:readonly string[];paths:readonly string[]}>|Readonly<{command:"run";arguments:readonly [string];paths:readonly []}>|Readonly<{command:"cad-reference";arguments:readonly [];paths:readonly []}>;
/** 🦀️ Names one binary built from this tree that a suite hands to the test files naming its `variable`: the declared Rust build `project:target`, the checkout-relative `manifest` of its package and the `binary` it publishes. */
export type ProcessTestNativeV1=Readonly<{variable:string;project:string;target:string;manifest:string;binary:string}>;
/** 🗂️ Names one suite of the process module's route table: the files and trees it runs, its budget, its typecheck, the capabilities its route authors for every child birth and where its scratch directory lives (a per-run sandbox outside the checkout, or one inside the checkout for tests that read checkout-relative sources), the hosts it can run on (any other host reports it skipped), the host-bound facts that keep a host out and the registered tools whose pinned binary its laws receive. */
export type ProcessTestSuiteV1=Readonly<{id:string;budgetMs:number;preparationMs?:number;typecheck:"none"|"strict"|"strict-indexed";files?:readonly string[];trees?:readonly string[];typecheckFiles?:readonly string[];function?:Readonly<{module:string;export:string}>;testNamePattern?:string;parallel?:number;capabilities?:Readonly<{artifacts?:true;command?:string}>;launches?:readonly ProcessTestLaunchV1[];scratch?:ProcessTestScratchV1;fileLaunchers?:Readonly<Record<string,string>>;platforms?:readonly("darwin"|"linux"|"win32")[];platformCauses?:readonly ProcessPlatformCauseV1[];tools?:readonly string[];native?:readonly ProcessTestNativeV1[]}>;
/** 📋️ Carries the closed route table after schema admission. */
export type ProcessTestTableV1=Readonly<{version:1;suites:readonly ProcessTestSuiteV1[];codeSuites:readonly string[];helpers:readonly string[]}>;
const protocol=schema.definitions.Protocol.const,importers=protocol.importPatterns.map(pattern=>new RegExp(pattern,"u"));
/** 📐️ The closed protocol of the route table: how test files are discovered and how much output one suite may carry. */
export const processTestProtocolV1=Object.freeze({...protocol,output:Object.freeze({...protocol.output,overflow:protocol.output.overflow==="refuse"?"refuse" as const:"elide" as const})});
/** 🏖️ Where the artifact directory of a suite lives: a per-run sandbox outside the checkout, the checkout's `.cache` sandbox or the declared test tree directory. */
export type ProcessTestScratchV1="sandbox"|"checkout"|"checkout-test";
/** 📍️ The checkout directory below which the per-run sandbox of a scratch kind is created, none for the sandbox outside the checkout and for a `checkout` or `checkout-test` scratch whose parent leaves no room for a sandbox root within `maximumRootLength` (a deep checkout path then takes the short host sandbox, zero-touch). */
export function processTestScratchParentV1(checkout:string,scratch:ProcessTestScratchV1|undefined):string|undefined{
 if(scratch!=="checkout"&&scratch!=="checkout-test")return undefined;
 const parent=join(checkout,scratch==="checkout"?protocol.checkoutScratchDirectory:protocol.treeScratchDirectory),layout=readTestSandboxProtocolV1().layout;
 return parent.length+layout.sessionRootCharacters+layout.idCharacters+2<=layout.maximumRootLength?parent:undefined;
}

/** 🚀️ Issues the nested Repo launches a suite declares as the exact argument vectors the Original's `launches` carry: the single source both the suite runner and `repo test-file` read, so a test can start these and nothing else. */
/** 📍️ Reads the declared CAD catalog output inside the same physical checkout as the suite. */
export function processTestCadReferenceLaunchV1(root:string):readonly string[]{
 let checkout=resolve(root);while(!existsSync(join(checkout,"MODULE.bazel"))){const parent=dirname(checkout);if(parent===checkout)throw refuseProcessV1("invalid","testing.cad-reference-checkout-required");checkout=parent;}
 const physical=realpathSync(checkout),within=(path:string)=>{const rest=relative(physical,realpathSync(path));return rest===""||(!rest.startsWith(".."+sep)&&rest!==".."&&!isAbsolute(rest));};
 const publication=join(checkout,"✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🔣️.json");if(!within(publication))throw refuseProcessV1("invalid","testing.cad-publication-must-remain-in-checkout");
 const output=(JSON.parse(readFileSync(publication,"utf8")) as {outputRoot?:unknown}).outputRoot;
 if(typeof output!=="string"||output.length===0||output.length>4096||output.includes("\\")||output.includes(":")||/[\x00-\x1f\x7f]/u.test(output)||output.startsWith("/")||output.split("/").some(part=>!part||part==="."||part===".."))throw refuseProcessV1("invalid","testing.cad-catalog-output-must-be-a-confined");
 const catalog=resolve(checkout,...output.split("/"));let existing=catalog;while(!existsSync(existing)){try{if(lstatSync(existing).isSymbolicLink())throw refuseProcessV1("failed","testing.cad-catalog-has-a-dangling-link");}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}const parent=dirname(existing);if(parent===existing)throw refuseProcessV1("invalid","testing.cad-catalog-ancestor-required");existing=parent;}
 if(!within(existing))throw refuseProcessV1("failed","testing.cad-catalog-output-escaped-checkout");
 return Object.freeze(["repo","run","@semio-tech/framework-os-dev:plugin-reference","--configuration=prototype","--","cad","--catalog",catalog]);
}
export function processTestSuiteLaunchesV1(suite:Pick<ProcessTestSuiteV1,"launches">,root:string):readonly(readonly string[])[]{return Object.freeze((suite.launches??[]).map(launch=>launch.command==="cad-reference"?processTestCadReferenceLaunchV1(root):Object.freeze(["repo",launch.command,...launch.arguments,...launch.paths.map(path=>resolve(root,path))])));}

/** 🦀️ Names the binaries a suite builds for the given module-relative files: only those whose variable a file names, so a file that needs none builds nothing. */
export function processTestSuiteNativeV1(suite:Pick<ProcessTestSuiteV1,"native">,root:string,files:readonly string[],read:(path:string)=>string|null=path=>{try{return readFileSync(path,"utf8");}catch{return null;}}):readonly ProcessTestNativeV1[]{
 const texts=files.map(file=>read(resolve(root,file))??"");
 return Object.freeze((suite.native??[]).filter(row=>texts.some(text=>text.includes(row.variable))));
}
/** 🚀️ Issues the nested Repo launch of each declared native build, the same argument vector the runner starts, so a bare file run and the suite runner own exactly it. */
export function processTestSuiteNativeLaunchesV1(suite:Pick<ProcessTestSuiteV1,"native">):readonly(readonly string[])[]{return Object.freeze((suite.native??[]).map(row=>Object.freeze(["repo","run",row.project+":"+row.target])));}

/** ⏱️ Keeps declared preparation separate while funding their combined owned child. */
export function processTestSuiteRunBudgetV1(suite:Pick<ProcessTestSuiteV1,"preparationMs">,executionMs:number):number{
 const preparation=suite.preparationMs??0;if(!Number.isSafeInteger(preparation)||preparation<0||preparation>schema.definitions.Suite.properties.preparationMs.maximum||!Number.isSafeInteger(executionMs)||executionMs<1||executionMs>schema.definitions.Suite.properties.budgetMs.maximum)throw refuseProcessV1("invalid","testing.invalid-bounded-suite-phase-budget");return preparation+executionMs;
}

/** 📖️ Reads the route table, refusing documents that break the schema or repeat a suite identifier. */
export function readProcessTestTableV1(value:unknown=table):ProcessTestTableV1{
 if(validateJsonSchemaSubset(schema.definitions.Table,value,schema).length)throw refuseProcessV1("invalid","testing.route-table-invalid");
 const row=value as ProcessTestTableV1,ids=[...row.suites.map(suite=>suite.id),...row.codeSuites];
 if(new Set(ids).size!==ids.length)throw refuseProcessV1("invalid","testing.route-suite-duplicated");
 return row;
}

/** 📂️ Lists every test file below a module root in sorted module-relative form: a source below a `🧪️tests` directory that imports the test API; links are never followed. */
export function discoverProcessTestFilesV1(root:string):readonly string[]{
 const found:string[]=[],walk=(directory:string,inside:boolean):void=>{
  for(const name of readdirSync(directory).sort()){
   const path=join(directory,name),status=lstatSync(path);
   if(status.isSymbolicLink())continue;
   if(status.isDirectory()){if(!protocol.skippedDirectories.includes(name))walk(path,inside||name===protocol.testDirectory);continue;}
   if(inside&&name.endsWith(protocol.extension)&&importers.some(importer=>importer.test(readFileSync(path,"utf8"))))found.push(relative(root,path).split(sep).join("/"));
  }
 };
 walk(resolve(root),false);
 return found;
}

/** 🧭️ Routes every discovered file to its owners: the suites without a name filter that name it explicitly, else the suites owning the deepest tree above it, plus every name-filtered suite that names it; a declared child program belongs to nobody. */
export function routeProcessTestFilesV1(discovered:readonly string[],declared:ProcessTestTableV1=readProcessTestTableV1()):ReadonlyMap<string,readonly ProcessTestSuiteV1[]>{
 const helpers=new Set(declared.helpers),owners=new Map<string,readonly ProcessTestSuiteV1[]>(),trimmed=(tree:string)=>tree.replace(/\/$/u,"");
 for(const file of discovered){
  if(helpers.has(file))continue;
  let chosen=declared.suites.filter(suite=>suite.testNamePattern===undefined&&suite.files?.includes(file));
  if(!chosen.length){
   let depth=-1;
   for(const suite of declared.suites)for(const tree of suite.trees??[]){
    const prefix=trimmed(tree)+"/";if(!file.startsWith(prefix))continue;
    if(prefix.length>depth){depth=prefix.length;chosen=[suite];}else if(prefix.length===depth&&!chosen.includes(suite))chosen.push(suite);
   }
  }
  const all=[...chosen,...declared.suites.filter(suite=>suite.testNamePattern!==undefined&&suite.files?.includes(file))];
  if(all.length)owners.set(file,all);
 }
 return owners;
}

/** 🖥️ Tells whether a suite can run on a host: a suite without a platform tag runs everywhere, a tagged one only on the hosts it names. */
export function processTestSuiteRunsOnV1(suite:ProcessTestSuiteV1,platform:string=process.platform):boolean{return suite.platforms===undefined||(suite.platforms as readonly string[]).includes(platform);}

/** 🧰️ Names the registered tools a suite binds for the given module-relative files: the ones it declares plus the ones the sources name (the Python oracle helper and its siblings), so the binding follows the files instead of a hand-kept list; a tool the registry does not know stays a host lookup. */
export function processTestSuiteToolsV1(suite:ProcessTestSuiteV1,root:string,files:readonly string[],read?:(path:string)=>string|null):readonly string[]{
 const used=testToolsUsedByFilesV1(files.map(file=>resolve(root,file)),read).filter(tool=>findToolV1(tool)!==undefined);
 return[...new Set([...(suite.tools??[]),...used])].sort();
}

/** 🧮️ Expands one suite to its sorted unique files: the files it owns among the discovered ones plus its explicit files outside the module. */
export function expandProcessTestSuiteV1(suite:ProcessTestSuiteV1,discovered:readonly string[],declared:ProcessTestTableV1=readProcessTestTableV1()):readonly string[]{
 const owned=[...routeProcessTestFilesV1(discovered,declared)].filter(([,owners])=>owners.includes(suite)).map(([file])=>file),known=new Set(discovered);
 return[...new Set([...owned,...(suite.files??[]).filter(file=>!known.has(file))])].sort();
}

/** 🎟️ Tells whether a suite of a route table binds a tool for its files, declared or named by its sources. */
export function processTestSuiteBindsToolV1(suite:ProcessTestSuiteV1,root:string,declared:ProcessTestTableV1,tool:string):boolean{return processTestSuiteToolsV1(suite,root,expandProcessTestSuiteV1(suite,discoverProcessTestFilesV1(root),declared)).includes(tool);}

/** ⚖️ Compares the route table with the files of the module: a discovered file no suite runs, a file two suites both run entirely, a file only name-filtered suites run, a declared file that does not exist, and a helper that is not a discovered file. */
export function processTestCoverageV1(root:string,declared:ProcessTestTableV1=readProcessTestTableV1(),discovered:readonly string[]=discoverProcessTestFilesV1(root)):Readonly<{unrouted:readonly string[];duplicated:readonly string[];filtered:readonly string[];missing:readonly string[];staleHelpers:readonly string[]}>{
 const owners=routeProcessTestFilesV1(discovered,declared),helpers=new Set(declared.helpers),found=new Set(discovered),entire=(file:string)=>(owners.get(file)??[]).filter(suite=>suite.testNamePattern===undefined),missing=declared.suites.flatMap(suite=>(suite.files??[]).filter(file=>!found.has(file)&&!existsSync(resolve(root,file))).map(file=>suite.id+":"+file));
 return Object.freeze({unrouted:discovered.filter(file=>!owners.has(file)&&!helpers.has(file)),duplicated:[...owners.keys()].filter(file=>entire(file).length>1).map(file=>file+" -> "+entire(file).map(suite=>suite.id).join(",")),filtered:[...owners.keys()].filter(file=>!entire(file).length),missing,staleHelpers:declared.helpers.filter(file=>!found.has(file))});
}

/** 🚫️ Lists every test file that imports another test file for its side effects: one process receives one Original birth, so a route that is an import chain lets the files collide instead of giving each its own process. */
export function aggregatedProcessTestFilesV1(root:string,discovered:readonly string[]):readonly string[]{
 const known=new Set(discovered),rows:string[]=[];
 for(const file of discovered)for(const match of readFileSync(resolve(root,file),"utf8").matchAll(/(?:^|[;{}])[ \t]*import\s*["']([^"']+)["']/gmu)){
  if(!match[1]!.startsWith("."))continue;
  const target=relative(root,resolve(root,dirname(file),match[1]!)).split(sep).join("/");
  if(known.has(target))rows.push(file+" -> "+target);
 }
 return rows;
}
