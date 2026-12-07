import {realpathSync} from "node:fs";
import {isAbsolute,relative,sep} from "node:path";
import {parseRustcUnitV1} from "../🔏️key/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📐️ The authored canonical-request policy: the rules, the recorded name of the workspace frame and the crate types that are never linked.
 * @see ./🧬️schema/🔣️.json */
export const UNIT_CANON_POLICY_V1=schema.definitions.Policy.const;
const policy=UNIT_CANON_POLICY_V1;
/** 🏷️ The name of one canonical-request rule. */
export type CanonRuleV1=(typeof policy.rules)[number];

type CodegenV1=Readonly<{at:number;span:number;name:string;value:string}>;
const isUnstableV1=(args:readonly string[],at:number):boolean=>args[at]!.startsWith("-Z")||args[at-1]==="-Z";
const trimmedV1=(path:string):string=>path.length>1?path.replace(/[\\/]+$/u,""):path;
const realV1=(path:string):string=>{try{return realpathSync(path);}catch{return path;}};
const sameDirectoryV1=(left:string,right:string):boolean=>trimmedV1(left)===trimmedV1(right)||realV1(trimmedV1(left))===realV1(trimmedV1(right));
const compilesV1=(args:readonly string[]):boolean=>args.some(argument=>argument==="--out-dir"||argument.startsWith("--out-dir="));

function codegenOptionsV1(args:readonly string[]):CodegenV1[]{
 const rows:CodegenV1[]=[],row=(at:number,span:number,text:string):CodegenV1=>{const cut=text.indexOf("=");return{at,span,name:cut<0?text:text.slice(0,cut),value:cut<0?"":text.slice(cut+1)};};
 for(let at=0;at<args.length;at++){
  const argument=args[at]!;
  if(policy.codegenFlags.includes(argument)){rows.push(row(at,2,args[at+1]??""));at++;continue;}
  const joined=argument.startsWith("--codegen=")?argument.slice(10):argument.startsWith("-C")&&argument.length>2?argument.slice(2):undefined;
  if(joined!==undefined)rows.push(row(at,1,joined));
 }
 return rows;
}

const withoutV1=(args:readonly string[],rows:readonly CodegenV1[]):readonly string[]=>{
 const dropped=new Set(rows.flatMap(row=>Array.from({length:row.span},(_,step)=>row.at+step)));
 return Object.freeze(args.filter((_,at)=>!dropped.has(at)));
};
const lastV1=(rows:readonly CodegenV1[],name:string):CodegenV1|undefined=>rows.filter(row=>row.name===name).at(-1);

function crateTypesV1(args:readonly string[]):string[]{
 const types:string[]=[];
 for(let at=0;at<args.length;at++){const argument=args[at]!,value=argument==="--crate-type"?args[++at]??"":argument.startsWith("--crate-type=")?argument.slice(13):undefined;if(value!==undefined)types.push(...value.split(",").filter(type=>type!==""));}
 return types;
}

/** 🪫️ Gives a unit that only builds an rlib and runs no LTO anyway (opt-level 0, or one codegen unit) `-C lto=off`, before its first `-C embed-bitcode` (else before its first codegen option, else last): Cargo gives a normal unit `lto=off` and the same crate as a host dependency of a build script or proc-macro no `lto` (an override cannot carry one), the compiler's object code is the same either way and only the crate hash of the metadata names the flag, so one crate was two units. A command line with any `lto`, `linker-plugin-lto`, `-O` or an unstable option about LTO stays as it is.
 * @see https://doc.rust-lang.org/rustc/codegen-options/index.html#lto */
export function canonicalLtoArgumentsV1(args:readonly string[]):readonly string[]{
 if(!compilesV1(args))return args;
 const types=crateTypesV1(args),rows=codegenOptionsV1(args);
 if(types.length===0||!types.every(type=>(policy.unlinkedCrateTypes as readonly string[]).includes(type)))return args;
 if(rows.some(row=>row.name==="lto"||row.name==="linker-plugin-lto")||args.includes("-O")||args.some((argument,at)=>isUnstableV1(args,at)&&/lto/iu.test(argument)))return args;
 const unoptimized=(lastV1(rows,"opt-level")?.value??policy.unoptimizedLevel)===policy.unoptimizedLevel,single=lastV1(rows,"codegen-units")?.value===policy.singleUnit;
 if(!unoptimized&&!single)return args;
 const before=rows.find(row=>row.name==="embed-bitcode")??rows[0],at=before?.at??args.length;
 return Object.freeze([...args.slice(0,at),"-C","lto="+policy.ltoOff,...args.slice(at)]);
}

/** ✂️ Drops `-C strip=...` from a unit that only builds an rlib: stripping is a step of the linker and an rlib is never linked, so the flag changes the key (a library built as a normal unit has none, the same library as a host dependency has `strip=debuginfo`) and not a byte. A binary, a proc-macro and a dynamic library keep it.
 * @see https://doc.rust-lang.org/rustc/codegen-options/index.html#strip */
export function canonicalStripArgumentsV1(args:readonly string[]):readonly string[]{
 if(!compilesV1(args))return args;
 const types=crateTypesV1(args),strips=codegenOptionsV1(args).filter(row=>row.name==="strip");
 return strips.length>0&&types.length>0&&types.every(type=>(policy.unlinkedCrateTypes as readonly string[]).includes(type))?withoutV1(args,strips):args;
}

/** 🖼️ Records the workspace root, the directory the compiler runs in, under one name: Cargo remaps the working directory to `.` for a member and to `<name>-<version>` for a path dependency of another workspace, so the same package compiled in two workspaces named its own sources two ways (the compiler hashes the recorded name into the crate and every panic location). Only a unit whose compiler runs in `workspace` is renamed; a registry crate (its own directory is the working directory) keeps its package name.
 * @see https://doc.rust-lang.org/cargo/reference/unstable.html#profile-trim-paths-option */
export function canonicalFrameNameArgumentsV1(args:readonly string[],cwd:string,workspace:string|undefined):readonly string[]{
 if(workspace===undefined||cwd===""||!sameDirectoryV1(cwd,workspace))return args;
 const rename=(spec:string):string=>{const cut=spec.lastIndexOf("=");return cut>0&&spec.slice(cut+1)!==policy.frameName&&sameDirectoryV1(spec.slice(0,cut),cwd)?spec.slice(0,cut)+"="+policy.frameName:spec;};
 let changed=false;
 const result=args.map((argument,at)=>{
  const joined=argument.startsWith(policy.remapFlag+"=")?policy.remapFlag+"="+rename(argument.slice(policy.remapFlag.length+1)):args[at-1]===policy.remapFlag?rename(argument):argument;
  changed||=joined!==argument;
  return joined;
 });
 return changed?Object.freeze(result):args;
}

/** 🧷️ Spells the crate root of a unit that runs in the workspace root relative to that root: Cargo gives a member `crates/c/src/lib.rs` and a path dependency of another workspace the absolute path of the same file, and the key and the name the compiler records (it joins a relative source with the working directory before it remaps) followed the spelling. A source outside the root, a relative one and a unit that does not run in the root stay as they are. */
export function canonicalSourceSpellingArgumentsV1(args:readonly string[],cwd:string,workspace:string|undefined):readonly string[]{
 if(workspace===undefined||cwd===""||!compilesV1(args)||!sameDirectoryV1(cwd,workspace))return args;
 const source=parseRustcUnitV1(args).source;
 if(source===""||!source.endsWith(".rs")||!isAbsolute(source))return args;
 const inside=[relative(cwd,source),relative(realV1(cwd),realV1(source))].find(path=>path!==""&&!path.startsWith("..")&&!isAbsolute(path)),at=args.lastIndexOf(source);
 return inside===undefined||at<0?args:Object.freeze(args.map((argument,index)=>index===at?inside.split(sep).join("/"):argument));
}

/** 🏷️ The rules that change a command line, in the order they are applied. */
export function appliedCanonRulesV1(args:readonly string[],cwd:string,workspace:string|undefined):readonly CanonRuleV1[]{
 const rules:CanonRuleV1[]=[];
 if(canonicalFrameNameArgumentsV1(args,cwd,workspace)!==args)rules.push("frame-name");
 if(canonicalSourceSpellingArgumentsV1(args,cwd,workspace)!==args)rules.push("source-spelling");
 if(canonicalLtoArgumentsV1(args)!==args)rules.push("lto-unoptimized");
 if(canonicalStripArgumentsV1(args)!==args)rules.push("strip-unlinked");
 return rules;
}

/** 📐️ The canonical request shape of one compilation: the command line the wrapper hands to the compiler and keys, with every flag removed or renamed that cannot change the output, so a crate built by two requests (a normal unit and a host dependency, a member and a path dependency, any two profiles that differ only there) is one unit under one key.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function canonicalRequestArgumentsV1(args:readonly string[],cwd:string,workspace:string|undefined):readonly string[]{
 return canonicalSourceSpellingArgumentsV1(canonicalFrameNameArgumentsV1(canonicalStripArgumentsV1(canonicalLtoArgumentsV1(args)),cwd,workspace),cwd,workspace);
}
