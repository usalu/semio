import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,realpathSync,renameSync,statSync,writeFileSync} from "node:fs";
import {createRequire} from "node:module";
import {dirname,join,relative,resolve,sep} from "node:path";
import {machinePathV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import type {TestFileVitestLoadV1,TestFileVitestSelectionV1} from "../🟦️.ts";

/** 🧠️ How a cached Vitest selection is keyed and bounded: the closure of source files a config pulls in (read from its import statements) is capped, the lock file pins every package outside the checkout. */
export type TestFileSelectionCachePolicyV1=Readonly<{directory:string[];lockFile:string;maximumFiles:number;version:number}>;
/** 🎛️ What the cache touches: the file system is real, tests replace the clock-free parts. */
export type TestFileSelectionCachePortsV1=Readonly<{environment?:NodeJS.ProcessEnv;policy?:TestFileSelectionCachePolicyV1}>;

const defaults:TestFileSelectionCachePolicyV1=Object.freeze({directory:[".cache","vitest-selection"],lockFile:"bun.lock",maximumFiles:4000,version:4});
const specifier=/(?:\bfrom|\bimport)\s*\(?\s*["']([^"'\n]+)["']/gu,extensions=["",".ts",".tsx",".mts",".js",".mjs","/🟦️.ts","/index.ts"];
const environmentRead=/\bprocess\s*(?:\?\.|\.)\s*env\b(?:\s*(?:\?\.|\.)\s*([A-Za-z_$][\w$]*)|\s*(?:\?\.\s*)?\[\s*["']([^"'\r\n\\]+)["']\s*\])?/gu;
const isFile=(path:string):boolean=>{try{return statSync(path).isFile();}catch{return false;}};
const digest=(parts:readonly string[]):string=>parts.reduce((hash,part)=>hash.update(part).update("\0"),createHash("sha256")).digest("hex");
const insideOf=(root:string,path:string):boolean=>!relative(root,path).startsWith("..")&&!relative(root,path).split(sep).includes("node_modules");

/** 🔭️ Resolves one import of a config file to the file it names, inside the checkout; a package outside the checkout and a built-in need no entry (the lock file pins them), an import that resolves nowhere is kept by name so a later change of the answer changes the key. */
export function testFileSelectionImportV1(root:string,from:string,name:string):string|undefined{
 if(name.startsWith("node:"))return undefined;
 if(name.startsWith(".")){for(const extension of extensions){const path=resolve(dirname(from),name+extension);if(isFile(path))return path;}return "?"+name;}
 try{const path=realpathSync(createRequire(from).resolve(name));return insideOf(root,path)?path:undefined;}catch{return "?"+name;}
}

/** 🧬️ The key of one config: its content and the content of every checkout file it imports, transitively, the lock file and the test level; nothing when the closure exceeds the cap (the config is then always loaded). */
export function testFileSelectionKeyV1(root:string,config:string,environment:NodeJS.ProcessEnv,rules:TestFileSelectionCachePolicyV1=defaults,project:string=dirname(config)):string|undefined{
 const seen=new Map<string,string>(),queue=[realpathSync(config)],names=new Set(["SEMIO_TEST_LEVEL"]);
 let wholeEnvironment=false;
 for(let path=queue.pop();path!==undefined;path=queue.pop()){
  if(path.startsWith("?")){seen.set(path,"");continue;}
  if(seen.has(path))continue;
  if(seen.size>=rules.maximumFiles)return undefined;
  const text=readFileSync(path,"utf8");seen.set(path,digest([text]));
  for(const match of text.matchAll(environmentRead)){
   const name=match[1]??match[2];
   if(name===undefined)wholeEnvironment=true;else names.add(name);
  }
  for(const match of text.matchAll(specifier)){const next=testFileSelectionImportV1(root,path,match[1]!);if(next!==undefined&&!seen.has(next))queue.push(next);}
 }
 const lock=existsSync(join(root,rules.lockFile))?digest([readFileSync(join(root,rules.lockFile),"utf8")]):"";
 return digest([String(rules.version),relative(root,project),relative(root,config),JSON.stringify((wholeEnvironment?Object.keys(environment):[...names]).sort().map(name=>[name,environment[name]??null])),lock,...[...seen].sort(([a],[b])=>a<b?-1:1).flatMap(([path,hash])=>[path.startsWith("?")?path:relative(root,path),hash])]);
}

const readEntry=(path:string):TestFileVitestSelectionV1|undefined=>{
 try{
  const row=JSON.parse(readFileSync(path,"utf8")) as TestFileVitestSelectionV1;
  return typeof row.root==="string"&&Array.isArray(row.include)&&(row.includeSource===undefined||Array.isArray(row.includeSource))&&Array.isArray(row.exclude)&&["node","dom","browser"].includes(row.environment)?Object.freeze(row):undefined;
 }catch{return undefined;}
};

/** 💾️ Wraps a config loader with a persistent cache of what the config selects: loading a config imports its whole build toolchain (minutes on a loaded machine), the answer only changes when the config or a file it imports changes. A cache that cannot be read or written is no cache; a failed load is never stored.
 * @see ../🟦️.ts */
export function cachedTestFileVitestLoadV1(load:TestFileVitestLoadV1,ports:TestFileSelectionCachePortsV1={}):TestFileVitestLoadV1{
 const environment=ports.environment??process.env,rules=ports.policy??defaults;
 return async(checkout,project,config)=>{
  let key:string|undefined;
  try{key=testFileSelectionKeyV1(checkout,resolve(checkout,project,config),environment,rules,resolve(checkout,project));}catch{key=undefined;}
  const path=key===undefined?undefined:machinePathV1(checkout,...rules.directory,key+".json"),hit=path===undefined?undefined:readEntry(path);
  if(hit!==undefined)return hit;
  const selection=await load(checkout,project,config);
  if(path!==undefined)try{mkdirSync(dirname(path),{recursive:true});const part=path+"."+process.pid+".part";writeFileSync(part,JSON.stringify(selection));renameSync(part,path);}catch{}
  return selection;
 };
}
