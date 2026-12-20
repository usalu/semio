import {createHash} from "node:crypto";
import {readdir,readFile,stat} from "node:fs/promises";
import {dirname,join,relative,resolve,sep} from "node:path";

/** 🧾️ One failure kind of the health record, counted with the time of its last occurrence. */
export type FailureSummaryV1=Readonly<{kind:string;count:number;lastMs:number}>;

const sourceNames=new Set(["🟦️.ts","📜️script.ts"]),testsDirectory="🧪️tests";
const specifier=/\bfrom\s*["']([^"']+)["']|\bimport\s*\(\s*["']([^"']+)["']|\bimport\s*["']([^"']+)["']/gu;
const staticSpecifier=/^[ \t]*(?:import|export)(?:\s+(?!type\b)|\s*(?=[{*]))[^"';]*?\bfrom\s*["']([^"']+)["']|^[ \t]*import\s*["']([^"']+)["']/gmu;
const commentBlock=/^[ \t]*\/\*[\s\S]*?\*\//gmu,commentLine=/^[ \t]*\/\/.*$/gmu;
const readSpecifier=/\bnew\s+URL\(\s*["'](\.{1,2}\/[^"'`$]+)["']\s*[,)]/gu;
const bytewise=(left:string,right:string):number=>Buffer.compare(Buffer.from(left),Buffer.from(right));
const posix=(path:string):string=>path.split(sep).join("/");
const gone=(error:unknown):boolean=>(error as {code?:string}).code==="ENOENT";

/** 🚶️ Collects the files below `directory` that `keep` accepts, as `/` paths relative to it, without tests and installed packages. */
export async function walkSourcesV1(directory:string,prefix:string,into:string[],keep:(name:string,isDirectory:boolean)=>boolean):Promise<void>{
 for(const entry of await readdir(directory,{withFileTypes:true})){
  if(entry.name===testsDirectory||entry.name==="node_modules")continue;
  const path=prefix===""?entry.name:`${prefix}/${entry.name}`;
  if(entry.isDirectory())await walkSourcesV1(join(directory,entry.name),path,into,keep);
  else if(entry.isFile()&&keep(entry.name,false))into.push(path);
 }
}

/** 📍️ The path of the module below a worktree: the topology names the scripts of its sidecars relative to the worktree. */
export const moduleWorktreePathV1="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree";

/** 🧷️ The scripts of the sidecars that run from the code the daemon runs (`root: "code"` in `🗺️topology/🔣️.json` of `root`) and lie in the module, as `/` paths relative to `root`: they are started by path, never imported, so they are named here to be part of the code. */
export async function codeSidecarScriptsV1(root:string):Promise<string[]>{
 let topology:{sidecars?:{children?:readonly {script?:unknown;root?:unknown}[]}};
 try{topology=JSON.parse(await readFile(join(root,"🗺️topology","🔣️.json"),"utf8"));}catch(error){if(gone(error))return [];throw error;}
 const prefix=`${moduleWorktreePathV1}/`,found:string[]=[];
 for(const child of topology.sidecars?.children??[]){
  if(child.root!=="code"||typeof child.script!=="string"||!child.script.startsWith(prefix))continue;
  const path=child.script.slice(prefix.length);
  if((await stat(join(root,...path.split("/"))).catch(()=>undefined))?.isFile()===true)found.push(path);
 }
 return found;
}

/** 🧬️ The source files of the module that make up its code: every `🟦️.ts` and `📜️script.ts` below `root`, tests excluded, and the scripts of its code sidecars (`codeSidecarScriptsV1`), as sorted `/` paths relative to `root`. */
export async function moduleSourcesV1(root:string):Promise<string[]>{
 const found:string[]=[];
 await walkSourcesV1(root,"",found,name=>sourceNames.has(name));
 return [...new Set([...found,...await codeSidecarScriptsV1(root)])].sort(bytewise);
}

/** 🕸️ The files the module sources import beyond themselves , directly or through each other, as sorted `/` paths relative to `root` (outside the module they start with `..`): TypeScript sources, JSON schemas and catalogues. Only relative specifiers are followed, because the module has no other kind of runtime import. */
export async function importClosureV1(root:string,sources:readonly string[],missing?:{path:string;target:string}[]):Promise<string[]>{
 const own=new Set(sources),extra:string[]=[],scheduled=new Set(sources.map(path=>resolve(root,...path.split("/")))),queue=[...scheduled];
 for(let index=0;index<queue.length;index++){
  const file=queue[index]!;
  const path=posix(relative(root,file));
  if(!own.has(path))extra.push(path);
  if(!file.endsWith(".ts")&&!file.endsWith(".js")&&!file.endsWith(".mjs"))continue;
  let text:string;
  try{text=await readFile(file,"utf8");}catch(error){if(gone(error)){if(!own.has(path))extra.pop();continue;}throw error;}
  for(const match of text.matchAll(specifier)){
   const name=match[1]??match[2]??match[3]!;
   if(!name.startsWith("."))continue;
   const target=resolve(dirname(file),name);
   if(scheduled.has(target))continue;
   const info=await stat(target).catch(()=>undefined);
   if(info?.isFile()){scheduled.add(target);queue.push(target);}
  }
 }
 return extra.sort(bytewise);
}

/** 🕳️ The files that the code a daemon starts from (`entries`, `/` paths relative to `root`) imports statically (`from "./x"`, `import "./x"`, never a type-only or a dynamic import: those are optional or load later) and that are not there, as `{path,target}` rows relative to `root`: a tree with such a hole fails at its first import on every machine that runs it, so it is no code to seal. The static closure is a few hundred files, the all-imports closure of `importClosureV1` thousands that include lazy ones.
 * @see ../../🔁️replica/🥾️entry/🟨️.mjs `sealedMissingImportsV1` (the same rule on a sealed code) */
export async function missingStaticImportsV1(root:string,entries:readonly string[]):Promise<{path:string;target:string}[]>{
 const seen=new Set<string>(),queue=entries.map(path=>resolve(root,...path.split("/"))),missing:{path:string;target:string}[]=[];
 while(queue.length>0){
  const file=queue.pop()!;
  if(seen.has(file))continue;
  seen.add(file);
  if(!file.endsWith(".ts")&&!file.endsWith(".js")&&!file.endsWith(".mjs"))continue;
  const text=await readFile(file,"utf8").catch(()=>undefined);
  if(text===undefined)continue;
  for(const match of text.matchAll(staticSpecifier)){
   const name=match[1]??match[2]!;
   if(!name.startsWith("."))continue;
   const target=resolve(dirname(file),name);
   if((await stat(target).catch(()=>undefined))?.isFile())queue.push(target);else missing.push({path:posix(relative(root,file)),target:posix(relative(root,target))});
  }
 }
 return missing;
}

/** 🕳️ One file that the code of a role needs and the tree does not hold: `path` is the file that names it (empty for an entry), `target` the missing file, both relative to `root`, and `kind` says whether a static import or a literal `new URL("./x.json", …)` read names it. */
export type SealHoleV1=Readonly<{path:string;target:string;kind:"import"|"read"}>;

/** 🕸️ The closure of the code of a role: the files it can load, `files`, and the files it needs and the tree lacks, `holes`. */
export type RoleClosureV1=Readonly<{files:readonly string[];holes:readonly SealHoleV1[]}>;

/** 🧭️ The closure of the code that a sidecar role runs (`entries`, `/` paths relative to `root`): every relative import that exists (static, dynamic and type-only) and every literal relative `new URL("./x.json", …)` read with one of `extensions` that exists, followed through the code files among them, as sorted `/` paths relative to `root`. A static import and a literal read that name a file the tree does not hold, and an entry the tree does not hold, are holes: such a role fails at its first import or its first read, so a tree with a hole is no place to run it from. Dynamic and type-only imports of absent files are optional and no hole, and so is a hole of a file that only an optional import reaches (it is carried when it exists); comments are not read and the tests directories are not entered. Rule: `SealRolesPolicy` of the resilience schema.
 * @see ../🧪️tests/🟦️.ts @see ../🧪️tests/🐍️.py @see ../../🩺️attest/🧬️code/🦀️.rs `role_closure` (the Rust twin) */
export async function roleClosureV1(root:string,entries:readonly string[],extensions:readonly string[]):Promise<RoleClosureV1>{
 const scanned=new Map<string,Readonly<{required:Set<string>;reads:Set<string>;optional:Set<string>}>|null|undefined>();
 const scan=async(file:string):Promise<Readonly<{required:Set<string>;reads:Set<string>;optional:Set<string>}>|null|undefined>=>{
  if(scanned.has(file))return scanned.get(file);
  const code=file.endsWith(".ts")||file.endsWith(".js")||file.endsWith(".mjs");
  let text=(await stat(file).catch(()=>undefined))?.isFile()===true?(code?await readFile(file,"utf8").catch(()=>undefined):""):undefined,found:Readonly<{required:Set<string>;reads:Set<string>;optional:Set<string>}>|null|undefined;
  if(text===undefined)found=undefined;
  else{
   const required=new Set<string>(),reads=new Set<string>(),optional=new Set<string>();
   text=text.replace(commentBlock,"").replace(commentLine,"");
   if(code){
    for(const match of text.matchAll(staticSpecifier)){const name=match[1]??match[2]!;if(name.startsWith("."))required.add(resolve(dirname(file),name));}
    for(const match of text.matchAll(readSpecifier)){const name=match[1]!;if(extensions.some(extension=>name.endsWith(extension)))reads.add(resolve(dirname(file),name));}
    for(const match of text.matchAll(specifier)){const name=match[1]??match[2]??match[3]!;if(name.startsWith("."))optional.add(resolve(dirname(file),name));}
   }
   found={required,reads,optional};
  }
  scanned.set(file,found);
  return found;
 };
 const relativePath=(file:string):string=>posix(relative(root,file)),skipped=(file:string):boolean=>relativePath(file).split("/").includes(testsDirectory);
 const needed=new Set<string>(),holes:SealHoleV1[]=[],queue:{file:string;from:string}[]=entries.map(path=>({file:resolve(root,...path.split("/")),from:""}));
 for(let index=0;index<queue.length;index++){
  const {file,from}=queue[index]!;
  if(needed.has(file))continue;
  const found=await scan(file);
  if(found===undefined){holes.push({path:from,target:relativePath(file),kind:"import"});continue;}
  needed.add(file);
  const path=relativePath(file);
  for(const target of new Set([...found.required,...found.reads])){
   if(needed.has(target)||skipped(target))continue;
   if(await scan(target)!==undefined)queue.push({file:target,from:path});
   else holes.push({path,target:relativePath(target),kind:found.required.has(target)?"import":"read"});
  }
 }
 const carried=new Set(needed),more=[...needed];
 for(let index=0;index<more.length;index++){
  const found=await scan(more[index]!);
  if(found===null||found===undefined)continue;
  for(const target of new Set([...found.required,...found.reads,...found.optional])){
   if(carried.has(target)||skipped(target)||await scan(target)===undefined)continue;
   carried.add(target);more.push(target);
  }
 }
 return {files:[...carried].map(relativePath).sort(bytewise),holes:holes.sort((left,right)=>bytewise(left.path,right.path)||bytewise(left.target,right.target))};
}

/** 🧮️ The files that the code a daemon starts from (`entries`, `/` paths relative to `root`) imports statically, the entries included, as sorted `/` paths relative to `root` (outside the module they start with `..`): TypeScript and JavaScript sources and the JSON files they import. The rule is that of `missingStaticImportsV1`; a file that is not there is left out.
 * @see ../../🔁️replica/🧪️tests/🔒️boot-schema-reads.test.ts the law that walks it */
export async function staticImportClosureV1(root:string,entries:readonly string[]):Promise<string[]>{
 const seen=new Set<string>(),queue=entries.map(path=>resolve(root,...path.split("/")));
 while(queue.length>0){
  const file=queue.pop()!;
  if(seen.has(file))continue;
  if(!(await stat(file).catch(()=>undefined))?.isFile())continue;
  seen.add(file);
  if(!file.endsWith(".ts")&&!file.endsWith(".js")&&!file.endsWith(".mjs"))continue;
  const text=await readFile(file,"utf8").catch(()=>undefined);
  if(text===undefined)continue;
  for(const match of text.matchAll(staticSpecifier)){
   const name=match[1]??match[2]!;
   if(name.startsWith("."))queue.push(resolve(dirname(file),name));
  }
 }
 return [...seen].map(file=>posix(relative(root,file))).sort(bytewise);
}

/** 🎲️ The deterministic restart delay of one origin for one code digest in `[0, span)` milliseconds: the first four bytes of `sha256(originId \0 digest)` as an unsigned big-endian integer modulo `span`, so that a whole fleet never restarts in the same seconds and a machine always waits the same time for the same change. */
export function restartJitterMillisecondsV1(originId:string,digest:string,span:number=60_000):number{
 if(span<=0)return 0;
 return createHash("sha256").update(`${originId}\0${digest}`).digest().readUInt32BE(0)%span;
}

/** 🚧️ Raised instead of issuing a store call while an earlier store call is still stuck or has not returned within its deadline. */
export class StoreStalledV1 extends Error{constructor(){super("Store call refused: an earlier store call did not return within its deadline");this.name="StoreStalledV1";}}

/** ⏱️ Runs `work` with a deadline and an abort: a call that has not returned after `milliseconds` (`Infinity`: never) ends the wait with `StoreStalledV1`, an aborted `signal` ends it with the reason of the abort. A blocking call of a hard network mount or of a folder that waits for consent cannot be cancelled, so the call is left behind in its worker thread and its late result or error is dropped; the caller never waits for it.
 * @see ../../🔁️replica/🟦️.ts `openReplicaV1` bounds every store read of the open with it */
export async function withinDeadlineV1<T>(work:()=>Promise<T>,milliseconds:number,signal?:AbortSignal):Promise<T>{
 let timer:ReturnType<typeof setTimeout>|undefined,relay:(()=>void)|undefined;
 try{
  signal?.throwIfAborted();
  return await Promise.race([
   Promise.resolve().then(work),
   new Promise<never>((_,fail)=>{
    if(Number.isFinite(milliseconds))timer=setTimeout(()=>{fail(new StoreStalledV1());},milliseconds);
    relay=():void=>{fail(signal?.reason);};
    signal?.addEventListener("abort",relay,{once:true});
   })
  ]);
 }finally{
  clearTimeout(timer);
  if(relay!==undefined)signal?.removeEventListener("abort",relay);
 }
}
