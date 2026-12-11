import {createHash,randomUUID} from "node:crypto";
import {lstat,mkdir,readFile,readdir,rename,rm,writeFile} from "node:fs/promises";
import {join,relative,resolve,sep} from "node:path";
import {machinePathV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import type {GeneratorContractRowV1} from "../🔬️typecheck/🏭️generated-inputs/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🪙️ The declared pace of the generator receipts: the schema file is the single source.
 * @see ./🧬️schema/🔣️.json */
export const GENERATOR_RECEIPT_POLICY_V1=Object.freeze({...schema.definitions.Policy.const});

/** 🧮️ What one successful run of a generator left: the context it ran in and the digests of its declared inputs and of its output roots. */
export type GeneratorReceiptV1=Readonly<{version:1;target:string;context:string;inputs:string;outputs:string}>;

/** 🧷️ One invocation of a generator target that has a receipt contract: whether the receipt still holds and how a success is recorded. */
export type GeneratorReceiptRunV1=Readonly<{target:string;fresh:boolean;record():Promise<boolean>}>;

const P=GENERATOR_RECEIPT_POLICY_V1,sha=(value:string|Uint8Array):string=>createHash("sha256").update(value).digest("hex"),order=(left:string,right:string):number=>Buffer.compare(Buffer.from(left),Buffer.from(right));

/** 🔐️ The digest of the facts of the given paths, as the language-agnostic text `name NUL fact LF` in UTF-8 byte order of the name: a file is its sha256, a directory is `directory` (its members only when `recurse`), a missing path is absent; undefined when a symbolic link, more than `maximumFiles` entries or more than `maximumBytes` bytes make the tree unbounded.
 * @see ./🧪️tests/🐍️.py */
export async function generatorDigestV1(root:string,paths:readonly string[],recurse:boolean,signal?:AbortSignal):Promise<string|undefined>{
 const facts=new Map<string,string>();let bytes=0;
 const visit=async(path:string):Promise<boolean>=>{
  signal?.throwIfAborted();
  let info;try{info=await lstat(path);}catch{return true;}
  if(info.isSymbolicLink()||facts.size>=P.maximumFiles)return false;
  const name=relative(root,path).split(sep).join("/");
  if(info.isDirectory()){
   facts.set(name,P.directoryFact);
   if(!recurse)return true;
   for(const child of await readdir(path))if(!await visit(join(path,child)))return false;
   return true;
  }
  if(!info.isFile())return true;
  bytes+=info.size;
  if(bytes>P.maximumBytes)return false;
  facts.set(name,sha(await readFile(path)));
  return true;
 };
 for(const path of paths)if(!await visit(path))return undefined;
 return sha([...facts].sort(([left],[right])=>order(left,right)).map(([name,fact])=>name+P.fieldSeparator+fact+P.lineSeparator).join(""));
}

/** 🧭️ The generator contract a `repo run <target>` names: exactly the verb and one target, a declared target of the taxonomy whose inputs are all declared (a contract that discovers its inputs at run time has no receipt). */
export async function generatorReceiptRowV1(args:readonly string[]):Promise<GeneratorContractRowV1|undefined>{
 if(args.length!==2||args[0]!==P.arguments[0])return undefined;
 const {readGeneratorContractsV1}=await import("../🔬️typecheck/🏭️generated-inputs/🟦️.ts"),row=readGeneratorContractsV1().find(item=>item.target===args[1]);
 return row===undefined||row.discovered===true||(row.inputs?.length??0)===0?undefined:row;
}

/** 📇️ The state of a generator now: its context (target, build mode, platform), the digest of every declared input and the digest of every output root; undefined when a tree is unbounded. */
export async function generatorReceiptStateV1(root:string,row:GeneratorContractRowV1,environment:Readonly<Record<string,string|undefined>>,signal?:AbortSignal):Promise<GeneratorReceiptV1|undefined>{
 const {generatorSourceFilesV1}=await import("../🔬️typecheck/🏭️generated-inputs/🟦️.ts"),inputs=await generatorDigestV1(root,await generatorSourceFilesV1(root,row),false,signal);
 if(inputs===undefined)return undefined;
 const outputs=await generatorDigestV1(root,row.roots.map(output=>resolve(root,output)),true,signal);
 if(outputs===undefined)return undefined;
 return Object.freeze({version:1,target:row.target,context:sha([row.target,environment.SEMIO_BUILD_MODE??"",process.platform,process.arch].join(P.fieldSeparator)),inputs,outputs});
}

const receiptFile=(root:string,target:string):string=>join(machinePathV1(root,P.directory),sha(target).slice(0,32)+".json");

/** 📖️ The stored receipt of a target; undefined when none, an unreadable one or one that breaks the receipt schema. */
export async function readGeneratorReceiptV1(root:string,target:string):Promise<GeneratorReceiptV1|undefined>{
 try{
  const text=await readFile(receiptFile(root,target),"utf8");
  if(Buffer.byteLength(text)>P.maximumReceiptBytes)return undefined;
  const value=JSON.parse(text) as GeneratorReceiptV1;
  return validateJsonSchemaSubset(schema.definitions.Receipt,value).length===0&&value.target===target?value:undefined;
 }catch{return undefined;}
}

/** ✍️ Stores a receipt through a temporary file and a rename, so a reader never sees half of one. */
export async function writeGeneratorReceiptV1(root:string,receipt:GeneratorReceiptV1):Promise<void>{
 const file=receiptFile(root,receipt.target),temporary=file+"."+randomUUID();
 await mkdir(join(file,".."),{recursive:true});
 try{await writeFile(temporary,JSON.stringify(receipt),{flag:"wx"});await rename(temporary,file);}finally{await rm(temporary,{force:true});}
}

/** 🏭️ Opens the receipt of an invocation: undefined when the invocation is no plain `run` of a generator target or a tree is unbounded, else whether every digest still equals the receipt of the last success (`fresh`) and the recording of a new success, which keeps nothing when a declared input moved while the run was under way. A fault other than a cancellation hands the run back to the ordinary plan.
 * @see ./🧪️tests/🟦️.ts */
export async function startGeneratorReceiptV1(input:Readonly<{root:string;args:readonly string[];environment:Readonly<Record<string,string|undefined>>;signal?:AbortSignal}>):Promise<GeneratorReceiptRunV1|undefined>{
 const {root,args,environment,signal}=input;
 try{
  const row=await generatorReceiptRowV1(args);
  if(row===undefined)return undefined;
  const before=await generatorReceiptStateV1(root,row,environment,signal);
  if(before===undefined)return undefined;
  const stored=await readGeneratorReceiptV1(root,row.target),fresh=stored!==undefined&&stored.context===before.context&&stored.inputs===before.inputs&&stored.outputs===before.outputs;
  return Object.freeze({target:row.target,fresh,async record(){
   if(fresh)return true;
   try{
    const after=await generatorReceiptStateV1(root,row,environment,signal);
    if(after===undefined||after.context!==before.context||after.inputs!==before.inputs)return false;
    await writeGeneratorReceiptV1(root,after);return true;
   }catch(error){if(signal?.aborted===true)throw error;return false;}
  }});
 }catch(error){if(signal?.aborted===true)throw error;return undefined;}
}

/** 💬️ The progress line of a run answered from its receipt, in one language. */
export function generatorReceiptTextV1(target:string,language:"en"|"de"):string{return schema.definitions.Texts.const.fresh[language].replace("{target}",target);}
