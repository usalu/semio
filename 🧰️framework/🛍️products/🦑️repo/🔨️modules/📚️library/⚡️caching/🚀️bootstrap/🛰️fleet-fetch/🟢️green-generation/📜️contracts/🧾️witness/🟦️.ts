import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {GREEN_CONTRACTS_V1,greenContractDigestV1} from "../🟦️.ts";
import {greenContractCompatibleV1} from "../🤝️compatible/🟦️.ts";

/** 🧾️ The witnesses of green generations: the text of each contract file a generation embeds, filed by its contract digest beside the receipts (`<receipts>/witness/<digest>.json`), so any host can ask whether the binary of an older generation still reads its own checkout instead of demanding that every digest is equal. A witness is trusted only after its digest is recomputed from its text, and the digest is the one the signed receipt carries.
 * @see ../../🧬️schema/🔣️.json `witnessDirectory`
 * @see ../🤝️compatible/🟦️.ts */
const policy=schema.definitions.Policy.const;
export type GreenWitnessV1=Readonly<{path:string;digest:string;text:string}>;
const directoryOf=(storeRoot:string,triple:string):string=>join(storeRoot,...policy.directory,triple,policy.witnessDirectory);
const fileOf=(storeRoot:string,triple:string,digest:string):string=>join(directoryOf(storeRoot,triple),digest+policy.receiptSuffix);
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");

/** 📤️ Files the witnesses by temporary file and rename; an existing one stays. Never throws, returns how many were written. */
export function greenWitnessesWriteV1(storeRoot:string,triple:string,witnesses:readonly GreenWitnessV1[]):number{
 let written=0;
 for(const row of witnesses)try{
  const kind=GREEN_CONTRACTS_V1.find(entry=>entry.path===row.path)?.kind;
  if(kind===undefined||Buffer.byteLength(row.text)>policy.maximumWitnessBytes||greenContractDigestV1(kind,row.text)!==row.digest)continue;
  const file=fileOf(storeRoot,triple,row.digest),temporary=`${file}.${process.pid}.tmp`;
  try{statSync(file);continue;}catch{}
  mkdirSync(dirname(file),{recursive:true});
  try{writeFileSync(temporary,row.text);renameSync(temporary,file);written++;}catch{rmSync(temporary,{force:true});}
 }catch{}
 return written;
}

/** 📖️ The text filed for a contract digest of a path, only when it still hashes to the digest. */
export function greenWitnessReadV1(storeRoot:string,triple:string,path:string,digest:string):string|undefined{
 const kind=GREEN_CONTRACTS_V1.find(entry=>entry.path===path)?.kind;
 if(kind===undefined||!/^[a-f0-9]{64}$/u.test(digest))return undefined;
 try{
  const file=fileOf(storeRoot,triple,digest);
  if(statSync(file).size>policy.maximumWitnessBytes)return undefined;
  const text=readFileSync(file,"utf8");
  return greenContractDigestV1(kind,text)===digest?text:undefined;
 }catch{return undefined;}
}

const verdicts=new Map<string,boolean>();
/** 🤝️ For each contract path of the checkout, the digests of receipts that differ from the checkout's but whose witnessed text the binary still reads (`greenContractCompatibleV1`): the `accepts` of a selection need. The verdict of a pair of texts is remembered. A path without any such digest is absent. A pure function of the files. */
export function greenAcceptedDigestsV1(input:Readonly<{root:string;storeRoot:string|undefined;triple:string;receipts:readonly Readonly<{contracts:Readonly<Record<string,string>>}>[];need:Readonly<Record<string,string>>}>):Readonly<Record<string,readonly string[]>>{
 const out:Record<string,string[]>={};
 if(input.storeRoot===undefined||input.storeRoot==="")return out;
 for(const entry of GREEN_CONTRACTS_V1){
  const wanted=input.need[entry.path];
  if(wanted===undefined)continue;
  const digests=new Set(input.receipts.map(row=>row.contracts[entry.path]).filter((digest):digest is string=>typeof digest==="string"&&digest!==wanted));
  if(digests.size===0)continue;
  let live:string;
  try{live=readFileSync(join(input.root,...entry.path.split("/")),"utf8");}catch{continue;}
  const liveKey=sha(live);
  for(const digest of digests){
   const text=greenWitnessReadV1(input.storeRoot,input.triple,entry.path,digest);
   if(text===undefined)continue;
   const key=`${entry.path}|${digest}|${liveKey}`;
   let verdict=verdicts.get(key);
   if(verdict===undefined){
    verdict=greenContractCompatibleV1(entry.kind,text,live);
    if(verdicts.size>4096)verdicts.clear();
    verdicts.set(key,verdict);
   }
   if(verdict)(out[entry.path]??=[]).push(digest);
  }
 }
 return out;
}
