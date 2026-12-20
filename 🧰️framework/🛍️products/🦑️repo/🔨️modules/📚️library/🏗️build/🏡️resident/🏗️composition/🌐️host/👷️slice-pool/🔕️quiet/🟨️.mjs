/** 🔕️ The quiet gate of a slice worker restart: a worker that ended because the build tool's own code changed under it (a pinned implementation drift, a changed module-load authority) is started again only after that code has been unchanged for a quiet period, so a burst of edits restarts a load once instead of once per edit, and the new worker never loads a module a peer is still writing.
 * @see ../🟨️.mjs `createSlicePoolV1`
 * @see ../../../../../👁️observation/🟨️.mjs `staleSourceFactsErrorV1` */
import {execFileSync} from "node:child_process";
import {lstatSync,realpathSync} from "node:fs";
import {basename,dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import formatStampSchema from "../../../../../🧷️format-stamps/🧬️schema/🔣️.json" with {type:"json"};

const DRIFT_MARKERS_V1=["restart required","restart the owned build invocation","BUILD_AUTHORITY_CHANGED"];

/** 🧭️ The absolute paths a worker's restart cause names as changed implementation: the `kind:path` rows of a stale implementation and the `path` of a pinned drift; nothing for any other cause. */
export function implementationDriftPathsV1(cause){
 const text=String(cause??""),found=new Set();
 if(!DRIFT_MARKERS_V1.some(marker=>text.includes(marker)))return[];
 for(const match of text.matchAll(/\b[a-z][A-Za-z]*:((?:\/|[A-Za-z]:\\)[^\s,()"]+)/gu))found.add(match[1].replace(/[.;:]+$/u,""));
 for(const match of text.matchAll(/"path":"((?:\/|[A-Za-z]:\\\\)[^"]+)"/gu))found.add(match[1].replaceAll("\\\\","\\"));
 return[...found].sort();
}

/** 📍️ The last change of each path in wall-clock milliseconds: its status change time, which this machine's kernel sets for every write, rename and replica copy (a modification time may be carried over by a copy); `undefined` for a path that is gone. */
export function implementationStampsV1(paths,stat=lstatSync){
 return new Map([...paths].map(path=>{try{return[path,stat(path).ctimeMs];}catch{return[path,undefined];}}));
}

/** ⚖️ Whether the code of `stamps` has been unchanged for `quietMilliseconds` at `nowMs`: the newest change decides, a change stamped after `nowMs` counts as a change now, a removed path is quiet (a module that comes back gets a new stamp). */
export function implementationQuietV1({stamps,nowMs,quietMilliseconds}){
 let newestPath,newestAt;
 for(const[path,at]of stamps)if(Number.isFinite(at)&&(newestAt===undefined||at>newestAt||at===newestAt&&path<newestPath)){newestPath=path;newestAt=at;}
 const quietForMilliseconds=newestAt===undefined?quietMilliseconds:Math.max(0,nowMs-newestAt);
 return Object.freeze({quiet:quietForMilliseconds>=quietMilliseconds,quietForMilliseconds,...newestPath===undefined?{}:{newestPath}});
}

/** 🏷️ A path as a progress line shows it: relative to the checkout when it lies inside, otherwise as it is. */
export function implementationPathShownV1(root,path){
 if(path===undefined)return"";
 const inside=typeof root==="string"&&isAbsolute(root)?relative(root,path):"..";
 return inside!==""&&inside!==".."&&!inside.startsWith(".."+sep)&&!isAbsolute(inside)?inside.split(sep).join("/"):path;
}

/** 💰️ The quiet policy of the next restart of one load, given the quiet it already waited: while the load's total budget (`totalMaximumMilliseconds`) lasts the full policy applies with its maximum cut to what is left; afterwards only the short floor (`floorMilliseconds`) is waited. Under edits that never stop, the waits of a load therefore sum to the budget instead of growing with every restart. A slice is never mixed by this: each worker pins the implementation it loaded and ends with a drift restart when it changes later, so only a worker whose pin held answers.
 * @see ./🟨️.d.mts */
export function quietBudgetV1(policy,spentMilliseconds){
 const total=policy.totalMaximumMilliseconds??Infinity,left=total-spentMilliseconds;
 if(left>0)return left>=policy.maximumMilliseconds?policy:{...policy,maximumMilliseconds:left};
 const floor=Math.min(policy.floorMilliseconds??policy.milliseconds,policy.milliseconds);
 return{milliseconds:floor,maximumMilliseconds:floor};
}

/** ⏳️ Waits until the code at `paths` has been quiet for `policy.milliseconds`, at most `policy.maximumMilliseconds`, checking every `heartbeatMilliseconds` and announcing each check through `announce(verdict,waitedMilliseconds)`; resolves the time waited, ends early when `signal` aborts. */
export async function awaitImplementationQuietV1({paths,policy,heartbeatMilliseconds,signal,announce=()=>undefined,stamps=implementationStampsV1,now=()=>Date.now()}){
 const began=now();
 for(;;){
  const at=now(),waited=at-began,verdict=implementationQuietV1({stamps:stamps(paths),nowMs:at,quietMilliseconds:policy.milliseconds});
  if(verdict.quiet||waited>=policy.maximumMilliseconds||signal?.aborted)return waited;
  announce(verdict,waited);
  const pause=Math.max(1,Math.min(heartbeatMilliseconds,policy.milliseconds-verdict.quietForMilliseconds,policy.maximumMilliseconds-waited));
  await new Promise(done=>{
   const finish=()=>{clearTimeout(timer);signal?.removeEventListener("abort",finish);done();};
   const timer=setTimeout(finish,pause);
   signal?.addEventListener("abort",finish,{once:true});
  });
 }
}

const IMPORT_MISSING_V1=formatStampSchema.$defs.Protocol.const.loadFailure.importMissing,IMPORT_MISSING_PATTERN_V1=new RegExp(IMPORT_MISSING_V1.pattern,"u");

/** 🧩️ The import a worker's restart cause says is not there (`Private Nx engine import missing: <specifier> from <importer>`, with or without the unsettled prefix): the specifier, the importing file and the path the specifier names beside it; nothing for any other cause.
 * @see ../../../../../🧷️format-stamps/🧬️schema/🔣️.json `importMissing` */
export function missingImportOfV1(cause){
 const found=IMPORT_MISSING_PATTERN_V1.exec(String(cause??"").trim());
 if(found===null||!found[1].startsWith(".")||!isAbsolute(found[2]))return undefined;
 return Object.freeze({specifier:found[1],importer:found[2],target:resolve(dirname(found[2]),found[1])});
}

const MODULE_MISSING_PATTERN_V1=/Cannot find module ['"]([^'"]+)['"] (?:imported )?from (?:['"]([^'"]+)['"]|([^'"\n]+?)\s*$)/mu;

/** 🧩️ The module a worker's restart cause says is not there (`Cannot find module '<specifier>' from '<importer>'` of Bun, `Cannot find module '<specifier>' imported from <importer>` of Node): the same record as {@link missingImportOfV1}; a package specifier or a relative importer names no file of the checkout and gives nothing.
 * @see ./🟨️.d.mts */
export function missingModuleOfV1(cause){
 const found=MODULE_MISSING_PATTERN_V1.exec(String(cause??"")),importer=found?.[2]??found?.[3];
 if(found===null||importer===undefined||!isAbsolute(importer)||!(found[1].startsWith(".")||isAbsolute(found[1])))return undefined;
 return Object.freeze({specifier:found[1],importer,target:resolve(dirname(importer),found[1])});
}

const MODULE_PATH_ONLY_V1=/^(?:error: )?Cannot find module (?:'([^'\r\n]+)'|"([^"\r\n]+)")$/u;

function belowV1(root,path){
 const inside=relative(root,path);
 return inside!==""&&inside.split(sep)[0]!==".."&&!isAbsolute(inside);
}

function liveModuleParentV1(root,target){
 try{
  const path=dirname(target),physical=realpathSync(path);
  return physical===resolve(realpathSync(root),relative(root,path))&&lstatSync(physical).isDirectory()?physical:undefined;
 }catch{return undefined;}
}

/** 📍️ Recognizes an exact path-only Bun loader refusal in the physical live checkout. */
export function liveMissingModuleOfV1(cause,root,frozen){
 const found=MODULE_PATH_ONLY_V1.exec(String(cause??"").trim()),target=found?.[1]??found?.[2];
 if(target===undefined||typeof root!=="string"||!isAbsolute(root)||!isAbsolute(target)||resolve(target)!==target||!belowV1(root,target)
    ||relative(root,target).split(sep).some(part=>part.toLowerCase()==="node_modules")
    ||typeof frozen==="string"&&isAbsolute(frozen)&&resolve(frozen)!==resolve(root)&&belowV1(frozen,target))return undefined;
 const parent=liveModuleParentV1(root,target);
 return parent===undefined?undefined:Object.freeze({specifier:target,target,root,parent});
}

/** 🪞️ The same missing import as the live tree sees it: every path below `from` (the folder of a frozen snapshot) moved to the same place below `to` (the checkout); nothing when neither path is below `from`. */
export function missingUnderV1(missing,from,to){
 const place=path=>{const inside=relative(from,path);return inside===""||inside.split(sep)[0]===".."||isAbsolute(inside)?undefined:join(to,inside);};
 const importer=place(missing.importer),target=place(missing.target);
 return importer===undefined&&target===undefined?undefined:Object.freeze({...missing,importer:importer??missing.importer,target:target??missing.target});
}

/** 🛬️ Whether a missing import has landed: any file the specifier resolves to (the suffixes the engine resolves with) exists now. */
export function missingImportLandedV1(missing,stat=lstatSync){
 if(missing.importer===undefined){try{return stat(join(missing.parent,basename(missing.target))).isFile();}catch{return false;}}
 return IMPORT_MISSING_V1.suffixes.some(suffix=>{try{return stat(missing.target+suffix).isFile();}catch{return false;}});
}

/** 🕰️ The last change of the importer and of the directory its missing file would land in, as a path-to-time map for {@link implementationQuietV1}: the writer of the half-landed edit moves one of them. */
export function missingImportStampsV1(missing,stat=lstatSync){
 return implementationStampsV1(missing.importer===undefined?[join(missing.parent,basename(missing.target)),missing.parent]:[missing.importer,dirname(missing.target)],stat);
}

/** ⏳️ Waits for a missing import to land: resolves `landed` the moment a file the specifier names exists (or `gone` when the importer itself is gone, a peer moved it), `settled` when neither the importer nor the directory of the missing file changed for `policy.milliseconds` and the import is still missing, `exhausted` after `policy.maximumMilliseconds`, `aborted` when `signal` aborts. Checks every `heartbeatMilliseconds` and announces each check through `announce(quietForMilliseconds,waitedMilliseconds)`.
 * @see ./🟨️.d.mts */
export async function awaitMissingImportV1({missing,policy,heartbeatMilliseconds,signal,announce=()=>undefined,stat=lstatSync,now=()=>Date.now()}){
 const began=now();
 for(;;){
  const at=now(),waited=at-began;
  if(missing.importer===undefined){
   if(signal?.aborted)return{outcome:"aborted",waited};
   if(liveModuleParentV1(missing.root,missing.target)!==missing.parent)return{outcome:"unavailable",waited};
  }
  if(missingImportLandedV1(missing,stat))return{outcome:"landed",waited};
  if(signal?.aborted)return{outcome:"aborted",waited};
  const stamps=missingImportStampsV1(missing,stat);
  if(missing.importer!==undefined&&stamps.get(missing.importer)===undefined)return{outcome:"gone",waited};
  const verdict=implementationQuietV1({stamps,nowMs:at,quietMilliseconds:policy.milliseconds});
  if(verdict.quiet)return{outcome:"settled",waited,quietFor:verdict.quietForMilliseconds};
  if(waited>=policy.maximumMilliseconds)return{outcome:"exhausted",waited};
  announce(verdict.quietForMilliseconds,waited);
  const pause=Math.max(1,Math.min(heartbeatMilliseconds,policy.milliseconds-verdict.quietForMilliseconds,policy.maximumMilliseconds-waited));
  await new Promise(done=>{
   const finish=()=>{clearTimeout(timer);signal?.removeEventListener("abort",finish);done();};
   const timer=setTimeout(finish,pause);
   signal?.addEventListener("abort",finish,{once:true});
  });
 }
}

/** 🖋️ Who last changed a file and when, as far as this machine knows: the status change time of the file and, when a read-only `git log` of the checkout names one, the author (`undefined` otherwise: the history is not replicated to every machine). */
export function lastChangeOfV1(path,{stat=lstatSync,git=file=>execFileSync("git",["log","-1","--format=%an","--",file],{cwd:dirname(file),encoding:"utf8",timeout:3000,stdio:["ignore","pipe","ignore"]})}={}){
 let at;try{at=new Date(stat(path).ctimeMs).toISOString();}catch{}
 let author;try{author=String(git(path)).trim()||undefined;}catch{}
 return Object.freeze({at,author});
}

/** 🤐️ Whether a live slice worker has reported nothing for the whole silence bound: the bound must be finite and positive, and the time since the last report (`observedMs`) at `nowMs` reaches it. A worker that keeps reporting, and a pool without a bound, never are silent.
 * @see ../../../../../🧬️schema/🔣️.json `sliceSilence` */
export function sliceSilentV1({observedMs,nowMs,limitMilliseconds}){
 return Number.isFinite(limitMilliseconds)&&limitMilliseconds>0&&nowMs-observedMs>=limitMilliseconds;
}
