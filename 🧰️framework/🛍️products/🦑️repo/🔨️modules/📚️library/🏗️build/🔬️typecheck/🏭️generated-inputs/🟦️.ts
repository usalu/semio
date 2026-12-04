import {existsSync,mkdirSync,readFileSync,readdirSync,statSync} from "node:fs";
import {dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {fileURLToPath} from "node:url";
import {SqliteDatabaseV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗃️sqlite/🟦️.ts";
import type {TypecheckDiagnosticV1,TypecheckPolicyV1} from "../🟦️.ts";

/** 🏭️ One generated input a compile cannot find and the target of the owner that produces it. */
export type GeneratedInputProducerV1=Readonly<{specifier:string;file:string;target:string;declarations?:string;record?:string}>;

/** 🕸️ One importable specifier of a wasm binding package: the target that builds it, the checkout-relative declaration file the build leaves (absent for a runtime-only entry) and the checkout-relative record (`<project>/.🧾️store/<target>.json`) that names the store directories the target published. */
export type WasmProducerV1=Readonly<{target:string;declarations?:string;record?:string}>;

/** 🗂️ The generator contracts of the taxonomy that name a producing target, as `{target, outputRoots}` rows. */
export type GeneratorContractRowV1=Readonly<{target:string;roots:readonly string[];owner?:string;inputs?:readonly string[]}>;

/** 🗺️ Where the producers of generated inputs are declared: the generator contracts and the wasm package declarations of the projects. */
export type GeneratedInputIndexV1=Readonly<{contracts:readonly GeneratorContractRowV1[];wasm:ReadonlyMap<string,WasmProducerV1>;sourcesOf?:(root:string,row:GeneratorContractRowV1)=>Promise<readonly string[]>|readonly string[]}>;

const missingModule=/^Cannot find module '(.+?)' or its corresponding type declarations\.$/u,posixPath=(path:string):string=>path.split(sep).join("/");

/** 🔎️ The unresolved module specifiers of a compile: every TS2307 diagnostic with the file that imports it, once per pair. */
export function typecheckMissingModulesV1(diagnostics:readonly TypecheckDiagnosticV1[]):readonly Readonly<{file:string;specifier:string}>[]{
 const rows=new Map<string,{file:string;specifier:string}>();
 for(const row of diagnostics){
  const specifier=row.code==="TS2307"?missingModule.exec(row.message)?.[1]:undefined;
  if(specifier!==undefined&&row.file!=="")rows.set(row.file+"\0"+specifier,{file:row.file,specifier});
 }
 return Object.freeze([...rows.values()]);
}

/** 📜️ Reads the generator contracts of the taxonomy with a producing target. */
export function readGeneratorContractsV1(taxonomy:string=fileURLToPath(new URL("../../../🔣️taxonomy.json",import.meta.url))):readonly GeneratorContractRowV1[]{
 const contracts=(JSON.parse(readFileSync(taxonomy,"utf8")) as {generatorContracts:Readonly<Record<string,{target?:string|null;ownerPath?:string|null;inputPatterns?:readonly string[];outputRoots?:readonly {path:string}[]}>>}).generatorContracts;
 return Object.freeze(Object.values(contracts).flatMap(row=>typeof row.target==="string"&&row.outputRoots!==undefined?[{target:row.target,roots:row.outputRoots.map(root=>root.path),...row.ownerPath==null?{}:{owner:row.ownerPath},...row.inputPatterns===undefined?{}:{inputs:row.inputPatterns}}]:[]));
}

const projectFiles=(root:string,limits:TypecheckPolicyV1,found:string[],directory:string=root):void=>{
 for(const entry of readdirSync(directory,{withFileTypes:true})){
  if(limits.skipDirectories.includes(entry.name)||entry.name.startsWith("."))continue;
  const path=join(directory,entry.name);
  if(entry.isDirectory())projectFiles(root,limits,found,path);else if(entry.isFile()&&entry.name==="📋️project.json")found.push(path);
 }
};

/** 🕸️ The wasm package declarations of the projects (`metadata.semio.wasmPackageSourceV1.compileOutputs`): every importable specifier of a binding package with the `project:target` that produces it. */
export function readWasmProducersV1(root:string,limits:TypecheckPolicyV1):ReadonlyMap<string,WasmProducerV1>{
 const files:string[]=[],producers=new Map<string,WasmProducerV1>();
 for(const scan of limits.producerRoots){const directory=resolve(root,scan);if(existsSync(directory))projectFiles(root,limits,files,directory);}
 for(const file of files){
  const text=readFileSync(file,"utf8");
  if(!text.includes("wasmPackageSourceV1"))continue;
  const project=JSON.parse(text) as {name?:string;targets?:Readonly<Record<string,{metadata?:{semio?:{wasmPackageSourceV1?:{compileOutputs?:readonly {specifier:string;declarations?:string}[]}}}}>>};
  for(const [target,row] of Object.entries(project.targets??{}))for(const output of row.metadata?.semio?.wasmPackageSourceV1?.compileOutputs??[])if(project.name!==undefined)producers.set(output.specifier,{target:project.name+":"+target,record:posixPath(relative(root,join(dirname(file),".🧾️store",target+".json"))),...output.declarations===undefined?{}:{declarations:output.declarations}});
 }
 return producers;
}

/** 🧭️ The producers of the generated inputs a compile misses: a relative specifier that lies under an output root of a generator contract names that contract's target, a package specifier that a wasm package declaration lists names its `wasm` target and the declaration file the build leaves; a specifier that nobody produces names none. */
export function typecheckProducersV1(root:string,missing:readonly Readonly<{file:string;specifier:string}>[],index:GeneratedInputIndexV1):readonly GeneratedInputProducerV1[]{
 const rows=new Map<string,GeneratedInputProducerV1>();
 for(const {file,specifier} of missing){
  if(specifier.startsWith("./")||specifier.startsWith("../")){
   const path=posixPath(relative(root,resolve(root,dirname(file),specifier))),target=index.contracts.find(row=>row.roots.some(output=>path===output||path.startsWith(output+"/")))?.target;
   if(target!==undefined)rows.set(specifier+"\0"+target,{specifier,file,target});
  }else{
   const wasm=index.wasm.get(specifier);
   if(wasm!==undefined)rows.set(specifier+"\0"+wasm.target,{specifier,file,target:wasm.target,...wasm.declarations===undefined?{}:{declarations:wasm.declarations},...wasm.record===undefined?{}:{record:wasm.record}});
  }
 }
 return Object.freeze([...rows.values()].sort((left,right)=>left.target<right.target?-1:left.target>right.target?1:left.specifier<right.specifier?-1:left.specifier>right.specifier?1:0));
}

const storeDeclaration=(root:string,producer:GeneratedInputProducerV1,live:string):string|undefined=>{
 if(producer.declarations===undefined)return undefined;
 const own=resolve(root,producer.declarations);
 if(existsSync(own))return own;
 if(producer.record===undefined||!existsSync(resolve(live,producer.record)))return undefined;
 let entries:readonly {path:string;kind:string}[];
 try{entries=(JSON.parse(readFileSync(resolve(live,producer.record),"utf8")) as {entries:readonly {path:string;kind:string}[]}).entries;}catch{return undefined;}
 const segments=producer.declarations.split("/");
 for(const entry of entries.filter(row=>row.kind==="directory"))for(let from=0;from<segments.length;from++){const candidate=resolve(live,entry.path,...segments.slice(from));if(existsSync(candidate))return candidate;}
 return undefined;
};

/** 🎯️ The targets that still have to run: a producer whose declaration file the checkout, or the store directories that its record in the live checkout names, already holds is built, its specifier only has to be mapped to it. */
export function typecheckPendingTargetsV1(root:string,producers:readonly GeneratedInputProducerV1[],live:string=root):readonly string[]{
 return Object.freeze([...new Set(producers.filter(row=>row.declarations===undefined||storeDeclaration(root,row,live)===undefined).map(row=>row.target))].sort());
}

/** 🧭️ The compiler `paths` that stand in for the workspace links a built wasm package gets from its producer: each specifier maps to the absolute declaration file of its build, found where the owner declares it or in the store directories its record names. */
export function typecheckDeclarationPathsV1(root:string,producers:readonly GeneratedInputProducerV1[],live:string=root):Readonly<Record<string,readonly string[]>>{
 return Object.freeze(Object.fromEntries(producers.flatMap(row=>{const file=storeDeclaration(root,row,live);return file===undefined?[]:[[row.specifier,[file]] as const];})));
}

const relativeImport=/(?:\bfrom|\bimport\s*\(?)\s*["'`](\.{1,2}\/[^"'`\n]*)["'`]/gu;

/** 🕰️ The owners to ask about staleness: the targets of the generator contracts whose output root holds a file that one of the failing sources imports directly, minus the targets already run; the owner's own cache then decides whether anything is regenerated. */
export function typecheckImportedOwnersV1(root:string,files:readonly string[],contracts:readonly GeneratorContractRowV1[],already:readonly string[]=[]):readonly string[]{
 const targets=new Set<string>();
 for(const file of new Set(files)){
  let text:string;
  try{text=readFileSync(resolve(root,file),"utf8");}catch{continue;}
  for(const match of text.matchAll(relativeImport)){
   const path=posixPath(relative(root,resolve(root,dirname(file),match[1]!))),owner=contracts.find(row=>row.roots.some(output=>path===output||path.startsWith(output+"/")))?.target;
   if(owner!==undefined&&!already.includes(owner))targets.add(owner);
  }
 }
 return Object.freeze([...targets].sort());
}

const newest=(path:string,found:{count:number;newest:number}):void=>{
 let status;try{status=statSync(path);}catch{return;}
 if(status.isDirectory()){for(const entry of readdirSync(path))newest(join(path,entry),found);return;}
 found.count++;found.newest=Math.max(found.newest,status.mtimeMs);
};

/** 🧾️ What the output roots of the named targets hold now (file count and newest modification time), so a run of an owner that left them as they were can be told from one that regenerated them. */
export function typecheckOutputStampV1(root:string,contracts:readonly GeneratorContractRowV1[],targets:readonly string[]):string{
 const found={count:0,newest:0};
 for(const row of contracts)if(targets.includes(row.target))for(const output of row.roots)newest(resolve(root,output),found);
 return found.count+":"+found.newest;
}

const skipped=new Set(["node_modules","target","🎯️target","🤖️generated","🗑️generated",".git",".cache"]);
const expand=(root:string,segments:readonly string[],base:string,found:string[],directories?:Set<string>):void=>{
 const [head,...rest]=segments;
 if(head===undefined){if(existsSync(base))found.push(base);return;}
 if(head==="**"){
  directories?.add(base);expand(root,rest,base,found,directories);
  let entries;try{entries=readdirSync(base,{withFileTypes:true});}catch{return;}
  for(const entry of entries)if(entry.isDirectory()&&!skipped.has(entry.name))expand(root,segments,join(base,entry.name),found,directories);
  return;
 }
 if(!head.includes("*")){if(rest.length===0)directories?.add(base);expand(root,rest,join(base,head),found,directories);return;}
 directories?.add(base);
 const pattern=new RegExp("^"+head.split("*").map(part=>part.replace(/[.+?^${}()|[\]\\]/gu,"\\$&")).join("[^/]*")+"$","u");
 let entries;try{entries=readdirSync(base,{withFileTypes:true});}catch{return;}
 for(const entry of entries)if(pattern.test(entry.name)&&(rest.length===0||entry.isDirectory()))expand(root,rest,join(base,entry.name),found,directories);
};

/** 📐️ The files the declared input patterns of a contract name (`**` any depth, `*` inside a segment), absolute. */
export function typecheckPatternFilesV1(root:string,patterns:readonly string[],includeDirectories=false):readonly string[]{
 const found:string[]=[],directories=includeDirectories?new Set<string>():undefined;
 for(const pattern of patterns)expand(root,pattern.split("/"),root,found,directories);
 return Object.freeze(directories?[...found,...directories]:found);
}

/** 🦀️ The source files a cargo-owned generator reads: its own crate and every crate of its path-dependency closure, each as the exact module file set the build graph derives (`cargoSourceInputs`), so a source that a crate pulls in from outside its folder counts. Empty when the owner is no cargo crate. */
export async function cargoGeneratorSourcesV1(root:string,owner:string):Promise<readonly string[]>{
 const crate=resolve(root,owner);
 if(!existsSync(join(crate,"Cargo.toml")))return [];
 const {cacheInternals:native}=await import("../../🕸️graph/📥️inference/🟨️.mjs");
 const roots=native.nativeDependencyRoots(crate,root,false),files=new Set<string>(),facts=new Map<string,unknown>();
 for(const path of roots){
  files.add(resolve(root,path,"Cargo.toml"));
  for(const file of native.cargoSourceInputs(path,root,facts,false,false)??[])files.add(resolve(root,file.replace("{workspaceRoot}/","")));
 }
 return Object.freeze([...files]);
}

const oldestNewest=(path:string,found:{oldest:number;newest:number;count:number}):void=>{
 let status;try{status=statSync(path);}catch{return;}
 if(status.isDirectory()){for(const entry of readdirSync(path))oldestNewest(join(path,entry),found);return;}
 found.count++;found.oldest=Math.min(found.oldest,status.mtimeMs);found.newest=Math.max(found.newest,status.mtimeMs);
};

/** ⏳️ The generator contracts whose outputs are older than the newest of their inputs, declared patterns and, for a cargo-owned generator, the sources it reads; `asked` holds, per target, the newest input time an owner was already asked about, so an owner that found nothing to regenerate is not asked again until an input moves. */
export async function typecheckStaleTargetsV1(root:string,index:Pick<GeneratedInputIndexV1,"contracts"|"sourcesOf">,asked:Readonly<Record<string,number>>={}):Promise<readonly Readonly<{target:string;newestInput:number}>[]>{
 const rows:{target:string;newestInput:number}[]=[];
 for(const row of index.contracts){
  const outputs={oldest:Infinity,newest:0,count:0};
  for(const output of row.roots)oldestNewest(resolve(root,output),outputs);
  if(outputs.count===0)continue;
  let files:readonly string[];
  try{files=index.sourcesOf!==undefined?await index.sourcesOf(root,row):[...typecheckPatternFilesV1(root,row.inputs??[],true),...row.owner===undefined?[]:await cargoGeneratorSourcesV1(root,row.owner)];}catch{continue;}
  let newestInput=0;
  for(const file of files){try{newestInput=Math.max(newestInput,statSync(file).mtimeMs);}catch{}}
  if(newestInput>outputs.oldest&&(asked[row.target]??0)<newestInput)rows.push({target:row.target,newestInput});
 }
 return Object.freeze(rows.sort((left,right)=>left.target<right.target?-1:left.target>right.target?1:0));
}

const ownerReceipts="generated-asked.sqlite";

/** 📒️ Reads the latest settled input time for each generator from the machine cache. */
export function readAskedOwnersV1(directory:string):Readonly<Record<string,number>>{
 const file=join(directory,ownerReceipts);
 if(!existsSync(file))return {};
 let db:SqliteDatabaseV1|undefined;
 try{
  db=new SqliteDatabaseV1(file,{readonly:true});
  db.exec("PRAGMA busy_timeout=1000");
  const rows=db.query<{target:string;stamp:number},[]>("SELECT target, stamp FROM settled ORDER BY target").all();
  return Object.fromEntries(rows.map(row=>[row.target,row.stamp]));
 }catch{return {};}finally{db?.close();}
}

/** 🧾️ Settles a batch atomically and preserves any newer observation already recorded by another invocation. */
export function writeAskedOwnersV1(directory:string,rows:readonly Readonly<{target:string;newestInput:number}>[]):void{
 if(!rows.length)return;
 let db:SqliteDatabaseV1|undefined;
 try{
  mkdirSync(directory,{recursive:true});
  db=new SqliteDatabaseV1(join(directory,ownerReceipts));
  db.exec("PRAGMA busy_timeout=1000; CREATE TABLE IF NOT EXISTS settled(target TEXT PRIMARY KEY, stamp REAL NOT NULL) WITHOUT ROWID");
  const settle=db.query("INSERT INTO settled(target,stamp) VALUES(?,?) ON CONFLICT(target) DO UPDATE SET stamp=excluded.stamp WHERE excluded.stamp>settled.stamp");
  db.transaction(()=>{
   for(const row of rows)settle.run(row.target,row.newestInput);
  })();
 }catch{return;}finally{db?.close();}
}

/** 📚️ Maps the compiler's listed files to their generated owners and limits the freshness check to those files. */
export function typecheckProgramOutputsV1(root:string,listing:string,contracts:readonly GeneratorContractRowV1[]):readonly GeneratorContractRowV1[]{
 const base=resolve(root),read=new Set<string>();
 for(const line of listing.split(/\r?\n/u)){
  if(!isAbsolute(line))continue;
  const path=posixPath(relative(base,line));
  if(path&&path!==".."&&!path.startsWith("../")&&!isAbsolute(path))read.add(path);
 }
 const files=[...read].sort();
 return Object.freeze(contracts.flatMap(row=>{
  const roots=files.filter(path=>row.roots.some(output=>path===output||path.startsWith(output+"/")));
  return roots.length?[{...row,roots}]:[];
 }));
}
