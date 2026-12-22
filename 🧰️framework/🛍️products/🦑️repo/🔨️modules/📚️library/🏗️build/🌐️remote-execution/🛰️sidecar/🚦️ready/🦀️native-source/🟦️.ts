/** 🦀️ Native inputs: the files the native `repo` command is built from, derived from the tree and from the dep-info record of the release that is installed, and the digest over them.
 * @see ./🧬️schema/🔣️.json
 * @see ./🐍️.py
 * @see ./🧪️vectors.json */
import {createHash} from "node:crypto";
import {lstatSync,readdirSync,readFileSync,statSync} from "node:fs";
import {join,posix,win32} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📜️ The declared rule of the native inputs (`Policy`). */
export const READY_NATIVE_INPUT_POLICY_V1=schema.definitions.Policy.const;
const policy=READY_NATIVE_INPUT_POLICY_V1;

/** 📍️ The root-relative path of the input record a native release writes beside its binary. */
export const READY_NATIVE_INPUT_RECORD_V1=[...policy.record.directory,policy.record.file].join("/");

/** 🧾️ The input record of one native release (`Record`). */
export type ReadyNativeInputRecordV1=Readonly<{version:1;source:string;inputs:readonly string[];digest:string}>;

/** 🌳️ A tree to read inputs from: the lowercase SHA-256 of the bytes of the regular file at a root-relative `/` path, `undefined` when there is none. */
export type ReadyNativeTreeV1=Readonly<{hash(path:string):string|undefined}>;

/** 🚦️ The native inputs of the stage: `known` when a valid record named the files the build read, else `unknown` with the Rust sources and everything a scan derives, why, and what the scan could not follow. */
export type ReadyNativeInputsV1=Readonly<{state:"known";paths:readonly string[]}|{state:"unknown";reason:"absent"|"invalid";paths:readonly string[];unfollowed:readonly string[]}>;

const byBytes=(left:string,right:string):number=>Buffer.compare(Buffer.from(left,"utf8"),Buffer.from(right,"utf8"));
const say=(text:Readonly<{en:string;de:string}>,values:Readonly<Record<string,string>>):string=>(["en","de"] as const).map(language=>Object.entries(values).reduce((line,[key,value])=>line.replaceAll(`{${key}}`,()=>value),text[language])).join(" / ");

/** 🧭️ The one spelling of a root-relative input path: `/` as separator, no empty or `.` segment; an absolute path, a drive or a `..` segment is refused. */
export function readyNativeInputPathV1(path:string):string{
 const parts=path.replaceAll("\\","/").split("/").filter(part=>part!==""&&part!==".");
 if(/^[\\/]|^[A-Za-z]:/u.test(path)||parts.length===0||parts.includes(".."))throw Error(say(policy.texts.path,{path}));
 return parts.join("/");
}

/** 🔢️ The inputs in their one spelling, unique and ordered by UTF-8 bytes, so every language and platform lists them alike. */
export const readyNativeInputOrderV1=(paths:Iterable<string>):readonly string[]=>Object.freeze([...new Set([...paths].map(readyNativeInputPathV1))].sort(byBytes));

/** 🌲️ The tree below `root` on this machine: a link is followed, only a regular file has a hash. */
export function readyNativeTreeV1(root:string):ReadyNativeTreeV1{
 return Object.freeze({hash(path:string){
  const file=join(root,...path.split("/"));
  try{return statSync(file).isFile()?createHash("sha256").update(readFileSync(file)).digest("hex"):undefined;}catch{return undefined;}
 }});
}

/** #️⃣ The digest over exactly `inputs` (root-relative paths in any separator) as read from `tree` (a root directory or a reader): a missing file differs from an empty one, the order and the separator do not matter. The fleet compares a worker's tree with a promoted generation by this digest over the inputs that generation recorded.
 * @see ./🧬️schema/🔣️.json `Policy.digest` */
export function readyNativeInputDigestV1(tree:string|ReadyNativeTreeV1,inputs:readonly string[]):string{
 const source=typeof tree==="string"?readyNativeTreeV1(tree):tree,hash=createHash("sha256").update(`${policy.digest.prefix}\n`);
 for(const path of readyNativeInputOrderV1(inputs))hash.update(`${path}\0${source.hash(path)??policy.digest.absent}\n`);
 return hash.digest("hex");
}

/** 🌲️ Every regular file below the declared roots outside the skipped directories and the declared workspace files, ordered; a root that does not exist lists nothing and a link is never followed. */
export function readyNativeTreeFilesV1(root:string):readonly string[]{
 const found:string[]=[],skip=new Set<string>(policy.skipDirectories);
 const walk=(path:string):void=>{
  let entries;
  try{entries=readdirSync(join(root,...path.split("/")),{withFileTypes:true});}catch{return;}
  for(const entry of entries){
   const next=`${path}/${entry.name}`;
   if(entry.isDirectory()){if(!skip.has(entry.name))walk(next);}
   else if(entry.isFile())found.push(next);
  }
 };
 for(const base of policy.roots)walk(base);
 for(const file of policy.files)try{if(lstatSync(join(root,...file.split("/"))).isFile())found.push(file);}catch{}
 return readyNativeInputOrderV1(found);
}

const rustSources=(files:readonly string[]):readonly string[]=>{
 const names=new Set<string>(policy.names),declared=new Set<string>(policy.files);
 return files.filter(path=>{const name=path.slice(path.lastIndexOf("/")+1);return declared.has(path)||policy.roots.some(base=>path.startsWith(`${base}/`))&&(names.has(name)||policy.suffixes.some(suffix=>name.endsWith(suffix)));});
};

/** 🦀️ The Rust sources, manifests, lock files and build scripts below the declared roots and the declared workspace files, ordered. */
export const readyNativeSourcePathsV1=(root:string):readonly string[]=>rustSources(readyNativeTreeFilesV1(root));

const validRecord=(value:unknown):value is ReadyNativeInputRecordV1=>validateJsonSchemaSubset(schema.definitions.Record,value,schema).length===0&&(value as ReadyNativeInputRecordV1).inputs.every((path,index,all)=>{
 try{return readyNativeInputPathV1(path)===path&&(index===0||byBytes(all[index-1]!,path)<0);}catch{return false;}
});

/** 🗺️ The paths a build's dep-info names (absolute or relative to the build's `root`, in the spelling of the platform that built) that lie inside `root` and outside the skipped directories, as root-relative inputs. A pure function.
 * @see ./🐍️.py the independent reading */
export function readyNativeDepInfoPathsV1(root:string,sources:readonly string[]):readonly string[]{
 const path=/^[A-Za-z]:[\\/]|^\\\\/u.test(root)?win32:posix,skip=new Set<string>(policy.skipDirectories);
 return readyNativeInputOrderV1(sources.flatMap(source=>{
  const tail=path.relative(root,path.resolve(root,source)),parts=tail.split(path.sep);
  return tail===""||path.isAbsolute(tail)||parts[0]===".."||parts.some(part=>skip.has(part))?[]:[parts.join("/")];
 }));
}

/** 🏭️ The input record a native release writes beside its binary: the Rust sources of the build tree at `root` and every path its dep-info names there (`sources`), for the source cut `source`, with the digest over them as read from that tree, so a worker whose tree gives the same `readyNativeInputDigestV1` over `inputs` has exactly the files the release was built from. Called once by the release producer with the dep-info sources of its compiled units.
 * @see ./🧬️schema/🔣️.json `Record` */
export function readyNativeInputRecordV1(input:Readonly<{root:string;source:string;sources:readonly string[]}>):ReadyNativeInputRecordV1{
 const inputs=readyNativeInputOrderV1([...readyNativeSourcePathsV1(input.root),...readyNativeDepInfoPathsV1(input.root,input.sources)]);
 const record={version:1 as const,source:input.source,inputs,digest:readyNativeInputDigestV1(input.root,inputs)};
 if(!validRecord(record))throw Error(say(policy.texts.record,{}));
 return Object.freeze(record);
}

type RustTokenV1=Readonly<{kind:"word"|"text"|"mark";value:string;at:number}>;
const lexer=policy.lexer,space=new RegExp(lexer.space,"uy"),comment=/\/\/[^\n]*/uy,raw=/(?:b|c)?r(#*)"/uy,quoted=/(?:b|c)?"((?:[^"\\]|\\[\s\S])*)"/uy,character=/b?'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]{1,6}\}|.)|[^'\\\n])'/uy,word=/[A-Za-z_][A-Za-z0-9_]*/uy;
const unescape=(body:string):string=>body.replace(/\\(?:\n[ \t\n\r]*|u\{([0-9a-fA-F]+)\}|x([0-9a-fA-F]{2})|(.))/gsu,(_,code?:string,hex?:string,other?:string)=>code!==undefined?String.fromCodePoint(parseInt(code,16)):hex!==undefined?String.fromCharCode(parseInt(hex,16)):other===undefined?"":(lexer.escapes as Record<string,string>)[other]??other);
const at=(pattern:RegExp,text:string,index:number):RegExpExecArray|null=>{pattern.lastIndex=index;return pattern.exec(text);};

/** 🔤️ The tokens of a Rust source as far as embeddings need them: words, string literals (unescaped, raw and byte strings included) and single marks; comments, whitespace and character literals are dropped, so text inside a string or a comment is never code. A pure function.
 * @see ./🐍️.py the independent reading */
export function readyRustTokensV1(text:string):readonly RustTokenV1[]{
 const tokens:RustTokenV1[]=[];
 let index=0,match:RegExpExecArray|null;
 while(index<text.length){
  if((match=at(space,text,index))!==null){index+=match[0].length;continue;}
  if((match=at(comment,text,index))!==null){index+=match[0].length;continue;}
  if(text.startsWith("/*",index)){let depth=0;do{if(text.startsWith("/*",index)){depth++;index+=2;}else if(text.startsWith("*/",index)){depth--;index+=2;}else index++;}while(depth>0&&index<text.length);continue;}
  if((match=at(raw,text,index))!==null){const close=text.indexOf(`"${match[1]}`,index+match[0].length),end=close<0?text.length:close;tokens.push({kind:"text",value:text.slice(index+match[0].length,end),at:index});index=close<0?text.length:end+1+match[1]!.length;continue;}
  if((match=at(quoted,text,index))!==null){tokens.push({kind:"text",value:unescape(match[1]!),at:index});index+=match[0].length;continue;}
  if((match=at(character,text,index))!==null){index+=match[0].length;continue;}
  if((match=at(word,text,index))!==null){tokens.push({kind:"word",value:match[0],at:index});index+=match[0].length;continue;}
  const mark=String.fromCodePoint(text.codePointAt(index)!);
  tokens.push({kind:"mark",value:mark,at:index});index+=mark.length;
 }
 return tokens;
}

type ReadyNativeTreeViewV1=Readonly<{files:readonly string[];read(path:string):string|undefined}>;
type ReadyNativePackageV1=Readonly<{directory:string;anchors:readonly string[];script:string|undefined}>;
const parent=(path:string):string=>path.includes("/")?path.slice(0,path.lastIndexOf("/")):"";
const under=(path:string,directory:string):boolean=>directory===""||path===directory||path.startsWith(`${directory}/`);
const resolveIn=(directory:string,relative:string):string|undefined=>{
 if(relative===""||/^[\\/]|^[A-Za-z]:/u.test(relative))return undefined;
 const target=posix.normalize(posix.join(directory===""?".":directory,relative.replaceAll("\\","/"))).replace(/\/$/u,"");
 return target===".."||target.startsWith("../")||target==="."?undefined:target;
};

/** 📦️ The Cargo packages of the tree: the folder of each manifest, the folders of its declared targets (`[lib]`, `[[bin]]`, … `path`), and its build script (`build = "…"`, else `build.rs` beside the manifest, none for `build = false`). A pure function.
 * @see ./🐍️.py the independent reading */
export function readyNativePackagesV1(tree:ReadyNativeTreeViewV1):readonly ReadyNativePackageV1[]{
 const have=new Set(tree.files),targets=new Set<string>(policy.cargo.targets);
 return tree.files.filter(path=>path.endsWith(`/${policy.cargo.manifest}`)||path===policy.cargo.manifest).flatMap(manifest=>{
  const directory=parent(manifest),anchors=[directory];
  let section="",build:string|false|undefined,isPackage=false;
  for(const line of (tree.read(manifest)??"").split(/\r?\n/u)){
   const header=/^\s*\[\[?\s*([^\]\s]+)\s*\]\]?/u.exec(line);
   if(header!==null){section=header[1]!;isPackage||=section==="package";continue;}
   const value=/^\s*(path|build)\s*=\s*(?:"([^"]*)"|(false|true))/u.exec(line);
   if(value===null)continue;
   if(value[1]==="path"&&targets.has(section)&&value[2]!==undefined){const target=resolveIn(directory,value[2]);if(target!==undefined)anchors.push(parent(target));}
   if(value[1]==="build"&&section==="package")build=value[3]==="false"?false:value[2];
  }
  if(!isPackage)return [];
  const fallback=resolveIn(directory,policy.cargo.buildScript)!,script=build===false?undefined:build===undefined?(have.has(fallback)?fallback:undefined):resolveIn(directory,build);
  return [Object.freeze({directory,anchors:Object.freeze([...new Set(anchors)]),script})];
 });
}

/** 🧩️ The files of the Rust program rooted at `root`: every `mod name;` it declares, through `#[path = "…"]` (against the declaring file's folder) or Rust's default (`name.rs` or `name/mod.rs` beside a root, `mod.rs` or path-attributed file, else below the file's stem), followed as far as the files exist in the tree. A pure function.
 * @see ./🐍️.py the independent reading */
export function readyRustModulesV1(tree:ReadyNativeTreeViewV1,root:string):readonly string[]{
 const have=new Set(tree.files),seen=new Map<string,boolean>([[root,true]]),queue=[root];
 for(let file=queue.shift();file!==undefined;file=queue.shift()){
  const tokens=readyRustTokensV1(tree.read(file)??""),owned=seen.get(file)!,name=file.slice(file.lastIndexOf("/")+1),folder=owned?parent(file):`${parent(file)}/${name.replace(/\.rs$/u,"")}`.replace(/^\//u,"");
  let pending:string|undefined;
  for(let index=0;index<tokens.length;index++){
   const token=tokens[index]!;
   if(token.value==="#"&&tokens[index+1]?.value==="["&&tokens[index+2]?.value==="path"&&tokens[index+3]?.value==="="&&tokens[index+4]?.kind==="text"&&tokens[index+5]?.value==="]"){pending=tokens[index+4]!.value;index+=5;continue;}
   if(token.kind==="word"&&token.value==="mod"&&tokens[index+1]?.kind==="word"&&tokens[index+2]?.value===";"){
    const ident=tokens[index+1]!.value,candidates=pending!==undefined?[resolveIn(parent(file),pending)]:[resolveIn(folder,`${ident}.rs`),resolveIn(folder,`${ident}/mod.rs`)];
    const child=candidates.find(path=>path!==undefined&&have.has(path));
    if(child!==undefined&&!seen.has(child)){seen.set(child,pending!==undefined||child.endsWith("/mod.rs"));queue.push(child);}
    pending=undefined;index+=2;continue;
   }
   if(token.kind==="mark"&&(token.value===";"||token.value==="{"||token.value==="}"))pending=undefined;
  }
 }
 return readyNativeInputOrderV1(seen.keys());
}

/** 🔍️ The files the build reads that a scan of the tree can derive, for when no record names them: the target of every `include_str!`/`include_bytes!` with a literal path (against the source's folder), with `concat!(env!("CARGO_MANIFEST_DIR"), "…")` (against the folder of every package with a manifest or target folder above the source, where it exists), and for every package with a build script what that script declares with `cargo:rerun-if-changed=` (against the package folder, a folder with every file below it) or, when it declares nothing, its whole package folder; a declaration it computes (a formatted or concatenated path) adds the whole package folder and every file a string literal of the script names against the package folder or the tree root, and is named. An embedding of `OUT_DIR` reads what a build script wrote, and every build script below the roots counts. Template bodies (`quote!`) are no embedding site. Everything the scan cannot follow is named as `<source>:<line>`. A pure function.
 * @see ./🐍️.py the independent reading */
export function readyNativeEmbeddedV1(tree:ReadyNativeTreeViewV1):Readonly<{targets:readonly string[];unfollowed:readonly string[]}>{
 const targets:string[]=[],unfollowed=new Set<string>(),skip=new Set<string>(policy.skipDirectories),have=new Set(tree.files);
 const packages=readyNativePackagesV1(tree),macros=new Set<string>(policy.embeddingMacros),templates=new Set<string>(lexer.templates);
 const site=(source:string,text:string,index:number)=>unfollowed.add(`${source}:${text.slice(0,index).split("\n").length}`);
 const add=(path:string|undefined):boolean=>{if(path===undefined||path.split("/").some(part=>skip.has(part)))return false;targets.push(path);return true;};
 const below=(directory:string)=>tree.files.filter(path=>under(path,directory));
 const present=(path:string|undefined):boolean=>{
  if(path===undefined)return false;
  if(have.has(path)||tree.read(path)!==undefined)return add(path);
  const inside=below(path);
  for(const file of inside)add(file);
  return inside.length>0;
 };
 const expand=(path:string|undefined):boolean=>present(path)||path!==undefined&&policy.roots.some(base=>under(path,base))&&add(path);
 const owners=(source:string):readonly ReadyNativePackageV1[]=>packages.filter(row=>row.anchors.some(anchor=>under(parent(source),anchor)));
 const group=(tokens:readonly RustTokenV1[],open:number):number=>{
  const pairs:Record<string,string>={"(":")","[":"]","{":"}"},close=pairs[tokens[open]?.value??""];
  if(close===undefined)return open;
  let depth=0;
  for(let index=open;index<tokens.length;index++){const token=tokens[index]!;if(token.kind!=="mark")continue;if(token.value===tokens[open]!.value)depth++;else if(token.value===close&&--depth===0)return index;}
  return tokens.length;
 };
 const argument=(tokens:readonly RustTokenV1[],from:number,to:number,source:string):boolean=>{
  const items=tokens.slice(from,to).filter((token,index,all)=>!(token.kind==="mark"&&token.value===","&&index===all.length-1));
  if(items.length===1&&items[0]!.kind==="text")return add(resolveIn(parent(source),items[0]!.value))||true;
  if(items[0]?.value!=="concat"||items[1]?.value!=="!"||items[2]?.value!=="(")return false;
  const parts:(string|Readonly<{variable:string}>)[]=[],end=group(items,2);
  for(let index=3;index<end;index++){
   const token=items[index]!;
   if(token.kind==="mark"&&token.value===",")continue;
   if(token.kind==="text"){parts.push(token.value);continue;}
   if(token.value==="env"&&items[index+1]?.value==="!"&&items[index+2]?.value==="("&&items[index+3]?.kind==="text"&&items[index+4]?.value===")"){parts.push({variable:items[index+3]!.value});index+=4;continue;}
   return false;
  }
  const head=parts[0],rest=parts.slice(1);
  if(!rest.every(part=>typeof part==="string"))return false;
  const tail=(rest as string[]).join("");
  if(typeof head==="string")return add(resolveIn(parent(source),head+tail))||true;
  if(head?.variable===lexer.buildVariable)return true;
  return head?.variable===lexer.packageVariable&&owners(source).map(row=>present(resolveIn(row.directory,tail.replace(/^\/+/u,"")))).includes(true);
 };
 for(const source of tree.files){
  if(!policy.suffixes.some(suffix=>source.endsWith(suffix)))continue;
  const text=tree.read(source);
  if(text===undefined||!policy.embeddingMacros.some(name=>text.includes(name)))continue;
  const tokens=readyRustTokensV1(text);
  for(let index=0;index<tokens.length;index++){
   const token=tokens[index]!;
   if(token.kind!=="word"||tokens[index+1]?.value!=="!")continue;
   if(templates.has(token.value)){index=group(tokens,index+2);continue;}
   if(!macros.has(token.value))continue;
   const end=group(tokens,index+2);
   if(end===index+2||!argument(tokens,index+3,end,source))site(source,text,token.at);
   index=end;
  }
 }
 for(const {directory,script} of packages){
  if(script===undefined)continue;
  if(tree.read(script)===undefined){site(script,"",0);for(const file of below(directory))add(file);continue;}
  const program=readyRustModulesV1(tree,script).map(file=>({file,text:tree.read(file)??""}));
  for(const {file} of program)add(file);
  const strings=program.flatMap(({file,text})=>readyRustTokensV1(text).filter(token=>token.kind==="text").map(token=>({file,text,token})));
  const declared=strings.flatMap(({file,text,token})=>{const head=lexer.rerun.find(prefix=>token.value.startsWith(prefix));return head===undefined?[]:[{file,text,at:token.at,path:token.value.slice(head.length)}];});
  const computed=declared.filter(row=>row.path===""||/[{}]/u.test(row.path));
  for(const row of declared)if(!computed.includes(row)&&!expand(resolveIn(directory,row.path)))site(row.file,row.text,row.at);
  for(const row of computed)site(row.file,row.text,row.at);
  if(declared.length===0||computed.length>0)for(const file of below(directory))add(file);
  if(computed.length>0)for(const {token} of strings)for(const base of [directory,""]){const file=resolveIn(base,token.value);if(file!==undefined&&have.has(file))add(file);}
 }
 return Object.freeze({targets:readyNativeInputOrderV1(targets),unfollowed:Object.freeze([...unfollowed].sort(byBytes))});
}

/** 🚥️ The native inputs from the files of the tree (`files`, read through `read`) and the text of the release's input record (`undefined` when there is none): a valid record adds every path it names to the Rust sources; a missing or invalid one leaves the inputs unknown, and then everything a scan derives (`readyNativeEmbeddedV1`) counts as well, so the unknown set is never narrower than what the build reads, and everything the scan cannot follow is named. A pure function.
 * @see ./🐍️.py the independent reading */
export function readyNativeInputsFromV1(files:readonly string[],record:string|undefined,read:(path:string)=>string|undefined):ReadyNativeInputsV1{
 const sources=rustSources(files);
 let value:unknown;
 try{value=record===undefined?undefined:JSON.parse(record);}catch{value=undefined;}
 if(validRecord(value))return Object.freeze({state:"known",paths:readyNativeInputOrderV1([...sources,...value.inputs])});
 const scan=readyNativeEmbeddedV1({files,read});
 return Object.freeze({state:"unknown",reason:record===undefined?"absent":"invalid",paths:readyNativeInputOrderV1([...sources,...scan.targets]),unfollowed:scan.unfollowed});
}

/** 📥️ The native inputs of the tree at `root` with the record of the release installed there; an unreadable record is invalid, not absent. */
export function readyNativeInputsV1(root:string):ReadyNativeInputsV1{
 let record:string|undefined;
 try{record=readFileSync(join(root,...READY_NATIVE_INPUT_RECORD_V1.split("/")),"utf8");}catch(error){record=(error as NodeJS.ErrnoException).code==="ENOENT"?undefined:"";}
 return readyNativeInputsFromV1(readyNativeTreeFilesV1(root),record,path=>{try{return readFileSync(join(root,...path.split("/")),"utf8");}catch{return undefined;}});
}

/** 🗣️ The line that tells, in English and German, whether the inputs of `stage` are known or unknown and why. */
export function readyNativeInputTextV1(inputs:ReadyNativeInputsV1,stage:string):string{
 const values={stage,record:READY_NATIVE_INPUT_RECORD_V1,count:String(inputs.paths.length)};
 if(inputs.state==="known")return say(policy.texts.known,values);
 const text=policy.texts[inputs.reason],extra=inputs.unfollowed.length===0?undefined:policy.texts.unfollowed;
 return say(extra===undefined?text:{en:text.en+extra.en,de:text.de+extra.de},{...values,unfollowed:String(inputs.unfollowed.length),first:inputs.unfollowed[0]??""});
}
