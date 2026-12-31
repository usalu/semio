/** 🧩️ Finds changes that reached live only in part and judges the file that would complete them. Pure: the tree and the parser are given.
 * @see ./🧬️schema/🔣️.json */
import policy from "./🔣️.json";

export type MissingKindV1="missing-file"|"missing-export"|"missing-feature"|"workspace-load";
export type MissingV1={kind:MissingKindV1;path:string;names:string[];importer:string};
/** 📥️ One relative import of a source: the specifier and the value names it needs, none for a whole-module or side-effect import. */
export type SourceImportV1={specifier:string;names:string[]};
/** 📤️ What a source exports by name, the modules it re-exports whole, and whether its export list cannot be known. */
export type SourceExportsV1={names:string[];stars:string[];open:boolean};
/** 🔎️ The parser of TypeScript sources, given by an adapter. */
export type SourceFactsV1={imports(path:string,text:string):SourceImportV1[];exports(path:string,text:string):SourceExportsV1};
export type TreeViewV1={text(path:string):string|undefined};
export type CandidateV1={origin:string;writtenMs:number;text:string};
export type PlacementRefusalV1="does-not-add"|"removes-names"|"live-moved"|"not-authors";

const SCRIPT=/\.(?:ts|tsx|mts|mjs|js)$/u;

/** 🧭️ A relative reference resolved against the folder of its file, `undefined` when it leaves the tree. */
export function resolveReferenceV1(from:string,reference:string):string|undefined{
 const parts=from.split("/").slice(0,-1);
 for(const part of reference.split("?")[0]!.split("/")){
  if(part===""||part===".")continue;
  if(part!=="..")parts.push(part);
  else if(parts.pop()===undefined)return undefined;
 }
 return parts.join("/");
}

/** 🚫️ Whether a path breaks no build (build output, caches, ticket scratch, fixtures). */
export const excludedPathV1=(path:string,segments:readonly string[]=policy.excludedSegments):boolean=>path.split("/").some(part=>segments.includes(part));

function scriptTargetV1(base:string,view:TreeViewV1):string|undefined{
 const forms=[base,`${base}.ts`,`${base}.tsx`,`${base}.js`,`${base}/index.ts`,`${base}/🟦️.ts`];
 if(base.endsWith(".js"))forms.push(`${base.slice(0,-3)}.ts`);
 return forms.find(form=>view.text(form)!==undefined);
}

/** 📚️ The names a module offers, following whole re-exports; `undefined` when they cannot be known. */
export function exportedNamesV1(path:string,view:TreeViewV1,facts:SourceFactsV1,seen:Set<string>=new Set()):Set<string>|undefined{
 const text=view.text(path);
 if(text===undefined||!SCRIPT.test(path))return undefined;
 seen.add(path);
 const own=facts.exports(path,text),names=new Set(own.names);
 if(own.open)return undefined;
 for(const star of own.stars){
  const base=star.startsWith(".")?resolveReferenceV1(path,star):undefined,target=base===undefined?undefined:scriptTargetV1(base,view);
  if(target===undefined)return undefined;
  if(seen.has(target))continue;
  const more=exportedNamesV1(target,view,facts,seen);
  if(more===undefined)return undefined;
  for(const name of more)if(name!=="default")names.add(name);
 }
 return names;
}

function manifestReferencesV1(text:string):string[]{
 let manifest:Record<string,any>;
 try{manifest=Bun.TOML.parse(text) as Record<string,any>;}catch{return[];}
 const tables=[manifest,manifest.workspace,...Object.values(manifest.target??{})].flatMap((owner:any)=>[owner?.dependencies,owner?.["dev-dependencies"],owner?.["build-dependencies"]]);
 const paths=tables.flatMap(table=>Object.values(table??{})).flatMap((row:any)=>typeof row?.path==="string"?[row.path as string]:[]);
 const members=((manifest.workspace?.members??[]) as string[]).filter(member=>!member.includes("*"));
 return[...paths,...members].map(path=>`${path}/Cargo.toml`);
}

const RUST_LITERAL=/[bc]?r(#*)"([\s\S]*?)"\1|[bc]?"((?:[^\\"]+|\\[\s\S])*)"|b?'(?:\\(?:u\{[0-9a-fA-F_]*\}|x[0-9a-fA-F]{2}|[^ux])|[^\\'\r\n])'/uy;
const RUST_WORD=/[\p{L}\p{M}\p{N}_]+/uy;
const RUST_ESCAPE=/\\(?:\r?\n\s*|u\{([0-9a-fA-F][0-9a-fA-F_]*)\}|x([0-9a-fA-F]{2})|([\s\S]))/gu;
const RUST_ESCAPED:Readonly<Record<string,string>>={n:"\n",r:"\r",t:"\t","0":"\0"};
const unescapedRustV1=(body:string):string=>body.replace(RUST_ESCAPE,(whole,point:string|undefined,byte:string|undefined,single:string|undefined)=>{
 const code=point!==undefined?Number.parseInt(point.replaceAll("_",""),16):byte!==undefined?Number.parseInt(byte,16):undefined;
 if(code!==undefined)return code>0x10ffff?whole:String.fromCodePoint(code);
 return single===undefined?"":RUST_ESCAPED[single]??single;
});

/** 🔤️ Rust source as the compiler reads its tokens: every comment a space, every string literal `"n"` with its value at `strings[n]`, every character literal blank, so that no text inside them reads as code. */
export function rustCodeV1(text:string):{code:string;strings:string[]}{
 const strings:string[]=[];
 let code="",at=0;
 const sticky=(pattern:RegExp):RegExpExecArray|null=>{pattern.lastIndex=at;return pattern.exec(text);};
 while(at<text.length){
  if(text.startsWith("//",at)){const end=text.indexOf("\n",at);at=end<0?text.length:end;code+=" ";continue;}
  if(text.startsWith("/*",at)){
   let depth=1;at+=2;
   while(depth>0&&at<text.length){
    if(text.startsWith("*/",at)){depth--;at+=2;}else if(text.startsWith("/*",at)){depth++;at+=2;}else at++;
   }
   code+=" ";continue;
  }
  const literal=sticky(RUST_LITERAL);
  if(literal){
   const value=literal[2]??(literal[3]===undefined?undefined:unescapedRustV1(literal[3]));
   code+=value===undefined?" ":`"${strings.push(value)-1}"`;at+=literal[0].length;continue;
  }
  const taken=sticky(RUST_WORD)?.[0]??text[at]!;
  code+=taken;at+=taken.length;
 }
 return{code,strings};
}

/** 🦀️ The files a Rust source takes in by name: `include!`, `include_str!`, `include_bytes!` of a literal and `#[path]` modules; none of the latter inside an inline module, whose folder they would depend on. */
export function rustReferencesV1(text:string):string[]{
 const{code,strings}=rustCodeV1(text),named=(pattern:RegExp,taken:(at:number)=>boolean=()=>true)=>[...code.matchAll(pattern)].filter(match=>taken(match.index)).map(match=>strings[Number(match[1])]!);
 const included=named(/\binclude(?:_str|_bytes)?\s*!\s*[([{]\s*"(\d+)"\s*,?\s*[)\]}]/gu);
 const inline=[...code.matchAll(/\bmod\s+(?:r#)?[\p{L}\p{N}_]+\s*\{/gu)].map(match=>{
  let at=match.index+match[0].length,depth=1;
  for(;depth>0&&at<code.length;at++)depth+=code[at]==="{"?1:code[at]==="}"?-1:0;
  return[match.index,at] as const;
 });
 return[...included,...named(/#\s*\[\s*path\s*=\s*"(\d+)"\s*\]\s*(?:#\s*\[[^\]]*\]\s*)*(?:pub(?:\s*\([^)]*\))?\s+)?mod\s+(?:r#)?[\p{L}\p{N}_]+\s*;/gu,at=>!inline.some(([from,to])=>at>from&&at<to))];
}

function manifestV1(text:string|undefined):Record<string,any>|undefined{
 try{return text===undefined?undefined:Bun.TOML.parse(text) as Record<string,any>;}catch{return undefined;}
}

/** 🎚️ The features a crate offers: the declared ones and its optional dependencies. */
export function declaredFeaturesV1(text:string|undefined):Set<string>|undefined{
 const manifest=manifestV1(text);
 if(!manifest)return undefined;
 const optional=Object.entries({...manifest.dependencies,...manifest["build-dependencies"]}).flatMap(([name,row]:[string,any])=>row?.optional===true?[name]:[]);
 return new Set([...Object.keys(manifest.features??{}),...optional]);
}

/** 🎛️ The features a manifest asks of its path dependencies, direct or through `workspace = true`. */
function askedFeaturesV1(importer:string,view:TreeViewV1):{path:string;names:string[]}[]{
 const manifest=manifestV1(view.text(importer));
 if(!manifest)return[];
 const own=importer.includes("/")?importer.slice(0,importer.lastIndexOf("/")):"";
 let root=typeof manifest.package?.workspace==="string"?resolveReferenceV1(importer,`${manifest.package.workspace}/Cargo.toml`):manifest.workspace?importer:undefined;
 for(let folder=own;root===undefined&&folder!=="";folder=folder.slice(0,Math.max(0,folder.lastIndexOf("/")))){
  const candidate=`${folder.slice(0,Math.max(0,folder.lastIndexOf("/")))}/Cargo.toml`.replace(/^\//u,"");
  if(manifestV1(view.text(candidate))?.workspace)root=candidate;
 }
 const shared=root===undefined?{}:manifestV1(view.text(root))?.workspace?.dependencies??{};
 const tables=[manifest,...Object.values(manifest.target??{})].flatMap((owner:any)=>[owner?.dependencies,owner?.["dev-dependencies"],owner?.["build-dependencies"]]);
 const asked=new Map<string,Set<string>>();
 for(const table of tables)for(const[name,row]of Object.entries(table??{}) as[string,any][]){
  const from=row?.workspace===true?root:importer,entry=row?.workspace===true?shared[name]:row;
  const path=typeof entry?.path==="string"&&from!==undefined?resolveReferenceV1(from,`${entry.path}/Cargo.toml`):undefined;
  if(path===undefined)continue;
  const names=[...(row?.features??[]),...(entry===row?[]:entry?.features??[])] as string[];
  for(const feature of names)(asked.get(path)??asked.set(path,new Set()).get(path)!).add(feature);
 }
 return[...asked].map(([path,names])=>({path,names:[...names].sort()}));
}

function targetsV1(text:string):string[]{
 const manifest=manifestV1(text);
 return manifest===undefined?[]:[manifest.lib,...manifest.bin??[],...manifest.test??[]].flatMap((row:any)=>typeof row?.path==="string"?[row.path as string]:[]);
}

/** 🦀️ Where the plain `mod name;` of a Rust source may be: beside a crate root or `mod.rs`, else in the folder of its own name. */
function modulesV1(importer:string,text:string):string[]{
 const{code}=rustCodeV1(text),base=/(?:^|\/)(?:lib|main|mod|🦀️)\.rs$/u.test(importer)?"":`${importer.slice(importer.lastIndexOf("/")+1,-3)}/`;
 return[...code.matchAll(/(?<!\]\s*(?:pub(?:\([^)]*\))?\s+)?)\bmod\s+(\w+)\s*;/gu)].flatMap(match=>[`${base}${match[1]}.rs`,`${base}${match[1]}/mod.rs`]);
}

/** 🎯️ The targets cargo builds of a package without the manifest naming them; they count where they are there. */
export function defaultTargetsV1(path:string,text:string):readonly string[]{
 if(!path.endsWith("Cargo.toml")||manifestV1(text)?.package===undefined)return [];
 return["src/lib.rs","src/main.rs"].flatMap(target=>resolveReferenceV1(path,target)??[]);
}

/** 🔗️ The files a source names in this tree, present or not: relative imports, `include!` and `#[path]`, the `mod` files that are there, manifest paths, members and targets. */
export function referencesV1(importer:string,text:string,view:TreeViewV1,facts:SourceFactsV1):string[]{
 const found=new Set<string>(),add=(reference:string,present=false):void=>{const path=resolveReferenceV1(importer,reference);if(path!==undefined&&(!present||view.text(path)!==undefined))found.add(path);};
 if(SCRIPT.test(importer))for(const{specifier}of facts.imports(importer,text)){
  const base=specifier.startsWith(".")?resolveReferenceV1(importer,specifier):undefined;
  if(base!==undefined)found.add(scriptTargetV1(base,view)??base);
 }else if(importer.endsWith(".rs")){for(const reference of rustReferencesV1(text))add(reference);for(const reference of modulesV1(importer,text))add(reference,true);}
 else if(importer.endsWith("Cargo.toml")){
  for(const reference of[...manifestReferencesV1(text),...targetsV1(text)])add(reference);
  for(const{path}of askedFeaturesV1(importer,{text:path=>path===importer?text:view.text(path)}))found.add(path);
  for(const target of defaultTargetsV1(importer,text))if(view.text(target)!==undefined)found.add(target);
 }
 return[...found];
}

/** 🩻️ Everything the changed sources name that the tree does not have. */
export function missingHalvesV1(changed:readonly string[],view:TreeViewV1,facts:SourceFactsV1):MissingV1[]{
 const found=new Map<string,MissingV1>();
 const add=(row:MissingV1)=>found.set(JSON.stringify(row),row);
 for(const importer of changed){
  const text=excludedPathV1(importer)?undefined:view.text(importer);
  if(text===undefined)continue;
  if(SCRIPT.test(importer)){
   for(const row of facts.imports(importer,text)){
    const base=row.specifier.startsWith(".")?resolveReferenceV1(importer,row.specifier):undefined;
    if(base===undefined||excludedPathV1(base))continue;
    const target=scriptTargetV1(base,view);
    if(target===undefined){add({kind:"missing-file",path:base,names:[],importer});continue;}
    const offered=row.names.length===0?undefined:exportedNamesV1(target,view,facts);
    const names=offered===undefined?[]:row.names.filter(name=>!offered.has(name)).sort();
    if(names.length>0)add({kind:"missing-export",path:target,names,importer});
   }
   continue;
  }
  const references=importer.endsWith("Cargo.toml")?manifestReferencesV1(text):importer.endsWith(".rs")?rustReferencesV1(text):[];
  for(const reference of references){
   const path=resolveReferenceV1(importer,reference);
   if(path!==undefined&&!excludedPathV1(path)&&view.text(path)===undefined)add({kind:"missing-file",path,names:[],importer});
  }
  if(importer.endsWith("Cargo.toml"))for(const{path,names}of askedFeaturesV1(importer,view)){
   const offered=excludedPathV1(path)?undefined:declaredFeaturesV1(view.text(path)),absent=offered===undefined?[]:names.filter(name=>!offered.has(name));
   if(absent.length>0)add({kind:"missing-feature",path,names:absent,importer});
  }
 }
 return[...found.values()];
}

/** ⚖️ Why a file must not complete a missing half, `null` when it adds what is missing and removes no export of the live file. */
export function completionRefusalV1(missing:MissingV1,live:string|undefined,text:string,view:TreeViewV1,facts:SourceFactsV1):PlacementRefusalV1|null{
 if(missing.kind==="missing-feature"){
  const before=declaredFeaturesV1(live),after=declaredFeaturesV1(text);
  if(after===undefined||!missing.names.every(name=>after.has(name)))return"does-not-add";
  return before!==undefined&&[...before].some(name=>!after.has(name))?"removes-names":null;
 }
 if(missing.kind!=="missing-export")return live===undefined?null:"live-moved";
 const with_=(content:string|undefined):TreeViewV1=>({text:path=>path===missing.path?content:view.text(path)});
 const before=exportedNamesV1(missing.path,with_(live),facts),after=exportedNamesV1(missing.path,with_(text),facts);
 if(after===undefined||!missing.names.every(name=>after.has(name)))return"does-not-add";
 return before!==undefined&&[...before].some(name=>!after.has(name))?"removes-names":null;
}

/** 🤝️ The newest candidate that completes the missing half. */
export function holderOfV1(missing:MissingV1,candidates:readonly CandidateV1[],view:TreeViewV1,facts:SourceFactsV1):CandidateV1|undefined{
 return[...candidates].sort((a,b)=>b.writtenMs-a.writtenMs).find(candidate=>completionRefusalV1(missing,view.text(missing.path),candidate.text,view,facts)===null);
}

/** 🛂️ The judgement of the explicit placement: live has not moved, the bytes are still the author's, and they complete the change. */
export function placementRefusalV1(input:{missing:MissingV1;baseSha:string|null;liveSha:string|null;stagedSha:string;authorSha:string|null;staged:string},view:TreeViewV1,facts:SourceFactsV1):PlacementRefusalV1|null{
 if(input.liveSha!==input.baseSha)return"live-moved";
 if(input.authorSha!==input.stagedSha)return"not-authors";
 return completionRefusalV1(input.missing,view.text(input.missing.path),input.staged,view,facts);
}

export type EntryV1={path:string;bytes:number;writtenMs:number};

/** 🕰️ The files of one worker that are new or changed and were never sent: absent on live or of another size and newer than live, older than the grace time, and without a put of that origin since it was written. */
export function unpublishedV1(entries:readonly EntryV1[],live:(path:string)=>{bytes:number;writtenMs:number}|undefined,putMs:(path:string)=>number|undefined,nowMs:number,afterMs:number=policy.unpublishedAfterMs):EntryV1[]{
 return entries.filter(entry=>{
  if(excludedPathV1(entry.path)||nowMs-entry.writtenMs<=afterMs||(putMs(entry.path)??0)>=entry.writtenMs-2000)return false;
  const here=live(entry.path);
  return here===undefined||(here.bytes!==entry.bytes&&entry.writtenMs>here.writtenMs);
 }).sort((a,b)=>a.writtenMs-b.writtenMs);
}

/** 🚨️ Whether a finding can stop more than one test build: a manifest, a feature, a workspace, or a source outside the tests. */
export const stopsBuildsV1=(missing:MissingV1):boolean=>missing.kind==="workspace-load"||missing.kind==="missing-feature"||missing.importer.endsWith("Cargo.toml")||!(/🧪️tests|\.test\.[a-z]+$/u.test(missing.importer)||/🧪️tests|🧫️/u.test(missing.path));

export type VersionV1={origin:string;hlc:string;sha256:string};
export type TugV1={path:string;sha256:string;times:number;back:string;other:string;hlc:string;lines:string[]};

/** 🪢️ Whether the newest version of a file brings back content that another machine had replaced, and which lines that puts back; `undefined` without a known text on both sides. */
export function tugOfWarV1(path:string,history:readonly VersionV1[],textOf:(sha256:string)=>string|undefined):TugV1|undefined{
 const ordered=[...history].sort((a,b)=>a.hlc.localeCompare(b.hlc)),last=ordered.at(-1);
 if(!last)return undefined;
 let replaced=ordered.length-2;
 while(replaced>=0&&ordered[replaced]!.sha256===last.sha256)replaced--;
 const other=ordered[replaced];
 if(!other||other.origin===last.origin||!ordered.slice(0,replaced).some(version=>version.sha256===last.sha256))return undefined;
 const now=textOf(last.sha256),before=textOf(other.sha256);
 if(now===undefined||before===undefined)return undefined;
 const kept=new Set(before.split("\n")),lines=now.split("\n").filter(line=>line.trim()!==""&&!kept.has(line)).map(line=>line.trim());
 return lines.length===0?undefined:{path,sha256:last.sha256,times:ordered.filter(version=>version.sha256===last.sha256).length,back:last.origin,other:other.origin,hlc:last.hlc,lines};
}

/** 👯️ The names that a list of imported bindings holds more than once. */
export const importedTwiceV1=(bindings:readonly string[]):string[]=>[...new Set(bindings.filter((name,index)=>bindings.indexOf(name)!==index))];

export type ServingV1={origin:string;serves:boolean;reason:string;updatedMs:number};

/** 📉️ Since when at most half of the workers that report have served (`sinceMs`, 0 while more do), and whether that has lasted for the quiet time. */
export function fewServingV1(rows:readonly ServingV1[],sinceMs:number,now:number,policy:{servingQuietMs:number;servingStaleMs:number}){
 const total=rows.length,serving=rows.filter(row=>row.serves&&now-row.updatedMs<=policy.servingStaleMs).length;
 const since=total>0&&serving*2<total?sinceMs||now:0;
 return{total,serving,sinceMs:since,alarm:since>0&&now-since>=policy.servingQuietMs};
}

export type LineV1={en:string;de:string};
export type AlarmV1={key:string;line:LineV1;raisedMs:number;rangMs:number;rings:number;confirmedMs?:number;unfinished?:boolean};

/** 🚨️ Which alarms ring now: a new one at once, an unconfirmed one again after every repeat time; what no longer holds is forgotten. */
export function ringV1(ledger:Readonly<Record<string,AlarmV1>>,holding:readonly{key:string;line:LineV1;unfinished?:boolean}[],confirmed:ReadonlySet<string>,now:number,repeatMs:number,unfinishedRepeatMs:number=Number.POSITIVE_INFINITY){
 const next:Record<string,AlarmV1>={},ring:AlarmV1[]=[];
 for(const{key,line,unfinished}of holding){
  const known=ledger[key];
  const alarm:AlarmV1=known?{...known,line}:{key,line,raisedMs:now,rangMs:now,rings:1};
  if(unfinished)alarm.unfinished=true;else delete alarm.unfinished;
  if(confirmed.has(key))alarm.confirmedMs??=now;
  if(!known){if(alarm.confirmedMs===undefined)ring.push(alarm);}
  else if(now-alarm.rangMs>=(alarm.confirmedMs===undefined?repeatMs:alarm.unfinished?unfinishedRepeatMs:Number.POSITIVE_INFINITY)){alarm.rangMs=now;alarm.rings+=1;ring.push(alarm);}
  next[key]=alarm;
 }
 return{ledger:next,ring};
}

/** 🆕️ The listed worker folders that neither live nor any journal knows, since when, and those that have waited the quiet time. */
export function newFoldersV1(listed:readonly string[],known:(path:string)=>boolean,seen:Readonly<Record<string,number>>,now:number,quietMs:number){
 const waiting:Record<string,number>={};
 for(const path of listed)if(!known(path))waiting[path]=seen[path]??now;
 return{waiting,mature:Object.keys(waiting).filter(path=>now-waiting[path]!>=quietMs)};
}

/** 🗣️ One message of the policy with its placeholders filled. */
export function messageV1(key:keyof typeof policy.messages,values:Record<string,string>={}):{en:string;de:string}{
 const fill=(text:string)=>text.replace(/\{(\w+)\}/gu,(_,name:string)=>values[name]??`{${name}}`);
 return{en:fill(policy.messages[key].en),de:fill(policy.messages[key].de)};
}

/** 📋️ The alarms nobody has confirmed, oldest first, as the body of the file a reader opens while the watcher's caller is away. */
export function unconfirmedReportV1(ledger:Record<string,AlarmV1>):string{
 const open=Object.values(ledger).filter(alarm=>alarm.confirmedMs===undefined).sort((left,right)=>left.raisedMs-right.raisedMs||left.key.localeCompare(right.key));
 return["# Unconfirmed alarms / Unbestätigte Alarme","",...open.map(alarm=>`- \`${alarm.key}\` ${new Date(alarm.raisedMs).toISOString()}\n  - ${alarm.line.en}\n  - ${alarm.line.de}`),""].join("\n");
}
