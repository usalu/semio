import {createHash} from "node:crypto";
import {lstatSync,readFileSync,readdirSync} from "node:fs";
import {join,relative,resolve,sep} from "node:path";
import {runToolV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import {typecheckPatternFilesV1,type GeneratorContractRowV1} from "../🟦️.ts";
import declaration from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

/** 🧾️ The only producer with a graph-free, owner-authored verifier. */
if(validateJsonSchemaSubset(schema,declaration).length)throw refuseBuildV1("invalid","typecheck.invalid-generated-owner-verifier-declaration");
export const TYPECHECK_OWNER_VERIFIER_V1=Object.freeze({...declaration});

/** 🔐️ Hashes both membership and bytes under the declared input patterns and output roots. */
export function typecheckOwnerContentV1(root:string,row:GeneratorContractRowV1):string{
 const files=new Map<string,string>(),visit=(path:string):void=>{
  const name=relative(root,path).split(sep).join("/");let info;try{info=lstatSync(path);}catch{return;}
  if(info.isSymbolicLink())throw refuseBuildV1("failed","typecheck.generated-owner-verification-refuses-symbolic-links");
  if(info.isDirectory()){files.set(name,"directory");for(const child of readdirSync(path).sort())visit(join(path,child));return;}
  if(info.isFile())files.set(name,createHash("sha256").update(readFileSync(path)).digest("hex"));
 };
 for(const path of typecheckPatternFilesV1(root,row.inputs??[],true)){let info;try{info=lstatSync(path);}catch{continue;}if(info.isDirectory()){files.set(relative(root,path).split(sep).join("/"),"directory");}else visit(path);}
 for(const output of row.roots)visit(resolve(root,output));
 visit(resolve(root,TYPECHECK_OWNER_VERIFIER_V1.verifier));
 return createHash("sha256").update(JSON.stringify([...files].sort(([a],[b])=>a<b?-1:a>b?1:0))).digest("hex");
}

/** ✅️ A success is reusable only when the owner check succeeds and both source/output trees stay identical. */
export async function verifyTypecheckOwnerV1(row:GeneratorContractRowV1,live:string,snapshot:string,check:()=>Promise<boolean>,signal?:AbortSignal):Promise<boolean>{
 if(row.target!==TYPECHECK_OWNER_VERIFIER_V1.target)return false;
 signal?.throwIfAborted();
 const before=typecheckOwnerContentV1(live,row);if(before!==typecheckOwnerContentV1(snapshot,row))return false;
 const valid=await check();signal?.throwIfAborted();
 return valid&&before===typecheckOwnerContentV1(live,row)&&before===typecheckOwnerContentV1(snapshot,row);
}

/** 🏭️ Runs the fixed owner check in a fresh pinned Bun process on the existing typecheck grant. */
export async function checkTypecheckOwnerV1(row:GeneratorContractRowV1,live:string,snapshot:string,environment:NodeJS.ProcessEnv,signal?:AbortSignal):Promise<boolean>{
 if(JSON.stringify(row.inputs)!==JSON.stringify(TYPECHECK_OWNER_VERIFIER_V1.inputs)||JSON.stringify(row.roots)!==JSON.stringify(TYPECHECK_OWNER_VERIFIER_V1.roots))return false;
 return verifyTypecheckOwnerV1(row,live,snapshot,async()=>{
  const result=await runToolV1("bun",[resolve(live,TYPECHECK_OWNER_VERIFIER_V1.verifier)],{cwd:live,env:environment,signal,capture:true,admission:false});
  return result.status===0&&result.signal===null;
 },signal);
}
