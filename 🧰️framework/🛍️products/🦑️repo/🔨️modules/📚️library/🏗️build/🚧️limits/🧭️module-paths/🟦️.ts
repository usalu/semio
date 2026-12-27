import {statSync} from "node:fs";
import {join,posix} from "node:path";
import policy from "../🔣️.json" with {type:"json"};
import {readLimitsFileV1,synchronousLimitsInventoryV1} from "../📁️inventory/🟦️.ts";
import {rustTokensV1,type RustTokenV1} from "../🧾️rust-source/🟦️.ts";

/** 🧭️ One `#[path = "..."] mod name;` of a Rust source: the module, the literal path, its line and the inline modules (their names, or their own `#[path]`) it sits in. */
export type ModuleMountV1=Readonly<{module:string;path:string;line:number;inline:readonly string[]}>;
/** 🚫️ A mount whose file exists at none of its candidates: the file, the literal path, the line and the candidate paths a compiler would try. */
export type ModulePathFindingV1=Readonly<{code:"path-missing";file:string;item:string;line:number;detail:Readonly<Record<string,string>>}>;

const PATH=/#\s*\[\s*path\b/u;
const text=(token:RustTokenV1|undefined):string=>token?.text??"";

const literal=(token:RustTokenV1):string|undefined=>{
 const raw=/^b?r(#*)"/u.exec(token.text);
 if(raw!==null)return token.text.slice(raw[0].length,token.text.length-raw[1]!.length-1);
 const body=/^b?"([\s\S]*)"$/u.exec(token.text)?.[1];
 if(body===undefined)return undefined;
 let out="";
 for(let at=0;at<body.length;at++){
  if(body[at]!=="\\"){out+=body[at];continue;}
  const next=body[++at],known:Readonly<Record<string,string>>={n:"\n",r:"\r",t:"\t","0":"\0","\\":"\\",'"':'"',"'":"'"};
  if(next===undefined||known[next]===undefined)return undefined;
  out+=known[next];
 }
 return out;
};

const closing=(tokens:readonly RustTokenV1[],open:number):number=>{
 let depth=0;
 for(let at=open;at<tokens.length;at++){
  if("([{".includes(tokens[at]!.text)&&tokens[at]!.kind==="p")depth++;
  else if(")]}".includes(tokens[at]!.text)&&tokens[at]!.kind==="p"&&--depth===0)return at;
 }
 return tokens.length-1;
};

/** 🔎️ Every file mount that names a `#[path]`, with the inline modules around it; macro bodies, comments and strings are no mounts. */
export function moduleMountsV1(source:string):readonly ModuleMountV1[]{
 const tokens=rustTokensV1(source),found:ModuleMountV1[]=[],stack:{close:number;segment:string}[]=[];
 let at=0;
 while(at<tokens.length){
  while(stack.length&&stack[stack.length-1]!.close<at)stack.pop();
  let path:string|undefined,line=0;
  if(text(tokens[at])==="#"&&text(tokens[at+1])==="["){
   while(text(tokens[at])==="#"&&text(tokens[at+1])==="["){
    const end=closing(tokens,at+1);
    if(text(tokens[at+2])==="path"&&text(tokens[at+3])==="="&&end===at+5&&tokens[at+4]?.kind==="str"){path=literal(tokens[at+4]!);line=tokens[at+4]!.line;}
    at=end+1;
   }
   let head=at;
   if(text(tokens[head])==="pub")head=text(tokens[head+1])==="("?closing(tokens,head+1)+1:head+1;
   if(text(tokens[head])!=="mod")continue;
   at=head;
  }
  else if(text(tokens[at])!=="mod"||text(tokens[at-1])==="::"){at++;continue;}
  const name=tokens[at+1],boundary=text(tokens[at+2]);
  if(name?.kind!=="id"){at++;continue;}
  if(boundary===";"){if(path!==undefined)found.push({module:name.text,path,line,inline:stack.map(one=>one.segment)});at+=3;}
  else if(boundary==="{"){stack.push({close:closing(tokens,at+2),segment:path??name.text});at+=3;}
  else at++;
 }
 return found;
}

/** 📍️ The files a compiler may take for a mount: beside the source for a plain mount; below the inline modules, with and without the module folder of a non-`mod.rs` source, for an inline one. `undefined` for a path the check cannot judge (absolute, Windows, leaving the checkout). */
export function moduleCandidatesV1(file:string,mount:ModuleMountV1):readonly string[]|undefined{
 if(/^[\\/]|[\\:\0]/u.test(mount.path))return undefined;
 const directory=posix.dirname(file),stem=posix.basename(file,".rs");
 const bases=mount.inline.length===0?[directory]:[posix.join(directory,...mount.inline),posix.join(directory,stem,...mount.inline)];
 const found=[...new Set(bases.map(base=>posix.join(base,mount.path)))];
 return found.some(one=>one==="."||one===".."||one.startsWith("../"))?undefined:found;
}

const isFile=(root:string,path:string):boolean=>statSync(join(root,path),{throwIfNoEntry:false})?.isFile()===true;

/** 🧭️ The Rust files to read for mount paths: the written ones plus every Rust file of the crate that owns a written or removed one (the nearest folder with a `[package]` manifest below the checkout root), because a moved file breaks the mounts of files nobody wrote. At most `consistency.maximumFiles`. */
export function moduleScopeV1(root:string,files:readonly string[],removed:readonly string[]=[],limits:typeof policy=policy):readonly string[]{
 const scan=new Set(files.filter(file=>file.endsWith(".rs"))),memo=new Map<string,string|undefined>(),owners=new Set<string>();
 const packaged=(at:string):boolean=>limits.crate.manifestFolders.some(folder=>{
  const bytes=readLimitsFileV1(root,posix.join(at,...folder,limits.lock.manifest),limits.limits.maximumFileBytes);
  return bytes!==null&&/^\[package\]/mu.test(Buffer.from(bytes).toString("utf8"));
 });
 const owner=(at:string):string|undefined=>{
  if(memo.has(at))return memo.get(at);
  const found=packaged(at)?at:at==="."||at===""?undefined:owner(posix.dirname(at));
  memo.set(at,found);return found;
 };
 for(const file of [...scan,...removed.filter(path=>path.endsWith(".rs"))]){const one=owner(posix.dirname(file));if(one!==undefined&&one!==".")owners.add(one);}
 for(const directory of [...owners].sort()){
  for(const file of synchronousLimitsInventoryV1(root,[directory],limits).files){
   if(scan.size>=limits.consistency.maximumFiles)return [...scan];
   if(file.endsWith(".rs"))scan.add(file);
  }
 }
 return [...scan];
}

/** 🔬️ Reads the given Rust files and names every `#[path]` mount whose file exists at none of its candidates, ordered by file and line. Nothing is compiled. */
export function modulePathFindingsV1(root:string,files:readonly string[],limits:typeof policy=policy,read?:(path:string)=>Uint8Array|null):readonly ModulePathFindingV1[]{
 const found:ModulePathFindingV1[]=[];
 for(const file of [...new Set(files)].sort()){
  const bytes=read?read(file):readLimitsFileV1(root,file,limits.limits.maximumFileBytes);
  if(bytes===null)continue;
  const source=Buffer.from(bytes).toString("utf8");
  if(!PATH.test(source))continue;
  for(const mount of moduleMountsV1(source)){
   const candidates=moduleCandidatesV1(file,mount);
   if(candidates===undefined||candidates.some(one=>read?read(one)!==null:isFile(root,one)))continue;
   found.push({code:"path-missing",file,item:mount.path,line:mount.line,detail:{module:mount.module,target:candidates.join(" | ")}});
  }
 }
 return found.sort((a,b)=>a.file<b.file?-1:a.file>b.file?1:a.line-b.line);
}
