import {existsSync,statSync} from "node:fs";
import {dirname,isAbsolute,posix,relative,resolve,sep} from "node:path";

/** 🧾️ What a source reads beside its imports: the checkout-relative inputs its literal paths name, and whether every read could be listed; an unlisted source depends on every changed file.
 * @see ./🧪️tests/🔣️.json */
export type LandReadsV1=Readonly<{inputs:readonly string[];listed:boolean}>;

const LITERAL=String.raw`(?:"[^"\\\n]*"|'[^'\\\n]*'|\x60[^\x60$\\\n]*\x60)`;
const HERE=String.raw`(?:import\.meta\.(?:dir|dirname)|__dirname)`;
const unquoted=(list:string):string[]=>[...list.matchAll(new RegExp(LITERAL,"gu"))].map(found=>found[0].slice(1,-1));
const inside=(root:string,path:string):string|undefined=>{const part=relative(root,path).split(sep).join("/");return part===""||part.startsWith("..")||isAbsolute(part)?undefined:part;};
const named=(root:string,path:string):string|undefined=>{const part=inside(root,path);return part===undefined?undefined:existsSync(path)&&statSync(path).isDirectory()?part+"/**":part;};

/** 🦀️ The reads of one Rust source or build script: `include_str!`, `include_bytes!`, `include!` (a literal, or `concat!` with `CARGO_MANIFEST_DIR`) and `#[path]`; anything else, a build output aside, and a build script that opens files or runs programs cannot be listed. */
export function landRustReadsV1(root:string,file:string,text:string,crate:string):LandReadsV1{
 const inputs=new Set<string>(),directory=dirname(resolve(root,file)),build=posix.basename(file)==="build.rs";
 let listed=!(build&&/\b(?:fs::|File::|read_dir|Command::|WalkDir|glob\s*\()/u.test(text));
 const add=(base:string,path:string):void=>{const found=named(root,resolve(base,path));if(found===undefined)listed=false;else inputs.add(found);};
 for(const call of text.matchAll(/\binclude(?:_str|_bytes)?!\s*[([{]\s*((?:[^()]|\((?:[^()]|\([^()]*\))*\))*?)\s*,?\s*[)\]}]/gu)){
  const argument=call[1]!.trim(),literal=/^r?#*"([^"\\]*)"#*$/u.exec(argument),manifest=/^concat!\s*\(\s*env!\s*\(\s*"CARGO_MANIFEST_DIR"\s*\)\s*,((?:\s*"[^"\\]*"\s*,?)+)\)$/u.exec(argument);
  if(literal!==null)add(directory,literal[1]!);
  else if(manifest!==null)add(resolve(root,crate),"."+unquoted(manifest[1]!).join(""));
  else if(!/env!\s*\(\s*"OUT_DIR"\s*\)/u.test(argument))listed=false;
 }
 for(const found of text.matchAll(/#!?\[\s*(?:cfg_attr\s*\([^\]]*?,\s*)?path\s*=\s*("([^"\\]*)")?/gu))if(found[2]===undefined)listed=false;else add(directory,found[2]);
 return {inputs:Object.freeze([...inputs].sort()),listed};
}

/** 🧪️ The reads of one TypeScript source in a test's closure: the checkout is reached only from the place of a source, the working folder or a root variable, so each such mention must be a `join`, `resolve` or `new URL` of literals; a mention of any other shape, a run of a program and a computed import cannot be listed. */
export function landScriptReadsV1(root:string,file:string,text:string):LandReadsV1{
 const inputs=new Set<string>(),directory=dirname(resolve(root,file));
 let listed=true;
 const add=(path:string):void=>{const found=named(root,path);if(found===undefined)listed=false;else inputs.add(found);};
 const rest=text
  .replace(new RegExp(String.raw`\b(?:join|resolve)\s*\(\s*${HERE}\s*((?:,\s*${LITERAL}\s*)+),?\s*\)`,"gu"),(_,parts:string)=>{add(resolve(directory,...unquoted(parts)));return "0";})
  .replace(new RegExp(String.raw`\bnew\s+URL\s*\(\s*(${LITERAL})\s*,\s*import\.meta\.url\s*\)`,"gu"),(_,part:string)=>{add(resolve(directory,unquoted(part)[0]!));return "0";});
 if(/import\.meta\.(?:dir|dirname|url|path|filename)\b|\b__(?:dirname|filename)\b|process\s*\.\s*cwd\b|SEMIO_WORKSPACE_ROOT|rev-parse|\bBun\s*\.\s*(?:spawn|\$)|["'](?:node:)?child_process["']|\bimport\s*\(\s*(?![\s"'])/u.test(rest))listed=false;
 for(const call of rest.matchAll(new RegExp(String.raw`\b(?:readFileSync|readFile|readdirSync|readdir|existsSync|statSync|Bun\.file)\s*\(\s*(${LITERAL})`,"gu"))){const path=unquoted(call[1]!)[0]!;if(!isAbsolute(path)&&existsSync(resolve(root,path)))add(resolve(root,path));}
 return {inputs:Object.freeze([...inputs].sort()),listed};
}
