import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";
import{createHash}from"node:crypto";
import{readInventoryRecordLeanV1}from"../../📥️inputs/🪶️lean-inventory/🟨️.mjs";
import{mkdir,mkdtemp,readFile,readdir,rm,writeFile}from"node:fs/promises";
import{tmpdir}from"node:os";
import{brotliDecompressSync}from"node:zlib";
import{join}from"node:path";

const KEY=/^[a-f0-9]{64}$/u,BATCH=64,TOKEN=/(?<![A-Za-z0-9_])SEMIO_(SOURCE_CLOSURE|CARGO_LOCK)_([a-f0-9]{64})(?![A-Za-z0-9_])/gu;
export const CLOSURE_NAMESPACES_V1=Object.freeze({SOURCE_CLOSURE:"build-input-closures",CARGO_LOCK:"build-lock-closures"});
export const CLOSURE_POLICY_V1=Object.freeze({maximumLeafBytes:16777216,concurrency:8,fragments:"f",maximumMissing:4096});

const recordsOf=async(root)=>{
 const folders=[join(root,"derived-nodes","n"),join(root,"inference","np")],base=join(root,"inference","selections");
 for(const id of await readdir(base).catch(()=>[]))folders.push(join(base,id,"np"));
 return folders;
};
const mentions=async(path,key)=>{
 const bytes=await readFile(path).catch(()=>undefined);if(!bytes)return false;
 let text;try{text=brotliDecompressSync(bytes).toString("utf8");}catch{text=bytes.toString("latin1");}
 return text.includes(key);
};

/** 🩹️ Repairs the stale references to a build input closure leaf that no longer exists: removes every project inference record (`inference/selections/<id>/np`, with its fleet marker) and derived node record (`derived-nodes/n`) of the graph image `root` whose text names the leaf key, so the next build recomputes them and republishes the leaf. A removed record is only a miss; nothing else is touched. Answers the number of records removed. */
export async function purgeClosureReferencesV1({root,key,dryRun=false,cancelled=()=>false}){
 if(typeof key!=="string"||!KEY.test(key))throw refuseBuildV1("invalid","graph.closed-closure-key-required");
 let removed=0;
 for(const folder of await recordsOf(root)){
  const names=(await readdir(folder).catch(()=>[])).filter(name=>!name.endsWith(".fleet")&&!name.endsWith(".tmp"));
  for(let at=0;at<names.length;at+=BATCH){
   if(cancelled())return removed;
   await Promise.all(names.slice(at,at+BATCH).map(async name=>{
    if(!await mentions(join(folder,name),key))return;
    removed++;if(dryRun)return;
    await rm(join(folder,name),{force:true});await rm(join(folder,name+".fleet"),{force:true});
   }));
  }
 }
 return removed;
}

/** 🧭️ The closure leaves a text names: `SEMIO_SOURCE_CLOSURE_<sha256>` and `SEMIO_CARGO_LOCK_<sha256>` tokens, as namespace and key, each once. */
export function closureReferencesOfTextV1(text){return new Map(closureReferencePairsOfTextV1(text));}

/** 🪢 Iterates exact tokens without collapsing equal digests in different closure namespaces. */
export function* closureReferencePairsOfTextV1(text){
 for(const match of text.matchAll(TOKEN))yield[match[2],CLOSURE_NAMESPACES_V1[match[1]]];
}

/** 🧺️ Merges absent closure leaves into one row per namespace and key, the projects that name a leaf united and sorted, at most {@link CLOSURE_POLICY_V1}.maximumMissing rows (the leaves beyond it show in the next pass, which finds fewer). */
export function mergeMissingClosuresV1(rows){
 const merged=new Map();
 for(const{namespace,key,projects=[]}of rows){
  const id=namespace+"/"+key,row=merged.get(id)??(merged.size<CLOSURE_POLICY_V1.maximumMissing?merged.set(id,{namespace,key,projects:new Set()}).get(id):undefined);
  if(row)for(const name of projects)row.projects.add(name);
 }
 return[...merged.values()].map(row=>({namespace:row.namespace,key:row.key,projects:[...row.projects].sort()}));
}

/** 🚫️ The one failure of every absent closure leaf one pass found: not an ENOENT (the code is `closure-missing`), it carries all the leaves (`missingClosures`: namespace, key and the projects that name each), the first one again as `missingClosure`, `missingNamespace` and `missingProjects`, and the load answers it by obtaining the leaves or re-deriving those projects, all in one round; `texts` (English and German) is the sentence the CLI boundary renders as a typed refusal. */
export function closureMissingSetErrorV1(missing,cause,texts){
 const rows=mergeMissingClosuresV1(missing),[first]=rows;
 if(!first)throw refuseBuildV1("invalid","graph.at-least-one-missing-closure-leaf-required");
 return Object.assign(new Error("closure-missing:"+first.key+" "+first.namespace+" leaf is not on this machine"+(rows.length>1?" (and "+(rows.length-1)+" more)":""),cause===undefined?undefined:{cause}),{code:"closure-missing",missingClosure:first.key,missingNamespace:first.namespace,missingProjects:first.projects,missingClosures:rows,...texts?{texts:Object.freeze({en:texts.en,de:texts.de})}:{}});
}

/** 🚫️ The failure of one absent closure leaf: {@link closureMissingSetErrorV1} of a single row. */
export function closureMissingErrorV1({namespace,key,projects=[],cause}){return closureMissingSetErrorV1([{namespace,key,projects}],cause);}

/** 🗄️ Whether the leaf is on this machine and its bytes are the bytes its name addresses (the lean inventory verification); an absent, torn or corrupt leaf is not present, so it is fetched again. */
export function closureLeafPresentV1(directory,key,maximumBytes=CLOSURE_POLICY_V1.maximumLeafBytes){
 try{readInventoryRecordLeanV1(directory,key,maximumBytes);return true;}catch{return false;}
}

/** 🧲️ Obtains one closure leaf, the only way a leaf that is not on this machine comes back: on this machine already (`present`), else fetched from the fleet cache, verified against its name (the key is the sha256 of its bytes) and bounded, and written by `put` (`refetched`), else `missing`. A fetch that fails, times out or returns other bytes is `missing`. A strict caller may verify held bytes before and after writing. */
export async function obtainClosureLeafV1({directory,namespace,key,fetch,put,signal,verify,maximumBytes=CLOSURE_POLICY_V1.maximumLeafBytes}){
 if(typeof key!=="string"||!KEY.test(key))throw refuseBuildV1("invalid","graph.closed-closure-key-required");
 if(verify?await verify(namespace,key):closureLeafPresentV1(directory(namespace),key,maximumBytes))return"present";
 if(!fetch||!put||signal?.aborted)return"missing";
 try{
  const bytes=await fetch(namespace,key,signal);
  if(!bytes||bytes.length<1||bytes.length>maximumBytes||createHash("sha256").update(bytes).digest("hex")!==key)return"missing";
  await put(namespace,key,bytes);
  const present=verify?await verify(namespace,key):closureLeafPresentV1(directory(namespace),key,maximumBytes);
  return present?"refetched":"missing";
 }catch{return"missing";}
}

/** 📖️ Reads one closure leaf through `read`; an absent leaf is first obtained (`obtain`) and read again, and stays a typed {@link closureMissingErrorV1} (`projects` may be a function, asked only on a miss), never an ENOENT. */
export async function readClosureLeafV1({namespace,key,read,obtain,projects}){
 try{return read();}
 catch(error){
  if(error?.code!=="ENOENT")throw error;
  if(obtain&&await obtain(namespace,key)!=="missing")try{return await read();}catch(again){if(again?.code!=="ENOENT")throw again;}
  throw closureMissingErrorV1({namespace,key,projects:typeof projects==="function"?projects():projects,cause:error});
 }
}

/** 📚️ Reads one closure leaf inside a pass over many: the leaf, or `undefined` after noting the absence in `absent` (any other failure stops the pass), so the pass reads on and fails once, with {@link closureMissingSetErrorV1} of every absent leaf. */
export async function readClosureLeafOfPassV1({absent,namespace,key,read,projects}){
 try{return await readClosureLeafV1({namespace,key,read,projects});}
 catch(error){
  if(error?.code!=="closure-missing")throw error;
  absent.push({namespace,key,projects:error.missingProjects??[]});
  return undefined;
 }
}

/** 🩹️ The closure leaves a set of generation fragments name, each with the fragments that name it: `read(name)` answers the brotli bytes of fragment `name` (or nothing), `memo` remembers the leaves of fragments seen before (a fragment is content addressed, so its leaves never change). */
export async function closuresOfFragmentsV1({names,read,memo=new Map(),concurrency=CLOSURE_POLICY_V1.concurrency,cancelled=()=>false}){
 const named=new Map();let next=0;
 await Promise.all(Array.from({length:Math.min(concurrency,names.length)},async()=>{
  while(next<names.length&&!cancelled()){
   const name=names[next++];let leaves=memo.get(name);
   if(!leaves){
    const bytes=await read(name);if(!bytes)continue;
    let text;try{text=brotliDecompressSync(bytes).toString("utf8");}catch{text=Buffer.from(bytes).toString("latin1");}
    leaves=[...closureReferencesOfTextV1(text)];memo.set(name,leaves);
   }
   for(const[key,namespace]of leaves){const row=named.get(key)??named.set(key,{namespace,fragments:new Set()}).get(key);row.fragments.add(name);}
  }
 }));
 return named;
}

/** 👥️ The owners that name each leaf of `named`, from the owner table of a manifest (`owners[name].fragment`). */
export function closureOwnersV1(named,owners){
 const byFragment=new Map();
 for(const[name,row]of Object.entries(owners)){const list=byFragment.get(row.fragment)??byFragment.set(row.fragment,[]).get(row.fragment);list.push(name);}
 return new Map([...named].map(([key,row])=>[key,{namespace:row.namespace,projects:[...row.fragments].flatMap(fragment=>byFragment.get(fragment)??[]).sort()}]));
}

/** 📣️ The one log line of a leaf that was not on this machine. */
export function closureMissingLineV1({key,count,outcome}){return`[graph] closure-missing ${key} named by ${count} projects: ${outcome}`;}

/** 🧰️ Settles one absent closure leaf inside a request: the leaf is obtained (`refetched`), else the projects that name it are marked stale by removing their records (`purge`) so the normal inference path derives them again (`re-derived`, or `asked of the fleet` when `heavy(projects)` says the fleet must derive them). Logs the line. */
export async function settleClosureLeafV1({key,namespace,projects=[],obtain,purge,heavy,say=line=>process.stderr.write(line+"\n")}){
 const outcome=await obtain(namespace,key);
 let result;
 if(outcome==="present"||outcome==="refetched")result="refetched";
 else{await purge(key);result=heavy&&projects.length&&await heavy(projects)?"asked of the fleet":"re-derived";}
 say(closureMissingLineV1({key,count:projects.length,outcome:result}));
 return result;
}

/** 💾️ Writes a verified leaf under the writer custody of the graph store through the content addressed adoption (`adoptStagedGraphLeavesV1`), staged outside the worktree. */
export function closureLeafPutterV1(workspaceRoot){
 return async(namespace,key,bytes)=>{
  const{adoptStagedGraphLeavesV1}=await import("../../📥️inputs/🟨️.mjs"),staging=await mkdtemp(join(tmpdir(),"semio-closure-"));
  try{await mkdir(join(staging,namespace),{recursive:true});await writeFile(join(staging,namespace,key+".json"),bytes);adoptStagedGraphLeavesV1(workspaceRoot,staging,[namespace+"/"+key+".json"]);}
  finally{await rm(staging,{recursive:true,force:true});}
 };
}
