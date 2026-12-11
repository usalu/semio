import {createHash,randomBytes} from "node:crypto";
import {closeSync,mkdirSync,openSync,readFileSync,readSync,readdirSync,renameSync,statSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";

/** 🔩️ What a toolchain is made of, by content: the digest of the compiler's own files (`driver`) and one digest per installed target of the standard library files it compiles against (`targets`). */
export type ToolchainContentV1=Readonly<{driver:string;targets:Readonly<Record<string,string>>}>;

const DRIVER=/^(?:rustc(?:\.exe)?|(?:lib)?rustc_driver.*|(?:lib)?LLVM.*|(?:lib)?std-.*\.(?:dylib|so|dll))$/u;
const TARGET_DEPTH=3;

type MemoV1=Record<string,[string,string]>;
const markOf=(path:string):string|undefined=>{try{const stat=statSync(path,{bigint:true});return stat.isFile()?`${stat.size}:${stat.mtimeNs}:${stat.ino}`:undefined;}catch{return undefined;}};
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");

function hashFileV1(path:string):string{
 const hash=createHash("sha256"),buffer=Buffer.allocUnsafe(1<<20),descriptor=openSync(path,"r");
 try{for(;;){const count=readSync(descriptor,buffer,0,buffer.length,null);if(count===0)break;hash.update(buffer.subarray(0,count));}}finally{closeSync(descriptor);}
 return hash.digest("hex");
}

function listV1(directory:string,accept:(name:string)=>boolean,depth:number,prefix=""):string[]{
 let names:string[];try{names=readdirSync(directory);}catch{return[];}
 const found:string[]=[];
 for(const name of names){
  const path=join(directory,name),relative=prefix+name;
  if(markOf(path)!==undefined){if(accept(name))found.push(relative);}
  else if(depth>1)found.push(...listV1(path,()=>true,depth-1,relative+"/"));
 }
 return found;
}

/** 🔩️ The content of the toolchain under `sysroot` (`rustc --print sysroot`): the compiler binary, `librustc_driver`, the LLVM and standard dynamic libraries that sit beside them, and every file of `lib/rustlib/<target>/lib` per target. The digest of a file set is the SHA-256 of the sorted lines `<relative path>\0<file digest>\n`. File digests are kept in `memo` by size, modification time and inode, so an unchanged toolchain is hashed once; `undefined` when the sysroot has no compiler. Never throws.
 * @see ./🧪️tests/🟦️.ts */
export function toolchainContentV1(sysroot:string,memo:string):ToolchainContentV1|undefined{
 try{
  let known:MemoV1={};try{known=JSON.parse(readFileSync(memo,"utf8")) as MemoV1;}catch{known={};}
  const fresh:MemoV1={};let changed=false;
  const digestOf=(path:string):string=>{const mark=markOf(path)!,row=known[path];if(row!==undefined&&row[0]===mark){fresh[path]=row;return row[1];}const digest=hashFileV1(path);fresh[path]=[mark,digest];changed=true;return digest;};
  const setOf=(root:string,relatives:readonly string[]):string=>sha([...relatives].sort().map(relative=>`${relative}\0${digestOf(join(root,relative))}\n`).join(""));
  const driverFiles=[...listV1(join(sysroot,"bin"),name=>DRIVER.test(name),1,"bin/"),...listV1(join(sysroot,"lib"),name=>DRIVER.test(name),1,"lib/")];
  if(!driverFiles.some(relative=>/^bin\/rustc(?:\.exe)?$/u.test(relative)))return undefined;
  const driver=setOf(sysroot,driverFiles),targets:Record<string,string>={},rustlib=join(sysroot,"lib","rustlib");
  for(const target of readdirSync(rustlib).sort()){
   const library=join(rustlib,target,"lib"),files=listV1(library,()=>true,TARGET_DEPTH);
   if(files.length>0)targets[target]=setOf(library,files);
  }
  if(changed||Object.keys(known).length!==Object.keys(fresh).length)try{mkdirSync(dirname(memo),{recursive:true});const temporary=memo+"."+randomBytes(3).toString("hex");writeFileSync(temporary,JSON.stringify(fresh));renameSync(temporary,memo);}catch{void 0;}
  return Object.freeze({driver,targets:Object.freeze(targets)});
 }catch{return undefined;}
}

/** 🔩️ The content identity of a toolchain for code that runs on `host`: the compiler files and the standard library of the host; a toolchain whose content could not be read is its own identity (`content:unavailable`), so it never shares a key with one that was read. */
export function toolchainContentDigestV1(content:ToolchainContentV1|undefined,host:string):string{
 return content===undefined?"content:unavailable":sha(`${content.driver}\n${content.targets[host]??"-"}\n`);
}

/** 🌍️ The content identity of a toolchain for code that does not depend on the machine that compiled it (a WebAssembly library): only the standard library of `target`, never the compiler binary of the host. */
export function toolchainTargetDigestV1(content:ToolchainContentV1|undefined,target:string|undefined):string{
 return content===undefined||target===undefined?"content:unavailable":content.targets[target]===undefined?"target:unavailable":sha(`target\n${content.targets[target]}\n`);
}
