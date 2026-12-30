import {opendir} from "node:fs/promises";
import {drainV1,drainYieldingV1} from "../../⏯️steps/🟦️.ts";
import {writeTextAtomicV1} from "../../../🎛️commands/🧬️schema/🔏️atomic-write/🟦️.ts";
import {existsSync,mkdirSync,readFileSync,readdirSync,realpathSync,statSync} from "node:fs";
import {dirname,isAbsolute,join,posix as unix,relative,resolve,sep} from "node:path";
import {discoverProcessTestFilesV1,expandProcessTestSuiteV1,processTestProtocolV1,type ProcessTestSuiteV1,type ProcessTestTableV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🗂️suites/🟦️.ts";
import {importKeysV1,typecheckCacheDirectoryV1} from "../../🔬️typecheck/🟦️.ts";
import {refuseTestFileV1,testFileTextV1,type TestFileLanguageV1} from "../📖️texts/🟦️.ts";
import {compileGlobV1} from "../../../../../../../🔨️modules/⚙️runtime/🪶️portable/🌐️glob/🟦️.ts";
import {resolveTestFilesV1,testFileCaseV1,type TestFilePolicyV1} from "../🟦️.ts";
import {readTestFileVitestOwnersV1,type TestFileVitestLoadV1,type TestFileVitestOwnerV1} from "../🧪️vitest/🟦️.ts";
import {exactTestFileVitestOwnerV1,type VitestDeclarationCacheV1} from "../🧪️vitest/📍️declarations/🟦️.ts";

/** 📐️ The closed `affected` section of the test-file policy: where the import graph is read, how deep a change spreads, when a module counts as widely imported and how many tests one call may select.
 * @see ../🧬️schema/🔣️.json */
export type AffectedPolicyV1=TestFilePolicyV1["affected"];
/** 🧭️ How one changed file selected its tests: it is a member (a directory) that selects the test files declared below it, it is a test itself, a leaf module (its importers and the declared test beside it), a widely imported module (the declared suites that own it), a module without any test in reach (the declared suites as fallback) or a file no suite table covers. */
export type AffectedModeV1="test"|"member"|"leaf"|"wide"|"fallback"|"unmapped";
/** 🧾️ One changed file and what it selected. */
export type AffectedRowV1=Readonly<{file:string;mode:AffectedModeV1;importers:number;tests:number;suites:readonly string[]}>;
/** 🎯️ The selection of a call: the test files in checkout-relative POSIX form, one row per changed file and the Vitest owner of every selected file that runs through a declared Vitest config. */
export type AffectedSelectionV1=Readonly<{tests:readonly string[];rows:readonly AffectedRowV1[];vitest:ReadonlyMap<string,TestFileVitestOwnerV1>}>;
/** 🕸️ The reverse import graph: modules by extensionless key, who imports each key, which sources are test files of the process runner and which import the Vitest runner below a test folder (they are tests only once a declared Vitest config selects them). */
export type AffectedGraphV1=Readonly<{files:ReadonlyMap<string,string>;importers:ReadonlyMap<string,readonly string[]>;tests:ReadonlySet<string>;candidates:ReadonlySet<string>}>;
/** ❓️ Tells which of some Vitest candidates a declared Vitest config selects; asked once per level of the import walk. */
export type AffectedConfirmV1=(files:readonly string[])=>Promise<ReadonlySet<string>>;
/** 🔌️ The seams of a selection; tests replace them. */
export type AffectedPortsV1=Readonly<{cacheDirectory?:string;signal?:AbortSignal;liveRoot?:string;discover?:(root:string)=>readonly string[];vitest?:TestFileVitestLoadV1;progress?:(done:number,total:number,tests:number)=>void;
 /** 🏅️ The caller runs what it can of the selection and names the rest: nothing is refused for its size, and `tests` is ordered by import distance (a changed test itself, then its direct importers), stable by path. */
 ranked?:boolean}>;

type IndexV1=Record<string,[number,number,string[],0|1|2]>;
const keyPattern=/(?:\.d\.mts|\.mts|\.mjs|\.tsx|\.ts|\.js|\.jsx|\.cjs|\.cts)$/u;
const processPatterns=processTestProtocolV1.importPatterns.map(pattern=>new RegExp(pattern,"u"));

/** 🔑️ The extensionless key under which a source and every spelling of its import meet. */
export const affectedKeyV1=(file:string):string=>file.replace(keyPattern,"");

/** 📍️ Resolves the changed files to checkout-relative POSIX paths: an absolute path as is, a relative one against the directory the caller stands in when it exists there, else against the checkout; the file may be gone (a deletion), it must lie inside the checkout. */
export function affectedChangedFilesV1(root:string,directory:string,files:readonly string[]):readonly string[]{
 const found:string[]=[];
 for(const file of files){
  const candidate=isAbsolute(file)?file:existsSync(resolve(directory,file))?resolve(directory,file):resolve(root,file),inside=relative(resolve(root),resolve(candidate));
  if(inside===""||inside===".."||inside.startsWith(".."+sep)||isAbsolute(inside))throw refuseTestFileV1("invalid","file.outside",{file});
  const posix=inside.split(sep).join("/");
  if(!found.includes(posix))found.push(posix);
 }
 return Object.freeze(found);
}

const isSource=(name:string,rules:AffectedPolicyV1):boolean=>rules.sourceExtensions.some(extension=>name.endsWith(extension));
function* walk(directory:string,rules:AffectedPolicyV1,found:string[]):Generator<void,void>{
 yield;
 let entries;try{entries=readdirSync(directory,{withFileTypes:true});}catch{return;}
 for(const entry of entries){
  if(rules.skipDirectories.includes(entry.name))continue;
  const path=join(directory,entry.name);
  if(entry.isDirectory())yield* walk(path,rules,found);else if(entry.isFile()&&isSource(entry.name,rules))found.push(path);
 }
}
const underTests=(file:string,rules:AffectedPolicyV1,extensions:readonly string[]):boolean=>{
 const segments=file.split("/");
 return segments.includes(rules.testDirectory)&&!segments.includes(rules.fixtureDirectory)&&extensions.some(extension=>file.endsWith(extension));
};

/** 🕸️ Reads the reverse import graph of the scan roots: only sources whose size or time changed since the last call are read again (the index lives in the machine cache of the checkout and survives restarts); a test file is a source below a `🧪️tests` folder, outside `🧫️fixtures`, that imports the test runner, exactly the discovery rule of the suite tables; a source below a test folder that imports Vitest is only a candidate. */
export function affectedGraphV1(root:string,rules:AffectedPolicyV1,extensions:readonly string[],cacheDirectory:string=typecheckCacheDirectoryV1(resolve(root)),read:(path:string)=>string=path=>readFileSync(path,"utf8")):AffectedGraphV1{
 return drainV1(affectedGraphStepsV1(root,rules,extensions,cacheDirectory,read));
}

/** 🚶️ {@link affectedGraphV1} as steps, one per folder and source, so a driver may let the event loop run between them. */
export function* affectedGraphStepsV1(root:string,rules:AffectedPolicyV1,extensions:readonly string[],cacheDirectory:string=typecheckCacheDirectoryV1(resolve(root)),read:(path:string)=>string=path=>readFileSync(path,"utf8")):Generator<void,AffectedGraphV1>{
 const vitestPatterns=rules.vitestImportPatterns.map(pattern=>new RegExp(pattern,"u"));
 const indexPath=join(cacheDirectory,rules.indexFile);
 const classification=JSON.stringify([rules.testDirectory,rules.fixtureDirectory,extensions,processTestProtocolV1.importPatterns,rules.vitestImportPatterns]);
 let index:IndexV1={};
 try{
  const cached=JSON.parse(readFileSync(indexPath,"utf8"));
  if(cached.classification===classification&&cached.files&&typeof cached.files==="object")index=cached.files;
 }catch{}
 const next:IndexV1={},paths:string[]=[],files=new Map<string,string>(),importers=new Map<string,string[]>(),tests=new Set<string>(),candidates=new Set<string>();
 let changed=false;
 for(const scan of rules.scanRoots){const directory=resolve(root,scan);if(existsSync(directory))yield* walk(directory,rules,paths);}
 for(const path of paths){
  yield;
  const name=relative(resolve(root),path).split(sep).join("/");
  if(!keyPattern.test(name)&&!name.endsWith(".json"))continue;
  const stat=statSync(path),known=index[name];
  let row=known;
  if(known===undefined||known[0]!==stat.mtimeMs||known[1]!==stat.size){
   const json=name.endsWith(".json"),text=json?"":read(path),inTests=!json&&underTests(name,rules,extensions);
   row=[stat.mtimeMs,stat.size,json?[]:[...importKeysV1(name,text)],inTests&&processPatterns.some(pattern=>pattern.test(text))?1:inTests&&vitestPatterns.some(pattern=>pattern.test(text))?2:0];
   changed=true;
  }
  next[name]=row!;
  const key=affectedKeyV1(name);
  if(!files.has(key)||name.endsWith(".ts"))files.set(key,name);
  if(row![3]===1)tests.add(name);else if(row![3]===2)candidates.add(name);
  for(const imported of row![2]){const list=importers.get(imported);if(list)list.push(name);else importers.set(imported,[name]);}
 }
 if(changed||Object.keys(index).length!==Object.keys(next).length)try{
  mkdirSync(cacheDirectory,{recursive:true});
  writeTextAtomicV1(indexPath,JSON.stringify({classification,files:next}));
 }catch{}
 return Object.freeze({files,importers,tests,candidates});
}

/** 🌊️ The importers of a module that lie within `depth` import steps, split into test files and other modules; the walk never continues through a test file. A Vitest candidate is a test when `confirm` says a declared Vitest config selects it, else an ordinary module. */
export async function affectedClosureV1(graph:AffectedGraphV1,file:string,depth:number,confirm:AffectedConfirmV1=async()=>new Set(),found:(test:string,distance:number)=>void=()=>{}):Promise<Readonly<{modules:readonly string[];tests:readonly string[]}>>{
 const start=affectedKeyV1(file),seen=new Set<string>([start]),modules:string[]=[],tests:string[]=[];
 let frontier=[start];
 for(let level=0;level<depth&&frontier.length>0;level++){
  const fresh:string[]=[],following:string[]=[];
  for(const key of frontier)for(const importer of graph.importers.get(key)??[]){
   const importerKey=affectedKeyV1(importer);
   if(seen.has(importerKey))continue;
   seen.add(importerKey);fresh.push(importer);
  }
  const asked=fresh.filter(importer=>graph.candidates.has(importer)),selected=asked.length?await confirm(asked):new Set<string>();
  for(const importer of fresh){
   if(graph.tests.has(importer)||selected.has(importer)){tests.push(importer);found(importer,level+1);continue;}
   modules.push(importer);following.push(affectedKeyV1(importer));
  }
  frontier=following;
 }
 return Object.freeze({modules:Object.freeze(modules.sort()),tests:Object.freeze(tests.sort())});
}

const ownerOf=(file:string,rules:TestFilePolicyV1)=>rules.tables.find(row=>file.startsWith(row.root+"/"));

/** 🧪️ The declared test entry beside a module: the `🧪️tests/🟦️.ts` of the nearest folder above it, when it is a test of the graph. */
export function affectedDeclaredTestV1(graph:AffectedGraphV1,file:string,rules:AffectedPolicyV1):string|undefined{
 for(let directory=unix.dirname(file);directory!=="."&&directory!=="/";directory=unix.dirname(directory)){
  const candidate=unix.join(directory,rules.testDirectory,rules.entryName);
  if(graph.tests.has(candidate))return candidate;
 }
 return undefined;
}

/** 🗂️ The suites a module belongs to: those owning the deepest tree above it in the suite table of its area, with the test files each of them declares (helpers excluded). */
export function affectedSuitesV1(root:string,file:string,tables:ReadonlyMap<string,ProcessTestTableV1>,rules:TestFilePolicyV1,discover:(root:string)=>readonly string[]=discoverProcessTestFilesV1):Readonly<{suites:readonly string[];tests:readonly string[]}>{
 const owner=ownerOf(file,rules),table=owner===undefined?undefined:tables.get(owner.id);
 if(owner===undefined||table===undefined)return {suites:[],tests:[]};
 const module=file.slice(owner.root.length+1),depth=(suite:ProcessTestSuiteV1)=>Math.max(-1,...(suite.trees??[]).filter(tree=>module===tree||module.startsWith(tree+"/")).map(tree=>tree.length));
 const best=Math.max(-1,...table.suites.map(depth)),chosen=best<0?[]:table.suites.filter(suite=>depth(suite)===best);
 if(!chosen.length)return {suites:[],tests:[]};
 const discovered=discover(resolve(root,owner.root)),tests=new Set<string>();
 for(const suite of chosen)for(const member of expandProcessTestSuiteV1(suite,discovered,table))if(!table.helpers.includes(member))tests.add(owner.root+"/"+member);
 return {suites:chosen.map(suite=>owner.id+":"+suite.id),tests:[...tests].sort()};
}

const isMemberV1=(root:string,file:string):boolean=>{try{return statSync(resolve(root,file)).isDirectory();}catch{return false;}};

async function directMemberTests(root:string,member:string,policy:TestFilePolicyV1,matches:(file:string)=>boolean,exact:(file:string)=>boolean,live?:string):Promise<string[]>{
 const rules=policy.affected,skip=new Set([...rules.skipDirectories,rules.fixtureDirectory]),pending=[member],found:string[]=[],configured:string[]=[];
 if(member.split("/").some(part=>skip.has(part)))return found;
 const physical=realpathSync(resolve(root,member));
 const allowed=[root,...live&&existsSync(live)?[live]:[]].some(base=>{
  const path=relative(realpathSync(base),physical);
  return path!==""&&path!==".."&&!path.startsWith(".."+sep)&&!isAbsolute(path);
 });
 if(!allowed)throw refuseTestFileV1("invalid","file.outside",{file:member});
 while(pending.length){
  const directory=pending.pop()!;
  for await(const entry of await opendir(resolve(physical,unix.relative(member,directory)))){
   if(skip.has(entry.name))continue;
   const file=unix.join(directory,entry.name);
   if(entry.isDirectory())pending.push(file);
   else if(entry.isFile()&&matches(file)){
    found.push(file);
    if(found.length>rules.maximumTests)throw refuseTestFileV1("invalid","affected.too-wide",{maximum:rules.maximumTests});
   }else if(entry.isFile()&&exact(file))configured.push(file);
  }
 }
 return [...configured,...resolveTestFilesV1(root,root,found,policy,live)];
}

/** 📂️ Lists the test files declared below a member (a directory): the process-runner tests of the import graph below it and the Vitest candidates below it that a declared Vitest config selects, sorted. A member is a request for its own tests, never for the tests that import it. */
export async function affectedMemberTestsV1(graph:AffectedGraphV1,member:string,confirm:AffectedConfirmV1):Promise<readonly string[]>{
 const below=(file:string)=>file.startsWith(member+"/"),confirmed=await confirm([...graph.candidates].filter(below).sort());
 return Object.freeze([...graph.tests,...confirmed].filter(below).sort());
}

/** 🎯️ Selects the test files a set of changed files affects, of both runners (the process runner's `🧪️tests` entries and the Vitest files a declared Vitest config selects, read only for the candidates the walk reaches). A test file selects itself. A leaf module selects the tests that import it within `maximumDepth` steps plus the declared test entry beside it. A module with more than `wideImporters` importers in reach selects the declared suites that own it instead, and so does a module with no test in reach; a file no suite table covers selects nothing and says so. The selection never grows to the whole workspace: more than `maximumTests` test files is refused.
 * @see ./🧪️tests/🟦️.ts */
export async function selectAffectedTestsV1(root:string,changed:readonly string[],tables:ReadonlyMap<string,ProcessTestTableV1>,policy:TestFilePolicyV1,ports:AffectedPortsV1={}):Promise<AffectedSelectionV1>{
 const rules=ports.ranked?{...policy.affected,maximumTests:Number.POSITIVE_INFINITY}:policy.affected,bounded=ports.ranked?{...policy,affected:rules}:policy,near=new Map<string,number>(),at=(test:string,distance:number):void=>{if(!(near.get(test)!<=distance))near.set(test,distance);},patterns=rules.directTestPatterns.map(pattern=>compileGlobV1(pattern)),rows:AffectedRowV1[]=[],selected=new Set<string>(),owners=new Map<string,TestFileVitestOwnerV1>(),asked=new Map<string,boolean>();
 const confirm:AffectedConfirmV1=async files=>{
  const fresh=files.filter(file=>!asked.has(file));
  for(const[file,owner]of await readTestFileVitestOwnersV1(root,fresh,policy,ports.vitest))owners.set(file,owner);
  for(const file of fresh)asked.set(file,owners.has(file));
  return new Set(files.filter(file=>asked.get(file)));
 };
 let index:AffectedGraphV1|undefined;
 const graphForSelection=async()=>index??=await drainYieldingV1(affectedGraphStepsV1(root,rules,[...policy.extensions],ports.cacheDirectory),ports.signal);
 const declarations:VitestDeclarationCacheV1=new Map();
 const extensions=policy.runners.find(runner=>runner.id===policy.vitest.id)?.extensions??[];
 const exact=(file:string):boolean=>{
  if(!extensions.some(suffix=>file.endsWith(suffix)))return false;
  const owner=exactTestFileVitestOwnerV1(root,file,policy,declarations);
  if(!owner)return false;
  owners.set(file,owner);asked.set(file,true);return true;
 };
 const direct=(file:string)=>patterns.some(pattern=>pattern.match(file));
 let done=0;
 for(const file of changed){
  if(selected.size>rules.maximumTests)break;
  ports.signal?.throwIfAborted();
  ports.progress?.(done++,changed.length,selected.size);
  if(!file.split("/").includes(rules.fixtureDirectory)&&(direct(file)||testFileCaseV1(root,file,policy))&&statSync(resolve(root,file),{throwIfNoEntry:false})?.isFile()){
   const [test]=resolveTestFilesV1(root,root,[file],policy,ports.liveRoot);
   selected.add(test!);at(test!,0);rows.push({file,mode:"test",importers:0,tests:1,suites:[]});continue;
  }
  if(isMemberV1(root,file)){
   const overlaps=rules.scanRoots.some(scan=>scan==="."||scan===file||scan.startsWith(file+"/")||file.startsWith(scan+"/"));
   const scriptTests=overlaps?await affectedMemberTestsV1(await graphForSelection(),file,confirm):[];
   const tests=new Set([...scriptTests,...await directMemberTests(root,file,bounded,direct,exact,ports.liveRoot)]);
   for(const test of tests){selected.add(test);at(test,0);}
   rows.push({file,mode:tests.size?"member":"unmapped",importers:0,tests:tests.size,suites:[]});
   continue;
  }
  if(!file.split("/").includes(rules.fixtureDirectory)&&statSync(resolve(root,file),{throwIfNoEntry:false})?.isFile()&&exact(file)){
   selected.add(file);at(file,0);rows.push({file,mode:"test",importers:0,tests:1,suites:[]});continue;
  }
  const graph=await graphForSelection();
  if(graph.tests.has(file)||graph.candidates.has(file)&&(await confirm([file])).has(file)){selected.add(file);at(file,0);rows.push({file,mode:"test",importers:0,tests:1,suites:[]});continue;}
  const distances=new Map<string,number>(),closure=await affectedClosureV1(graph,file,rules.maximumDepth,confirm,(test,distance)=>distances.set(test,distance)),beside=affectedDeclaredTestV1(graph,file,rules),own=new Set<string>([...closure.tests,...beside===undefined?[]:[beside]]);
  const wide=closure.modules.length>rules.wideImporters,suited=wide||!own.size?affectedSuitesV1(root,file,tables,policy,ports.discover):{suites:[] as string[],tests:[] as string[]};
  const [mode,tests,suites]:[AffectedModeV1,readonly string[],readonly string[]]=wide&&suited.tests.length?["wide",suited.tests,suited.suites]:own.size?["leaf",[...own].sort(),[]]:suited.tests.length?["fallback",suited.tests,suited.suites]:["unmapped",[],[]];
  for(const test of tests){selected.add(test);at(test,distances.get(test)??(test===beside?1:rules.maximumDepth+1));}
  rows.push({file,mode,importers:closure.modules.length,tests:tests.length,suites});
 }
 if(selected.size>rules.maximumTests)throw refuseTestFileV1("invalid","affected.too-wide",{maximum:rules.maximumTests});
 const vitest=new Map<string,TestFileVitestOwnerV1>([...owners].filter(([file])=>selected.has(file)));
 const ordered=[...selected].sort();
 if(ports.ranked)ordered.sort((left,right)=>near.get(left)!-near.get(right)!);
 return Object.freeze({tests:Object.freeze(ordered),rows:Object.freeze(rows),vitest});
}

/** 📃️ Renders one row of a selection in the chosen language. */
export function renderAffectedRowV1(row:AffectedRowV1,language:TestFileLanguageV1):string{
 const text=(key:Parameters<typeof testFileTextV1>[1],values:Record<string,string|number>)=>testFileTextV1(language,key,values);
 switch(row.mode){
  case"test":return text("affected.row.test",{file:row.file});
  case"member":return text("affected.row.member",{file:row.file,tests:row.tests});
  case"unmapped":return text("affected.row.unmapped",{file:row.file});
  case"leaf":return text("affected.row.leaf",{file:row.file,importers:row.importers,tests:row.tests});
  case"wide":return text("affected.row.wide",{file:row.file,importers:row.importers,tests:row.tests,suites:row.suites.join(", ")});
  case"fallback":return text("affected.row.fallback",{file:row.file,tests:row.tests,suites:row.suites.join(", ")});
 }
}
