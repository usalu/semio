import {createHash} from "node:crypto";
import {existsSync,readFileSync,statSync} from "node:fs";
import {dirname,resolve} from "node:path";

/** 🩹️ The scan of the test runner answers the UTF-8 bytes of a non-ASCII specifier as Latin-1 characters; this restores the text when, and only when, the characters are valid UTF-8 bytes (a genuine Latin-1 name is left as it is). */
const utf8OfV1=(path:string):string=>{
 if(/^[\x00-\x7f]*$/u.test(path)||/[^\x00-\xff]/u.test(path))return path;
 const fixed=Buffer.from(path,"latin1").toString("utf8");
 return fixed.includes("\uFFFD")?path:fixed;
};

/** 🔎️ The relative module specifiers a TypeScript or JavaScript source imports (static, re-exported, and literal dynamic imports) with whether each is dynamic; bare and builtin specifiers are not returned. */
export function sidecarImportsV1(source:string):readonly Readonly<{specifier:string;dynamic:boolean}>[]{
 const found=new Map<string,boolean>();
 for(const item of new Bun.Transpiler({loader:"ts",trimUnusedImports:false}).scan(source).imports){
  const path=utf8OfV1(item.path);
  if(!path.startsWith("./")&&!path.startsWith("../"))continue;
  const dynamic=item.kind==="dynamic-import";
  found.set(path,(found.get(path)??true)&&dynamic);
 }
 return [...found].map(([specifier,dynamic])=>({specifier,dynamic}));
}

/** 🔇️ Whether a file of the closure only carries words for people (the text catalogues below a `📖️texts` folder, edited by everyone every few seconds): a role shows its old words until it restarts for other reasons, so such a file never makes a role restart. */
export const sidecarClosureIgnoredV1=(path:string):boolean=>/[\\/]📖️texts[\\/]/u.test(path);

/** 🧩️ What a closure is made of: each file below the root with the SHA-256 of its bytes. */
export type SidecarClosureV1=Readonly<{files:ReadonlyMap<string,string>;digest:string;ownDigest:string}>;

export type Known=Readonly<{stamp:string;sha256:string;imports:readonly Readonly<{specifier:string;dynamic:boolean}>[]}>;

/** 💾️ Where a watch keeps what it hashed and scanned between processes, keyed by absolute path and file stamp (size and modification time): A reader may reuse known hashes without publishing its own observation. A missing or damaged record is no record. */
export type SidecarClosureMemoryV1=Readonly<{read():Readonly<Record<string,Known>>|undefined;write?(records:Readonly<Record<string,Known>>):void}>;

/** 🧬️ A watch over the code one sidecar actually runs: the closure of its entry modules over relative imports, hashed by content. `staticOnly` modules contribute their static imports only (the dispatcher of the roles names every role by a dynamic import, which must not make the other roles part of this one). `options.exclude` names files that are neither read nor followed (a service around the code, not part of it). `options.runtime` is the set of files the real import graph of the entries reaches at run time (see `./🌳️runtime/🟦️.ts`): the closure is then exactly the entries and that set, nothing is followed through imports, so an imported file that contributes nothing to what runs never counts. `changed()` is true only when a byte of a file in the closure, or the set of files in it, differs from the closure at creation: a touched, rewritten-identically or unrelated file never counts. The digest names each file by its path below `root` with `/` separators, so the same files give the same digest on Windows, Linux and macOS and `repo fleet status` can compare the code of every worker with the tree's. Cheap: a file is re-read only when its size or modification time moved. */
export function createSidecarClosureWatchV1(entries:readonly string[],staticOnly:readonly string[],root:string,memory?:SidecarClosureMemoryV1,options:Readonly<{exclude?:(path:string)=>boolean;own?:(path:string)=>boolean;runtime?:ReadonlySet<string>}>={}):Readonly<{baseline:string;ownBaseline:string;closure():SidecarClosureV1;changed():boolean;changes():readonly string[]}>{
 const known=new Map<string,Known>(),skip=new Set(staticOnly);let dirty=false;
 if(memory!==undefined)try{for(const [path,row] of Object.entries(memory.read()??{}))known.set(path,row);}catch{}
 const load=(path:string):Known|undefined=>{
  let stamp:string;try{const facts=statSync(path);stamp=`${facts.size}:${facts.mtimeMs}`;}catch{known.delete(path);return undefined;}
  const have=known.get(path);if(have?.stamp===stamp)return have;
  try{
   const bytes=readFileSync(path),sha256=createHash("sha256").update(bytes).digest("hex");
   const imports=have?.sha256===sha256?have.imports:/\.(?:ts|tsx|mts|js|mjs)$/u.test(path)?sidecarImportsV1(bytes.toString("utf8")):[];
   const next:Known={stamp,sha256,imports};known.set(path,next);dirty=true;return next;
  }catch{known.delete(path);return undefined;}
 };
 const resolveOf=(from:string,specifier:string):string|undefined=>{const path=resolve(dirname(from),specifier);return existsSync(path)?path:undefined;};
 const build=():SidecarClosureV1=>{
  const files=new Map<string,string>(),stack=[...entries,...options.runtime??[]];
  while(stack.length>0){
   const path=stack.pop()!;if(files.has(path)||options.exclude?.(path)===true)continue;
   const item=load(path);if(item===undefined)continue;
   files.set(path,item.sha256);
   if(options.runtime===undefined)for(const row of item.imports){if(row.dynamic&&skip.has(path))continue;const next=resolveOf(path,row.specifier);if(next!==undefined&&!files.has(next))stack.push(next);}
  }
  const rows=[...files].filter(([path])=>!sidecarClosureIgnoredV1(path)).map(([path,sha256])=>[path,`${(path.startsWith(root)?path.slice(root.length):path).replaceAll("\\","/")} ${sha256}`] as const),hash=(lines:readonly string[]):string=>createHash("sha256").update([...lines].sort().join("\n")).digest("hex");
  return {files,digest:hash(rows.map(([,line])=>line)),ownDigest:options.own===undefined?hash(rows.map(([,line])=>line)):hash(rows.filter(([path])=>options.own!(path)).map(([,line])=>line))};
 };
 const first=build();
 if(memory?.write!==undefined&&dirty)try{const used:Record<string,Known>={};for(const path of first.files.keys())used[path]=known.get(path)!;memory.write(used);}catch{}
 const relative=(path:string):string=>path.startsWith(root)?path.slice(root.length).replace(/^[\\/]+/u,""):path;
 const changes=():readonly string[]=>{
  const now=build().files,names:string[]=[];
  for(const [path,sha256] of now)if(!sidecarClosureIgnoredV1(path)&&first.files.get(path)!==sha256)names.push(relative(path));
  for(const path of first.files.keys())if(!sidecarClosureIgnoredV1(path)&&!now.has(path))names.push(relative(path));
  return names.sort();
 };
 return Object.freeze({baseline:first.digest,ownBaseline:first.ownDigest,closure:build,changed:()=>build().digest!==first.digest,changes});
}

/** ⏳️ When and how fast a restart is due: see `../🧬️schema/🔣️.json`. `rate` (the roles that hand over without a loss) stretches both numbers by the rate of the edits seen so far. */
export type SidecarRestartPolicyV1=Readonly<{quietMilliseconds:number;maximumDeferralMilliseconds:number;rate?:SidecarRestartRateV1}>;

/** 📈️ How a burst of edits stretches the debounce: the gaps between the last `samples` distinct edits seen within `windowMilliseconds` give their mean; the quiet period becomes `gapFactor` times that mean (never below the base, never above `quietCeilingMilliseconds`), the maximum deferral `maximumFactor` times the quiet period (never below the base, never above `maximumCeilingMilliseconds`). Fewer than two edits in the window leave the base numbers. */
export type SidecarRestartRateV1=Readonly<{windowMilliseconds:number;samples:number;gapFactor:number;quietCeilingMilliseconds:number;maximumFactor:number;maximumCeilingMilliseconds:number}>;

/** 📈️ The quiet period and maximum deferral that the edits at `edits` (ascending times of distinct closure digests) call for at `now`. Pure.
 * @see ../🧪️tests/⏲️rate/🐍️.py */
export function sidecarRestartRatedV1(base:Readonly<{quietMilliseconds:number;maximumDeferralMilliseconds:number}>,rate:SidecarRestartRateV1|undefined,edits:readonly number[],now:number):Readonly<{quietMilliseconds:number;maximumDeferralMilliseconds:number}>{
 if(rate===undefined)return base;
 const recent=edits.filter(at=>now-at<=rate.windowMilliseconds).slice(-rate.samples);
 if(recent.length<2)return base;
 const mean=(recent[recent.length-1]!-recent[0]!)/(recent.length-1),quiet=Math.min(rate.quietCeilingMilliseconds,Math.max(base.quietMilliseconds,Math.round(rate.gapFactor*mean))),maximum=Math.min(rate.maximumCeilingMilliseconds,Math.max(base.maximumDeferralMilliseconds,quiet*rate.maximumFactor));
 return {quietMilliseconds:quiet,maximumDeferralMilliseconds:maximum};
}

/** ⚖️ The verdict of one look at the closure: `same` as at start, `deferred` (edited, the restart waits) or `due` (quiet for long enough, or deferred for the maximum). */
export type SidecarRestartVerdictV1=Readonly<{state:"same"|"deferred"|"due";deferredMilliseconds:number;reason:"quiet"|"maximum"|null}>;

/** ⏳️ Debounces the restart of a sidecar: it is due when the closure digest has not moved for the quiet period or when the closure has differed from `baseline` for the maximum deferral (both `policy` numbers, stretched by the rate of the edits when `policy.rate` is set, see {@link sidecarRestartRatedV1}); an edit that is reverted (the digest equals the baseline again) cancels the wait. Pure: the caller feeds the digest, the clock is injectable. */
export function createSidecarRestartDebounceV1(policy:SidecarRestartPolicyV1,now:()=>number=Date.now):Readonly<{observe(digest:string,baseline:string):SidecarRestartVerdictV1}>{
 let first:number|undefined,last=0,seen:string|undefined;const edits:number[]=[];
 return Object.freeze({observe(digest:string,baseline:string):SidecarRestartVerdictV1{
  const at=now();
  if(digest===baseline){first=undefined;seen=undefined;return {state:"same",deferredMilliseconds:0,reason:null};}
  if(first===undefined)first=at;
  if(digest!==seen){seen=digest;last=at;edits.push(at);if(policy.rate!==undefined)while(edits.length>0&&at-edits[0]!>policy.rate.windowMilliseconds)edits.shift();}
  const deferredMilliseconds=at-first,limits=sidecarRestartRatedV1(policy,policy.rate,edits,at);
  if(at-last>=limits.quietMilliseconds)return {state:"due",deferredMilliseconds,reason:"quiet"};
  if(deferredMilliseconds>=limits.maximumDeferralMilliseconds)return {state:"due",deferredMilliseconds,reason:"maximum"};
  return {state:"deferred",deferredMilliseconds,reason:null};
 }});
}
